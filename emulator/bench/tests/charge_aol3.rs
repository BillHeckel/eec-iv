//! R1 only. Fetch the profile at run time; no research data in the binary.
use eec_bench::handle_line;
use eec_emu::charge::ChargeProfile;
use eec_emu::session::{Command, Session};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../research/09-calibrations/CRAJ0")
}

fn profile() -> String {
    std::fs::read_to_string(data().join("charge.toml")).unwrap()
}

fn line(s: &mut Session, q: Value) -> Value {
    handle_line(s, &q.to_string(), Path::new(".")).unwrap()
}

fn ask(s: &mut Session, q: Value) -> Value {
    let r = line(s, q);
    assert_eq!(r["ok"], true, "{r}");
    if r["cmd"] == "run" {
        assert_eq!(r["illegal"], 0);
        assert_eq!(r["watchdog_resets"], 0);
    }
    r
}

fn read(s: &mut Session, expr: &str) -> u64 {
    let v = ask(s, json!({"cmd":"eval","expr":expr}))["value"]
        .as_f64()
        .unwrap();
    assert_eq!(v, v as u64 as f64);
    v as u64
}

fn load(image: &str, rate: u64) -> Session {
    let mut s = Session::new();
    s.use_no_ledgers();
    let r = ask(
        &mut s,
        json!({"cmd":"load","path":data().join("roms").join(image),"states_per_second":rate}),
    );
    assert_eq!(r["size"], 262144);
    // The explicit corpus path discovers the neighbouring group even
    // with no installed library. Test the bare image separately below.
    assert_eq!(r["ledger_state"], "beside");
    assert_eq!(r["edits"], 0);
    assert_eq!(r["states_per_second"], rate);
    s
}

#[test]
fn external_profile_declares_reference_geometry() {
    let p = ChargeProfile::parse(&profile()).unwrap();
    assert_eq!((p.cylinders, p.litres, p.valves_per_cylinder), (8, 4.6, 4));
}

#[test]
fn a_shared_code_key_is_not_a_calibration_or_clock_match() {
    for (image, rate, reason) in [
        ("LAQ2.BIN", 7_000_000, "image identity"),
        ("AOL3.BIN", 9_000_000, "machine clock"),
    ] {
        let mut s = load(image, rate);
        let r = line(&mut s, json!({"cmd":"charge_plant","profile":profile()}));
        assert_eq!(r["ok"], false);
        assert!(r["error"].as_str().unwrap().contains(reason), "{r}");
        assert_eq!(ask(&mut s, json!({"cmd":"charge"}))["attached"], false);
    }
}

fn air() -> Session {
    let mut s = load("AOL3.BIN", 7_000_000);
    ask(&mut s, json!({"cmd":"charge_plant","profile":profile()}));
    s
}

fn seed(s: &mut Session) {
    ask(s, json!({"cmd":"run","instructions":200000}));
    assert_eq!(ask(s, json!({"cmd":"charge"}))["publications"], 0);
    ask(s, json!({"cmd":"set_ext","channel":1,"counts":24576}));
    ask(s, json!({"cmd":"set_pip_rpm","rpm":1200,"pips_per_rev":4}));
    ask(
        s,
        json!({"cmd":"set_hsi_pulse","pin":6,"high_states":612500,"low_states":87500}),
    );
}

fn observe(s: &mut Session) {
    ask(
        s,
        json!({"cmd":"watch","addr":"0x01A0","len":2,"on":"write","condition":"bank==0 && pc==0x4034"}),
    );
}

fn sample(s: &mut Session, n: u64) -> Value {
    let r = ask(s, json!({"cmd":"run","instructions":400000}));
    assert_eq!(r["stop"]["by"], "0:0x4031");
    assert_eq!(r["pc"], "0:0x4034");
    let c = ask(s, json!({"cmd":"charge"}));
    assert_eq!(c["publications"], n);
    assert_eq!(c["rejected"], 0);
    let f = &c["fill"];
    let (arm, expr) = if read(s, "byte[0x9A]") & 128 != 0 {
        ("crank", "word[0x02AA]")
    } else if read(s, "byte[0xAB]") & 1 != 0 {
        ("alternate", "word[0x02A8]")
    } else {
        ("normal", "word[0x029E]")
    };
    let raw = read(s, expr);
    assert_eq!(raw, read(s, "word[0x01A0]"));
    assert_eq!(f["raw"], raw);
    assert_eq!(f["source"], arm);
    assert_eq!(f["reference"], 6514);
    assert_eq!(f["load_q15"], (raw * 32768 / 6514).min(65535));
    assert_eq!(f["age_states"], 0);
    assert_eq!(f["speed_raw"], read(s, "word[0x011C]"));
    assert!(
        (f["grams_inferred"].as_f64().unwrap() - raw as f64 * 453.59237 / 4194304.0).abs() < 1e-12
    );
    c
}

#[test]
fn live_sample_is_neither_meter_nor_background_copy() {
    let mut s = air();
    let mut bare = Session::new();
    bare.use_no_ledgers();
    bare.execute(Command::LoadAtRate {
        path: "AOL3".into(),
        image: std::fs::read(data().join("roms/AOL3.BIN")).unwrap(),
        layout: None,
        states_per_second: 7_000_000,
    })
    .unwrap();
    assert_eq!(
        ask(&mut bare, json!({"cmd":"info"}))["ledger_state"],
        "none"
    );
    ask(&mut bare, json!({"cmd":"charge_plant","profile":profile()}));
    seed(&mut bare);
    observe(&mut bare);
    seed(&mut s);
    observe(&mut s);
    for n in 1..=16 {
        let c = sample(&mut s, n);
        assert_eq!(sample(&mut bare, n), c);
        let f = &c["fill"];
        if n == 1 {
            assert!(f["speed_states"].is_null());
            assert_eq!(f["speed_raw"], 0);
            assert_eq!(f["raw"], 1979);
        } else {
            assert_eq!(c["speed_update"]["states"], f["speed_states"]);
            assert_eq!(
                f["speed_states"].as_u64().unwrap() + f["speed_age_states"].as_u64().unwrap(),
                f["states"].as_u64().unwrap()
            );
        }
        if n == 2 {
            assert_eq!(f["speed_raw"], 4798);
        }
        if n == 9 {
            assert_eq!(f["raw"], 2206);
        }
        if n == 11 {
            assert_eq!(read(&mut s, "word[0x019E]"), 2162);
            assert_eq!(read(&mut s, "word[0x02A0]"), 3124);
            assert_eq!(f["raw"], 4612);
            assert_eq!(f["load_q15"], 23200);
        }
    }
}
