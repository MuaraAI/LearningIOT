// Rust — tests/simulator.rs — the circuit rules the Mora engine established.
use serde_json::{Value, json};

fn run(mut request: Value) -> Value {
    let defaults = [
        ("distance_cm", json!(30)),
        ("temp_c", json!(25)),
        ("humidity_pct", json!(55)),
        ("pot_value", json!(512)),
        ("light_pct", json!(60)),
        ("pir_motion", json!(false)),
        ("button_pressed", json!({})),
    ];
    let object = request.as_object_mut().unwrap();
    for (key, value) in defaults {
        object.entry(key).or_insert(value);
    }
    let parsed: learningiot::simulator::SimRequest = serde_json::from_value(request).unwrap();
    assert!(parsed.valid());
    serde_json::to_value(learningiot::simulator::simulate(&parsed)).unwrap()
}
fn led_sketch() -> &'static str {
    "void setup() {\n  pinMode(2, OUTPUT);\n}\nvoid loop() {\n  digitalWrite(2, HIGH);\n  delay(500);\n}"
}

#[test]
fn wired_led_lights_up_through_a_resistor() {
    let result = run(json!({"board":"ESP32","code":led_sketch(),
        "parts":[{"id":"res1","kind":"resistor","label":"Resistor 220","value":220},{"id":"led1","kind":"led","label":"LED 1","value":0}],
        "wires":[{"from_pin":"esp:D2","to_pin":"res1:1"},{"from_pin":"res1:2","to_pin":"led1:A"},{"from_pin":"led1:C","to_pin":"esp:GND2"}]}));
    assert_eq!(result["ok"], true);
    assert_eq!(result["warnings"].as_array().unwrap().len(), 0);
    assert_eq!(result["final_leds"], json!(["led1"]));
}

#[test]
fn an_unwired_cathode_keeps_the_led_dark_and_warns() {
    let result = run(json!({"board":"ESP32","code":led_sketch(),
        "parts":[{"id":"led1","kind":"led","label":"LED 1","value":0}],
        "wires":[{"from_pin":"esp:D2","to_pin":"led1:A"}]}));
    assert_eq!(result["ok"], true);
    assert_eq!(result["final_leds"], json!([]));
    assert!(!result["warnings"].as_array().unwrap().is_empty());
}

#[test]
fn a_led_without_a_resistor_lights_and_warns_about_current() {
    let result = run(json!({"board":"ESP32","code":led_sketch(),
        "parts":[{"id":"led1","kind":"led","label":"LED 1","value":0}],
        "wires":[{"from_pin":"esp:D2","to_pin":"led1:A"},{"from_pin":"led1:C","to_pin":"esp:GND2"}]}));
    assert_eq!(result["final_leds"], json!(["led1"]));
    assert!(!result["warnings"].as_array().unwrap().is_empty());
}

#[test]
fn a_close_reading_drives_the_alarm_branch() {
    let result = run(json!({"board":"ESP32","distance_cm":12,
        "code":"void setup() {\n  pinMode(2, OUTPUT);\n  pinMode(19, OUTPUT);\n}\nvoid loop() {\n  int jarak = readDistanceCm();\n  if (jarak < 20) {\n    digitalWrite(2, HIGH);\n    tone(19, 1400);\n  } else {\n    digitalWrite(2, LOW);\n    noTone(19);\n  }\n  delay(400);\n}",
        "parts":[{"id":"res1","kind":"resistor","label":"R1","value":220},{"id":"led1","kind":"led","label":"LED Alarm","value":0},{"id":"bz1","kind":"buzzer","label":"Buzzer","value":0}],
        "wires":[{"from_pin":"esp:D2","to_pin":"res1:1"},{"from_pin":"res1:2","to_pin":"led1:A"},{"from_pin":"led1:C","to_pin":"esp:GND2"},{"from_pin":"esp:D19","to_pin":"bz1:+"},{"from_pin":"bz1:-","to_pin":"esp:GND2"}]}));
    assert_eq!(result["final_buzzers"], json!(["bz1"]));
    let steps = result["steps"].as_array().unwrap();
    assert_eq!(steps.last().unwrap()["buzzer_freq"], 1400);
}

#[test]
fn motion_opens_the_smart_door() {
    let result = run(json!({"board":"ESP32","pir_motion":true,
        "code":"void setup() {\n  oledPrint(\"Terkunci\");\n}\nvoid loop() {\n  int gerak = readMotion();\n  if (gerak == HIGH) {\n    oledPrint(\"Terbuka\");\n    servoWrite(5, 90);\n  } else {\n    servoWrite(5, 0);\n  }\n  delay(300);\n}",
        "parts":[{"id":"pir1","kind":"pir","label":"PIR","value":0},{"id":"srv1","kind":"servo","label":"Servo","value":0},{"id":"oled1","kind":"oled","label":"OLED","value":0}],
        "wires":[{"from_pin":"esp:D18","to_pin":"pir1:OUT"},{"from_pin":"esp:D5","to_pin":"srv1:SIG"}]}));
    assert_eq!(result["final_servo_angle"], 90);
    assert_eq!(result["final_oled_text"], "Terbuka");
}

#[test]
fn breadboard_columns_conduct_but_the_center_trench_does_not() {
    let wired = run(json!({"board":"ESP32","code":led_sketch(),
        "parts":[{"id":"bb1","kind":"breadboard","label":"Breadboard","value":0},{"id":"res1","kind":"resistor","label":"Resistor 220","value":220},{"id":"led1","kind":"led","label":"LED 1","value":0}],
        "wires":[{"from_pin":"esp:D2","to_pin":"bb1:a6"},{"from_pin":"res1:1","to_pin":"bb1:c6"},{"from_pin":"res1:2","to_pin":"bb1:c13"},{"from_pin":"led1:A","to_pin":"bb1:b13"},{"from_pin":"led1:C","to_pin":"bb1:b15"},{"from_pin":"bb1:e15","to_pin":"bb1:bn12"},{"from_pin":"bb1:bn1","to_pin":"esp:GND3"}]}));
    assert_eq!(wired["warnings"].as_array().unwrap().len(), 0);
    assert_eq!(wired["final_leds"], json!(["led1"]));
    let across = run(json!({"board":"ESP32","code":led_sketch(),
        "parts":[{"id":"bb1","kind":"breadboard","label":"Breadboard","value":0},{"id":"led1","kind":"led","label":"LED 1","value":0}],
        "wires":[{"from_pin":"esp:D2","to_pin":"bb1:e10"},{"from_pin":"led1:A","to_pin":"bb1:f10"},{"from_pin":"led1:C","to_pin":"esp:GND2"}]}));
    assert_eq!(across["final_leds"], json!([]));
}

#[test]
fn a_button_on_the_breadboard_reads_high() {
    let result = run(json!({"board":"ESP32","button_pressed":{"btn1":true},
        "code":"void setup() {\n  pinMode(4, INPUT);\n  pinMode(2, OUTPUT);\n}\nvoid loop() {\n  int tombol = digitalRead(4);\n  if (tombol == HIGH) {\n    digitalWrite(2, HIGH);\n  } else {\n    digitalWrite(2, LOW);\n  }\n  delay(300);\n}",
        "parts":[{"id":"bb1","kind":"breadboard","label":"Breadboard","value":0},{"id":"btn1","kind":"button","label":"Tombol 1","value":0},{"id":"res1","kind":"resistor","label":"R1","value":220},{"id":"led1","kind":"led","label":"LED 1","value":0}],
        "wires":[{"from_pin":"esp:D4","to_pin":"bb1:a5"},{"from_pin":"btn1:1","to_pin":"bb1:c5"},{"from_pin":"btn1:2","to_pin":"esp:3V3"},{"from_pin":"esp:D2","to_pin":"res1:1"},{"from_pin":"res1:2","to_pin":"led1:A"},{"from_pin":"led1:C","to_pin":"esp:GND2"}]}));
    assert_eq!(result["final_leds"], json!(["led1"]));
}

#[test]
fn wifi_reports_ip_when_the_bench_switch_is_on() {
    let code = "void setup() {\n  Serial.begin(115200);\n  WiFi.begin(\"Wokwi-GUEST\", \"\");\n}\nvoid loop() {\n  int n = WiFi.scanNetworks();\n  int statusWifi = WiFi.status();\n  if (statusWifi == 3) {\n    oledPrint(WiFi.localIP());\n  } else {\n    oledPrint(\"WiFi putus\");\n  }\n  delay(300);\n}";
    let on = run(json!({"board":"ESP32","code":code,"wifi_connected":true,"wifi_ssid":"Wokwi-GUEST","parts":[],"wires":[]}));
    assert_eq!(on["ok"], true);
    assert_eq!(on["final_oled_text"], "10.10.0.2");
    let serials: Vec<&str> = on["steps"].as_array().unwrap().iter().map(|s| s["serial_line"].as_str().unwrap_or("")).collect();
    assert!(serials.iter().any(|s| s.contains("Terhubung ke Wokwi-GUEST")));
    assert!(serials.iter().any(|s| s.contains("WL_CONNECTED (3)")));
    assert!(serials.iter().any(|s| s.contains("3 jaringan")));

    let off = run(json!({"board":"ESP32","code":code,"wifi_connected":false,"parts":[],"wires":[]}));
    assert_eq!(off["ok"], true);
    assert_eq!(off["final_oled_text"], "WiFi putus");
}
