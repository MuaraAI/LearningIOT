// Rust — src/simulator/circuit.rs — LearningIOT circuit topology.
use super::{Pins, SimRequest};
use std::collections::{HashMap, HashSet, VecDeque};

pub(super) fn gpio(raw: &str) -> String {
    let raw = raw.trim().to_uppercase().replace("GPIO", "");
    raw.strip_prefix('D')
        .filter(|s| !s.is_empty())
        .unwrap_or(&raw)
        .trim()
        .into()
}
fn ground(pin: &str) -> bool {
    matches!(
        pin.rsplit(':')
            .next()
            .unwrap_or_default()
            .to_uppercase()
            .as_str(),
        "GND" | "GND1" | "GND2" | "GND3"
    ) && pin.contains(':')
}
fn power(pin: &str) -> bool {
    matches!(
        pin.rsplit(':')
            .next()
            .unwrap_or_default()
            .to_uppercase()
            .as_str(),
        "3V3" | "5V" | "VIN"
    ) && pin.contains(':')
}
fn board_gpio(pin: &str) -> Option<String> {
    let mut parts = pin.split(':');
    let prefix = parts.next()?;
    let pin_id = parts.next()?.to_uppercase();
    if !matches!(
        prefix,
        "board" | "esp" | "esp32s2" | "esp32s3" | "esp32c3" | "esp32c6" | "esp32h2" | "uno"
    ) || ground(pin)
        || power(pin)
        || matches!(pin_id.as_str(), "EN" | "RST")
    {
        return None;
    }
    let pin = gpio(&pin_id);
    (!pin.is_empty()).then_some(pin)
}
fn strip(hole: &str) -> Option<String> {
    let key = match hole {
        "V1" | "V2" => "TP",
        "G1" | "G2" => "BN",
        "A1" | "A2" => "LA",
        "B1" | "B2" => "LB",
        "C1" | "C2" => "LC",
        h if h.starts_with("tp") => "TP",
        h if h.starts_with("tn") => "TN",
        h if h.starts_with("bp") => "BP",
        h if h.starts_with("bn") => "BN",
        h => {
            let (row, col) = h.split_at_checked(1)?;
            let col = col.parse::<u8>().ok().filter(|n| (1..=30).contains(n))?;
            let half = match row.to_ascii_lowercase().as_str() {
                "a" | "b" | "c" | "d" | "e" => 'T',
                "f" | "g" | "h" | "i" | "j" => 'B',
                _ => return None,
            };
            return Some(format!("{half}{col}"));
        }
    };
    Some(key.into())
}

struct Output<'a> {
    kind: &'a str,
    id: &'a str,
    pin: String,
    resistor: bool,
}
pub(super) struct Circuit<'a> {
    outputs: Vec<Output<'a>>,
    inputs_high: HashSet<String>,
    pub warnings: Vec<String>,
}

impl<'a> Circuit<'a> {
    pub fn new(req: &'a SimRequest) -> Self {
        let parts: HashMap<_, _> = req
            .parts
            .iter()
            .map(|p| (p.id.as_str(), p.kind.as_str()))
            .collect();
        let strip_key = |pin: &str| {
            let (id, hole) = pin.split_once(':')?;
            if parts.get(id) != Some(&"breadboard") {
                return None;
            }
            Some(format!("{id}:STRIP_{}", strip(hole)?))
        };
        let peer = |pin: &str| {
            let (id, side) = pin.split_once(':')?;
            if parts.get(id) != Some(&"resistor") {
                return None;
            }
            Some(format!(
                "{id}:{}",
                match side {
                    "1" => "2",
                    "2" => "1",
                    _ => return None,
                }
            ))
        };
        let mut wires: HashMap<&str, Vec<&str>> = HashMap::new();
        let mut strips: HashMap<String, Vec<&str>> = HashMap::new();
        for wire in &req.wires {
            let (a, b) = (wire.from_pin.as_str(), wire.to_pin.as_str());
            wires.entry(a).or_default().push(b);
            wires.entry(b).or_default().push(a);
            for pin in [a, b] {
                if let Some(key) = strip_key(pin) {
                    strips.entry(key).or_default().push(pin);
                }
            }
        }
        let expand = |start: &str| {
            let mut net = vec![start.to_owned()];
            let mut seen = HashSet::from([start.to_owned()]);
            let mut queue = VecDeque::from([start.to_owned()]);
            while let Some(cur) = queue.pop_front() {
                if seen.len() >= 256 {
                    break;
                }
                let mut add = |s: &str, traverse| {
                    if seen.insert(s.into()) {
                        net.push(s.into());
                        if traverse {
                            queue.push_back(s.into());
                        }
                        true
                    } else {
                        false
                    }
                };
                if let Some(pins) = strips.get(&cur) {
                    for p in pins {
                        add(p, true);
                    }
                    continue;
                }
                if let Some(key) = strip_key(&cur) {
                    add(&key, true);
                }
                for n in wires.get(cur.as_str()).into_iter().flatten() {
                    let resistor = peer(n);
                    let rail = strip_key(n);
                    if add(n, resistor.is_some() || rail.is_some())
                        && let Some(extra) = resistor.or(rail)
                    {
                        add(&extra, true);
                    }
                }
            }
            net
        };
        let mut circuit = Self {
            outputs: vec![],
            inputs_high: HashSet::new(),
            warnings: vec![],
        };
        for p in &req.parts {
            if matches!(p.kind.as_str(), "button" | "switch")
                && req.button_pressed.get(&p.id) == Some(&true)
            {
                for pin in ["1", "2"] {
                    circuit.inputs_high.extend(
                        expand(&format!("{}:{pin}", p.id))
                            .iter()
                            .filter_map(|s| board_gpio(s)),
                    );
                }
            }
            if p.kind == "pir" && req.pir_motion {
                circuit.inputs_high.extend(
                    expand(&format!("{}:OUT", p.id))
                        .iter()
                        .filter_map(|s| board_gpio(s)),
                );
            }
            let (low, high): (&str, &[&str]) = match p.kind.as_str() {
                "led" => ("C", &["A"]),
                "rgb-led" => ("GND", &["R", "G", "B"]),
                "relay" => ("GND", &["IN"]),
                "buzzer" => ("-", &["+"]),
                _ => continue,
            };
            let low_net = expand(&format!("{}:{low}", p.id));
            let grounded = low_net.iter().skip(1).any(|n| ground(n));
            for pin in high {
                let net = expand(&format!("{}:{pin}", p.id));
                let drive = net.iter().skip(1).find_map(|n| {
                    if power(n) {
                        Some("VCC".into())
                    } else {
                        board_gpio(n)
                    }
                });
                if p.kind == "led" {
                    if drive.is_none() {
                        circuit.warnings.push(format!(
                            "{} ({}) kaki Anoda (+) belum tersambung ke pin GPIO atau Resistor.",
                            p.label, p.id
                        ));
                    }
                    if !grounded {
                        circuit.warnings.push(format!(
                            "{} ({}) kaki Katoda (-) belum tersambung ke pin GND.",
                            p.label, p.id
                        ));
                    }
                }
                if let (true, Some(drive)) = (grounded, drive) {
                    let resistor = net.iter().chain(&low_net).any(|n| {
                        n.split_once(':').is_some_and(|(id, side)| {
                            !side.contains(':') && parts.get(id) == Some(&"resistor")
                        })
                    });
                    circuit.outputs.push(Output {
                        kind: &p.kind,
                        id: &p.id,
                        pin: drive,
                        resistor,
                    });
                    if p.kind == "rgb-led" {
                        circuit.outputs.last_mut().unwrap().kind = match *pin {
                            "R" => "R",
                            "G" => "G",
                            _ => "B",
                        };
                    }
                }
            }
        }
        circuit
    }

    pub fn input_high(&self, pin: &str) -> bool {
        self.inputs_high.contains(pin)
    }
    pub fn outputs(&self, pins: &Pins, tones: &Pins) -> (Vec<String>, Vec<String>, Vec<String>) {
        let (mut leds, mut buzzers, mut relays) = (vec![], vec![], vec![]);
        for output in &self.outputs {
            let on = pins.get(&output.pin) == Some(&true);
            if output.kind == "buzzer" {
                if on || tones.get(&output.pin) == Some(&true) {
                    buzzers.push(output.id.into());
                }
            } else if on || output.pin == "VCC" {
                match output.kind {
                    "led" => leds.push(output.id.into()),
                    "relay" => relays.push(output.id.into()),
                    channel => leds.push(format!("{}:{channel}", output.id)),
                }
            }
        }
        (leds, buzzers, relays)
    }
    #[allow(dead_code)]
    pub fn has_resistor(&self, id: &str) -> bool {
        self.outputs.iter().any(|o| o.id == id && o.resistor)
    }
}
