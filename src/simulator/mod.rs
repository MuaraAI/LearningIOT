// Rust — src/simulator/mod.rs — bounded Arduino sketch interpreter.
mod circuit;
use circuit::{Circuit, gpio};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

type Pins = BTreeMap<String, bool>;
#[derive(Deserialize)]
struct Part {
    id: String,
    kind: String,
    label: String,
    value: i64,
}
#[derive(Deserialize)]
struct Wire {
    from_pin: String,
    to_pin: String,
}
#[derive(Deserialize)]
pub struct SimRequest {
    board: String,
    code: String,
    parts: Vec<Part>,
    wires: Vec<Wire>,
    button_pressed: Pins,
    #[serde(default)]
    wifi_connected: bool,
    #[serde(default)]
    wifi_ssid: String,
    distance_cm: i64,
    temp_c: i64,
    humidity_pct: i64,
    pot_value: i64,
    pir_motion: bool,
    light_pct: i64,
}
impl SimRequest {
    pub fn valid(&self) -> bool {
        let safe = |n: i64| n.unsigned_abs() <= 9_007_199_254_740_991;
        self.code.encode_utf16().count() <= 16000
            && self.parts.len() <= 100
            && self.wires.len() <= 200
            && self.parts.iter().all(|p| safe(p.value))
            && [
                self.distance_cm,
                self.temp_c,
                self.humidity_pct,
                self.pot_value,
                self.light_pct,
            ]
            .into_iter()
            .all(safe)
            && self.board.len() <= 128
            && self.wifi_ssid.len() <= 64
    }
}
#[derive(Serialize)]
struct Step<'a> {
    step_index: usize,
    phase: &'static str,
    line_number: usize,
    line_text: &'a str,
    explanation: String,
    pin_states: Pins,
    lit_leds: Vec<String>,
    active_buzzers: Vec<String>,
    buzzer_freq: i64,
    active_relays: Vec<String>,
    servo_angle: i64,
    oled_text: String,
    delay_ms: i64,
    serial_line: String,
    current_ma: usize,
}
#[derive(Serialize)]
pub struct SimResult<'a> {
    pub ok: bool,
    engine: &'static str,
    error: &'static str,
    warnings: Vec<String>,
    final_pins: Pins,
    final_leds: Vec<String>,
    final_buzzers: Vec<String>,
    final_relays: Vec<String>,
    final_servo_angle: i64,
    final_oled_text: String,
    total_duration_ms: i64,
    steps: Vec<Step<'a>>,
}

fn between<'a>(line: &'a str, start: &str, end: &str) -> &'a str {
    let Some((_, tail)) = line.split_once(start) else {
        return "";
    };
    tail.split_once(end).map_or(tail, |(arg, _)| arg).trim()
}
fn number(s: &str, default: i64) -> i64 {
    s.trim().parse().unwrap_or(default)
}
fn condition(raw: &str, vars: &HashMap<String, i64>, req: &SimRequest) -> bool {
    let c = raw.to_lowercase();
    let value = |key: &str, default| vars.get(key.trim()).copied().unwrap_or(default);
    if c.contains("high") || c.contains("low") {
        return value(c.split("==").next().unwrap_or_default(), 0) == i64::from(c.contains("high"));
    }
    for op in ["==", "!="] {
        if let Some((left, right)) = c.split_once(op) {
            let a = value(left, 0);
            let b = number(right, 0);
            return if op == "==" { a == b } else { a != b };
        }
    }
    for op in ["<=", "<", ">=", ">"] {
        if let Some((left, right)) = c.split_once(op) {
            let less = op.starts_with('<');
            let a = value(left, if less { req.distance_cm } else { req.temp_c });
            let b = number(right, if less { 20 } else { 30 });
            return match op {
                "<=" => a <= b,
                "<" => a < b,
                ">=" => a >= b,
                _ => a > b,
            };
        }
    }
    matches!(c.trim(), "true" | "1")
}

pub fn simulate(req: &SimRequest) -> SimResult<'_> {
    let mut result = SimResult {
        ok: false,
        engine: "rust-sim-v1",
        error: "",
        warnings: vec![],
        final_pins: Pins::new(),
        final_leds: vec![],
        final_buzzers: vec![],
        final_relays: vec![],
        final_servo_angle: 0,
        final_oled_text: String::new(),
        total_duration_ms: 0,
        steps: vec![],
    };
    for (invalid, message) in [
        (
            req.code.trim().is_empty(),
            "Kode masih kosong. Pilih proyek atau tulis void setup() dan void loop().",
        ),
        (
            !req.code.contains("setup("),
            "Fungsi void setup() belum ada.",
        ),
        (!req.code.contains("loop("), "Fungsi void loop() belum ada."),
    ] {
        if invalid {
            result.error = message;
            return result;
        }
    }

    let mut circuit = Circuit::new(req);
    result.warnings.append(&mut circuit.warnings);
    let (mut phase, mut branch, mut passed) = ("global", None, true);
    let (mut vars, mut tones, mut warned) = (HashMap::new(), Pins::new(), HashSet::new());
    let (mut freq, mut angle, mut oled) = (1000, 0, "Siap");
    let mut wifi_on = false;

    // shortcut: interpret one setup/loop pass and one branch level, not arbitrary C++.
    for (line_index, line) in req.code.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || ["//", "/*", "#"].iter().any(|s| line.starts_with(s)) {
            continue;
        }
        if line.contains("void setup") || line.contains("void loop") {
            phase = if line.contains("void setup") {
                "setup"
            } else {
                "loop"
            };
            branch = None;
            continue;
        }
        let mut serial = String::new();
        let mut stop_tone = false;
        let mut digital_write = false;
        let args = |name| between(line, name, ")").split(',');
        let variable = |fallback: &str| {
            line.split_once('=')
                .and_then(|(lhs, _)| lhs.split_whitespace().next_back())
                .unwrap_or(fallback)
                .to_lowercase()
        };
        let (explanation, delay, current) = if line.starts_with("if ") || line.starts_with("if(") {
            let cond = between(line, "(", ")");
            passed = condition(cond, &vars, req);
            branch = Some(true);
            (
                format!(
                    "Syarat ({cond}) {}",
                    if passed {
                        "BENAR -> jalankan blok if."
                    } else {
                        "SALAH -> cabang else."
                    }
                ),
                280,
                None,
            )
        } else {
            if line.contains("} else {") || line.starts_with("else") {
                branch = Some(false);
                continue;
            }
            if line == "}" {
                branch = None;
                continue;
            }
            if branch.is_some_and(|b| b != passed) {
                continue;
            }
            if line.contains("Serial.begin(") {
                ("Membuka jalur Serial Monitor.".into(), 200, Some(0))
            } else if line.contains("pinMode(") {
                let mut a = args("pinMode(");
                let pin = a.next().unwrap_or_default();
                let (pin, mode) = a.next().map_or_else(
                    || ("2".into(), "OUTPUT".into()),
                    |mode| (gpio(pin), mode.trim().to_uppercase()),
                );
                (format!("Pin D{pin} diatur sebagai {mode}."), 220, Some(0))
            } else if line.contains("digitalRead(") {
                let pin = gpio(between(line, "digitalRead(", ")"));
                let high = circuit.input_high(&pin);
                vars.insert(variable("tombol"), i64::from(high));
                let state = if high { "HIGH" } else { "LOW" };
                serial = format!("[D{pin}] {state}");
                (format!("Baca pin D{pin} = {state}."), 260, Some(0))
            } else if line.contains("readMotion(") {
                vars.insert(variable("gerak"), i64::from(req.pir_motion));
                let motion = if req.pir_motion {
                    "HIGH (ada gerakan)"
                } else {
                    "LOW (tidak ada gerak)"
                };
                serial = format!("[PIR] {motion}");
                (format!("Sensor PIR: {motion}."), 280, Some(3))
            } else if line.contains("readLightPct(") {
                let n = req.light_pct;
                vars.insert(variable("cahaya"), n);
                serial = format!("[LDR] Cahaya = {n}%");
                (format!("Sensor Cahaya LDR: {n}%."), 280, Some(2))
            } else if line.contains("analogRead(") {
                let n = req.pot_value;
                vars.insert(variable("nilai"), n);
                serial = format!("[Analog] {n}");
                (format!("Potensiometer = {n} (0-1023)."), 280, Some(2))
            } else if line.contains("readDistanceCm(") {
                let n = req.distance_cm;
                vars.insert(variable("jarak"), n);
                serial = format!("[HC-SR04] Jarak = {n} cm");
                (format!("HC-SR04 mengukur jarak {n} cm."), 300, Some(5))
            } else if line.contains("readTempC(") {
                let (t, h) = (req.temp_c, req.humidity_pct);
                vars.insert(variable("suhu"), t);
                serial = format!("[DHT22] Suhu = {t} C ({h}%)");
                (
                    format!("DHT22 membaca suhu {t} C, kelembapan {h}%."),
                    300,
                    Some(4),
                )
            } else if line.contains("servoWrite(") {
                let mut a = args("servoWrite(");
                let first = a.next().unwrap_or_default();
                angle = number(a.next().unwrap_or(first), 90).clamp(0, 180);
                serial = format!("[Servo] Sudut = {angle} deg");
                (
                    format!("Servo SG90 diputar ke sudut {angle} derajat."),
                    380,
                    None,
                )
            } else if line.contains("WiFi.begin(") {
                let asked = between(line, "WiFi.begin(", ")")
                    .split(',')
                    .next()
                    .unwrap_or_default()
                    .trim()
                    .trim_matches('"')
                    .trim();
                let network: String = if asked.is_empty() {
                    "Wokwi-GUEST".into()
                } else {
                    asked.into()
                };
                wifi_on = req.wifi_connected;
                if wifi_on {
                    serial = format!("[WiFi] Terhubung ke {network}! IP = 10.10.0.2");
                    (
                        format!("WiFi terhubung ke {network} dengan IP 10.10.0.2."),
                        900,
                        None,
                    )
                } else {
                    serial = format!("[WiFi] Gagal terhubung ke {network} (saklar WiFi mati).");
                    (
                        format!("WiFi gagal terhubung: nyalakan saklar WiFi di bawah kanvas."),
                        500,
                        None,
                    )
                }
            } else if line.contains("WiFi.status()") && line.contains('=') {
                vars.insert(
                    variable("statuswifi"),
                    if wifi_on { 3 } else { 6 },
                );
                serial = format!(
                    "[WiFi] Status = {}",
                    if wifi_on {
                        "WL_CONNECTED (3)"
                    } else {
                        "WL_DISCONNECTED (6)"
                    }
                );
                (
                    format!(
                        "Cek status WiFi: {}.",
                        if wifi_on { "terhubung (3)" } else { "terputus (6)" }
                    ),
                    260,
                    Some(0),
                )
            } else if line.contains("WiFi.scanNetworks()") && line.contains('=') {
                vars.insert(variable("jaringan"), 3);
                serial =
                    "[WiFi] 3 jaringan: Wokwi-GUEST, LearningIOT-Lab, Rumah-Kiw".into();
                (
                    "Pindai jaringan WiFi: 3 ditemukan.".into(),
                    700,
                    Some(2),
                )
            } else if line.contains("WiFi.mode(") || line.contains("WiFi.disconnect()") {
                if line.contains("WiFi.disconnect()") {
                    wifi_on = false;
                }
                ("Perintah mode WiFi dijalankan.".into(), 200, Some(0))
            } else if line.contains("oledPrint(") {
                oled = if line.contains("WiFi.localIP()") {
                    if wifi_on {
                        "10.10.0.2"
                    } else {
                        "0.0.0.0"
                    }
                } else {
                    between(line, "\"", "\"")
                };
                serial = format!("[OLED] {oled}");
                (format!("Layar OLED menampilkan: {oled}"), 300, None)
            } else if line.contains("digitalWrite(") {
                let mut a = args("digitalWrite(");
                let pin = a.next().unwrap_or_default();
                let (pin, on) = a.next().map_or_else(
                    || ("2".into(), false),
                    |s| {
                        (
                            gpio(pin),
                            matches!(s.trim().to_uppercase().as_str(), "HIGH" | "1"),
                        )
                    },
                );
                result.final_pins.insert(pin.clone(), on);
                digital_write = true;
                (
                    format!(
                        "Pin D{pin} = {}.",
                        if on { "HIGH (3.3V)" } else { "LOW (0V)" }
                    ),
                    360,
                    None,
                )
            } else if line.contains("tone(") && !line.contains("noTone(") {
                let mut a = args("tone(");
                let pin = gpio(a.next().unwrap_or_default());
                freq = number(a.next().unwrap_or_default(), 1000).clamp(150, 4000);
                tones.insert(pin.clone(), true);
                serial = format!("[Buzzer D{pin}] {freq} Hz");
                (format!("Buzzer D{pin} berbunyi {freq} Hz."), 420, None)
            } else if line.contains("noTone(") {
                let pin = gpio(between(line, "noTone(", ")"));
                tones.insert(pin.clone(), false);
                stop_tone = true;
                (format!("Buzzer D{pin} dimatikan."), 260, None)
            } else if line.contains("Serial.println(") || line.contains("Serial.print(") {
                serial = if line.contains("WiFi.localIP()") {
                    (if wifi_on { "10.10.0.2" } else { "0.0.0.0" }).into()
                } else {
                    between(line, "\"", "\"").into()
                };
                ("Mencetak pesan ke Serial Monitor.".into(), 240, None)
            } else if line.contains("delay(") {
                let ms = number(between(line, "delay(", ")"), 500);
                if ms > 5000 {
                    result.warnings.push(
                        "Nilai delay dibatasi maksimal 5000 ms agar simulasi tetap responsif."
                            .into(),
                    );
                }
                let ms = ms.clamp(50, 5000);
                result.total_duration_ms += ms;
                (format!("Menunggu {ms} ms."), ms, None)
            } else {
                continue;
            }
        };
        if result.steps.len() >= 512 {
            result.error = "Simulasi dibatasi maksimal 512 langkah.";
            result.steps.clear();
            return result;
        }
        let (leds, buzzers, relays) = circuit.outputs(&result.final_pins, &tones);
        let led_ma = leds.len() * 12;
        let buzzer_ma = buzzers.len() * 18;
        let mut ma = current.unwrap_or(led_ma + buzzer_ma + relays.len() * 35);
        if line.contains("servoWrite(") && explanation.starts_with("Servo SG90") {
            ma = led_ma + buzzer_ma + 60;
        }
        if line.contains("oledPrint(") && explanation.starts_with("Layar OLED") {
            ma = led_ma + 15;
        }
        if digital_write {
            for led in &leds {
                if !led.contains(':') && !circuit.has_resistor(led) {
                    ma += 73;
                    if warned.insert(led.clone()) {
                        result.warnings.push(format!(
                            "Peringatan pada {led}: menyala tanpa Resistor 220 Ohm (85 mA)."
                        ));
                    }
                }
            }
        }
        result.steps.push(Step {
            step_index: result.steps.len() + 1,
            phase,
            line_number: line_index + 1,
            line_text: line,
            explanation,
            pin_states: result.final_pins.clone(),
            lit_leds: leds,
            active_buzzers: buzzers,
            buzzer_freq: if stop_tone { 0 } else { freq },
            active_relays: relays,
            servo_angle: angle,
            oled_text: oled.into(),
            delay_ms: delay,
            serial_line: serial,
            current_ma: ma,
        });
    }
    if result.steps.is_empty() {
        result.error = "Tidak ada perintah yang dikenali di setup() atau loop().";
        return result;
    }
    result.ok = true;
    (result.final_leds, result.final_buzzers, result.final_relays) =
        circuit.outputs(&result.final_pins, &tones);
    result.final_servo_angle = angle;
    result.final_oled_text = oled.into();
    result
}
