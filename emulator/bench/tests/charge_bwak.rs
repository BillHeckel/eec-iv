//! Stock compact R2, separate from the two race images and full export.
use eec_bench::{handle_line, replay};
use eec_emu::charge::ChargeProfile;
use eec_emu::session::Session;
use serde_json::{json, Value};
use std::path::Path;

const PROFILE: &str = include_str!("../../../research/09-calibrations/BWAK3N2/charge.toml");
const ENGINE: &str = include_str!("../../definitions/engines/ford-duratec-3.5-24v-v6.toml");
const CELL: &str = include_str!("../../../research/09-calibrations/BWAK3N2/cell.toml");
const SHAFT: &str = include_str!("../../../research/09-calibrations/BWAK3N2/shaft.toml");

#[test]
fn stock_profile_has_six_cylinders_and_an_explicit_gate() {
    let p = ChargeProfile::parse(PROFILE).unwrap();
    assert_eq!((p.cylinders, p.valves_per_cylinder, p.litres), (6, 4, 3.5));
    // A missing half of a guard is not an unconditional selector.
    assert!(ChargeProfile::parse(&PROFILE.replace(", bit = 7", "")).is_err());
}

fn ask(s: &mut Session, q: Value) -> Value {
    let r = handle_line(s, &q.to_string(), Path::new(".")).unwrap();
    assert_eq!(r["ok"], true, "{}: {}", q["cmd"], r["error"]);
    if q["cmd"] == "run" {
        assert_eq!(r["illegal"], 0);
        assert_eq!(r["watchdog_resets"], 0);
    }
    r
}

fn read(s: &mut Session, expr: &str) -> f64 {
    ask(s, json!({"cmd":"eval","expr":expr}))["value"]
        .as_f64()
        .unwrap()
}

fn watch(s: &mut Session, addr: &str, condition: &str, writer: &str) {
    ask(
        s,
        json!({"cmd":"watch","addr":addr,"on":"write","len":2,"condition":condition}),
    );
    let r = ask(s, json!({"cmd":"run","instructions":2000000}));
    assert_eq!(r["stop"]["by"], writer);
    assert_eq!(r["stop"]["addr"], addr);
    ask(s, json!({"cmd":"unwatch"}));
}

fn foreground(s: &mut Session, expected: u64) -> Value {
    watch(s, "0x0156", "bank==0 && pc==0x4FEA", "0:0x4FE7");
    let c = ask(s, json!({"cmd":"charge"}));
    let f = &c["fill"];
    assert_eq!(c["rejected"], 0);
    assert_eq!(f["age_states"], 0);
    assert_eq!(f["source"], "crank");
    assert_eq!(read(s, "byte[0xCA] & 128"), 128.0);
    assert_eq!(read(s, "word[0x1214]"), expected as f64);
    assert_eq!(read(s, "word[0x0156]"), expected as f64);
    assert_eq!(f["raw"], expected);
    assert_eq!(f["reference"], 5625);
    let ratio = (expected * 32768 / 5625).min(65535);
    assert_eq!(f["load_q15"], ratio);
    let grams = expected as f64 * 453.59237 / 4194304.0;
    assert!((f["grams_inferred"].as_f64().unwrap() - grams).abs() < 1e-12);
    watch(s, "0x1288", "bank==0 && pc==0x5105", "0:0x5101");
    assert_eq!(read(s, "word[0x1288]"), ratio as f64);
    c
}

fn stock() -> Session {
    let path = std::env::var("BWAK3N2_ROM").unwrap();
    let mut s = Session::new();
    s.use_no_ledgers();
    let load = ask(
        &mut s,
        json!({"cmd":"load","path":path,"bank_map":[0,1,9,8],
        "short_bank":1,"states_per_second":8000000,"image_hash":"fnv1a64:8b37c7ba93993560"}),
    );
    assert_eq!(load["identity"]["calibration"], "0233d5ba1598f3d4");
    assert_eq!(load["ledger_state"], "none");
    ask(&mut s, json!({"cmd":"charge_plant","profile":PROFILE}));
    s
}

fn stimulus(s: &mut Session) {
    ask(s, json!({"cmd":"set_ext","channel":1,"counts":24576}));
    ask(s, json!({"cmd":"set_pip_rpm","rpm":1600,"pips_per_rev":3}));
    ask(
        s,
        json!({"cmd":"set_hsi_pulse","pin":6,"high_states":500000,"low_states":100000}),
    );
}

#[test]
#[ignore = "set BWAK3N2_ROM to the unmodified compact stock R2 image"]
fn background_changes_ram_but_only_foreground_publishes() {
    let mut s = stock();
    ask(&mut s, json!({"cmd":"run","instructions":200000}));
    stimulus(&mut s);
    let first = foreground(&mut s, 2097);
    assert_eq!(first["publications"], 1);
    assert_eq!(first["fill"]["speed_raw"], 0);
    ask(&mut s, json!({"cmd":"break","addr":"8:0x67A9"}));
    let r = ask(&mut s, json!({"cmd":"run","instructions":2000000}));
    assert_eq!(r["stop"]["addr"], "8:0x67A9");
    let before = ask(&mut s, json!({"cmd":"charge"}));
    assert_eq!(read(&mut s, "word[0x0156]"), 2097.0);
    assert_eq!(read(&mut s, "word[0x1214]"), 5703.0);
    ask(&mut s, json!({"cmd":"unbreak"}));
    watch(&mut s, "0x0156", "bank==8 && pc==0x67AC", "8:0x67A9");
    let after = ask(&mut s, json!({"cmd":"charge"}));
    assert_eq!(read(&mut s, "word[0x0156]"), 5703.0);
    assert_eq!(after["publications"], before["publications"]);
    assert_eq!(after["fill"]["states"], before["fill"]["states"]);
    assert_eq!(after["fill"]["raw"], 2097);
    let next = foreground(&mut s, 5703);
    assert_eq!(
        next["publications"],
        after["publications"].as_u64().unwrap() + 1
    );
    assert_eq!(next["fill"]["speed_raw"], 6400);
    assert_eq!(next["fill"]["speed_states"], next["speed_update"]["states"]);
    assert_eq!(next["fill"]["speed_age_states"], 67377);
    assert_eq!(read(&mut s, "word[0x1216]"), 2465.0);
}

#[test]
#[ignore = "set BWAK3N2_ROM to the unmodified compact stock R2 image"]
fn conditional_shaft_load_is_not_a_controller_input() {
    let mut first = Vec::new();
    let mut endpoints = Vec::new();
    for load in [150, 350] {
        let mut s = stock();
        let drive = SHAFT.replace("load_nm = 150", &format!("load_nm = {load}"));
        ask(
            &mut s,
            json!({"cmd":"charge_engine","engine":ENGINE,"cell":format!("{CELL}\n{drive}")}),
        );
        ask(&mut s, json!({"cmd":"break","addr":"8:0x6A74"}));
        let start = ask(&mut s, json!({"cmd":"run","instructions":2200000}));
        assert_eq!(start["stop"]["addr"], "8:0x6A74");
        ask(&mut s, json!({"cmd":"unbreak"}));
        stimulus(&mut s);
        for n in 1..=16 {
            let c = foreground(&mut s, 5703);
            assert_eq!(c["publications"], n);
            assert_eq!(c["feedback_active"], false);
            assert_eq!(c["max_age_states"], 400000);
            let signals = json!([c["fill"], c["speed_update"], c["engine"]]);
            if load == 150 {
                first.push(signals);
            } else {
                assert_eq!(signals, first[n - 1]);
            }
            let shaft = &c["shaft"];
            if n < 5 {
                assert_eq!(c["engine"]["status"], "stopped");
                assert!(c["engine"]["point"].is_null());
                assert_eq!(shaft["status"], "waiting");
                continue;
            }
            let point = &c["engine"]["point"];
            let mass = 5703.0 * 0.45359237 / 4194304.0;
            assert_eq!(c["engine"]["status"], "conditional");
            assert_eq!(point["rpm"].as_f64(), Some(1600.0));
            assert!((point["air_kg"].as_f64().unwrap() - mass).abs() < 1e-14);
            assert_eq!(shaft["status"], "running");
            let number = |key: &str| shaft[key].as_f64().unwrap();
            let initial_j = 0.5 * (1600.0 * std::f64::consts::PI / 30.0).powi(2);
            let residual = number("kinetic_j") - initial_j - number("brake_j") + number("load_j");
            assert!(residual.abs() < 1e-8);
            assert!(
                (number("load_j") - f64::from(load) * number("angle_deg").to_radians()).abs()
                    < 1e-8
            );
            assert_eq!(number("completed"), (number("angle_deg") / 120.0).floor());
            assert!((number("air_kg") - number("completed") * mass).abs() < 1e-13);
            if n == 16 {
                assert_eq!(shaft["completed"], if load == 150 { 11 } else { 10 });
                endpoints.push(number("rpm"));
            }
        }
        let log = ask(&mut s, json!({"cmd":"log"}));
        assert_eq!(log["truncated"], false);
        let mut fresh = Session::new();
        let result = replay(
            &mut fresh,
            log.to_string().as_bytes(),
            std::io::sink(),
            Path::new("."),
        )
        .unwrap();
        assert_eq!(result.errors, 0);
        for cmd in ["charge", "inputs"] {
            assert_eq!(
                ask(&mut fresh, json!({"cmd":cmd})),
                ask(&mut s, json!({"cmd":cmd}))
            );
        }
    }
    assert!(endpoints[0] > 1600.0 && endpoints[1] < 1600.0);
}
