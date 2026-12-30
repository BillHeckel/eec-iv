//! A local-image regression for the S6 and FB6 experiments. No ROM in
//! the test or executable. The recipe contains only bench requests.
use eec_bench::{handle_line, parse_command, replay};
use eec_emu::session::{BankLayout, Command, Session};
use serde_json::{json, Value};
use std::path::Path;

const RECIPE: &str = include_str!("../../../research/09-calibrations/ODAL1FA/experiment.json");
const PROFILE: &str = include_str!("../../../research/09-calibrations/ODAL1FA/charge.toml");
const ENGINE: &str = include_str!("../../definitions/engines/ford-modular-5.4-sohc-3v.toml");
const CELL: &str = include_str!("../../../research/09-calibrations/ODAL1FA/cell.toml");
const SHAFT: &str = include_str!("../../../research/09-calibrations/ODAL1FA/shaft.toml");

fn request(s: &mut Session, q: &Value) -> Value {
    let r = handle_line(s, &q.to_string(), Path::new(".")).unwrap();
    assert_eq!(r["ok"], true, "{}: {}", q["cmd"], r["error"]);
    if q["cmd"] == "run" {
        assert_eq!(r["illegal"], 0);
        assert_eq!(r["watchdog_resets"], 0);
    }
    r
}

fn attachments() -> [Value; 2] {
    [
        json!({"cmd":"charge_plant","profile":PROFILE}),
        json!({"cmd":"charge_engine","engine":ENGINE,"cell":format!("{CELL}\n{SHAFT}")}),
    ]
}

#[test]
fn recipe_parses_and_refuses_an_unrelated_image() {
    let plan: Value = serde_json::from_str(RECIPE).unwrap();
    for group in ["stimulus", "observe", "sample"] {
        for q in plan[group].as_array().unwrap() {
            parse_command(q, Path::new(".")).unwrap();
        }
    }
    parse_command(&plan["feedback"], Path::new(".")).unwrap();
    let mut s = Session::new();
    let load = &plan["load"];
    assert!(load.get("path").is_none());
    let layout = BankLayout {
        map: serde_json::from_value(load["bank_map"].clone()).unwrap(),
        short: serde_json::from_value(load["short_bank"].clone()).unwrap(),
    };
    s.execute(Command::LoadAtRate {
        path: "generated".into(),
        image: vec![0xff; 0x36000],
        states_per_second: load["states_per_second"].as_u64().unwrap(),
        layout: Some(layout),
    })
    .unwrap();
    for (q, reason) in attachments()
        .into_iter()
        .zip(["image identity", "attach charge_plant first"])
    {
        let cmd = parse_command(&q, Path::new(".")).unwrap();
        let error = s.execute(cmd).unwrap_err();
        assert!(error.contains(reason), "{error}");
    }
    assert_eq!(request(&mut s, &json!({"cmd":"charge"}))["attached"], false);
}

#[test]
#[ignore = "set ODAL1FA_ROM to the local, original compact R6 image"]
fn compare_open_and_feedback_at_the_same_foreground_writes() {
    let path = std::env::var("ODAL1FA_ROM").expect("ODAL1FA_ROM must name a local R6 image");
    let mut plan: Value = serde_json::from_str(RECIPE).unwrap();
    plan["load"]["path"] = json!(path);
    assert_eq!(plan["samples"], 16);
    for feedback in [false, true] {
        let mut s = Session::new();
        s.use_no_ledgers();
        let load = request(&mut s, &plan["load"]);
        assert_eq!(load["size"], 221184);
        assert_eq!(load["states_per_second"], 9_000_000);
        assert_eq!(load["identity"]["calibration"], "968d52029ac206e0");
        assert_eq!(
            load["ledger_state"], "none",
            "use a copy without a sidecar ledger"
        );
        for q in attachments() {
            request(&mut s, &q);
        }
        for q in plan["stimulus"].as_array().unwrap() {
            request(&mut s, q);
        }
        if feedback {
            request(&mut s, &plan["feedback"]);
        }
        for q in plan["observe"].as_array().unwrap() {
            request(&mut s, q);
        }
        for n in 1..=16 {
            let replies: Vec<_> = plan["sample"]
                .as_array()
                .unwrap()
                .iter()
                .map(|q| request(&mut s, q))
                .collect();
            let [before, after, c, pins] = replies.as_slice() else {
                panic!("sample shape")
            };
            assert_eq!(before["stop"]["addr"], "0:0x50E1");
            assert_eq!(after["instructions"], 1);
            assert_eq!(after["stop"]["by"], "0:0x50E1");
            assert_eq!(after["stop"]["addr"], "0x10BA");
            assert_eq!(after["pc"], "0:0x50E5");
            assert_eq!(c["publications"], n);
            assert_eq!(c["rejected"], 0);
            assert_eq!(c["feedback_active"], feedback && n >= 5);
            assert_eq!(pins["owned_hsi"], if feedback { 65 } else { 0 });
            let f = &c["fill"];
            assert_eq!(f["age_states"], 0);
            let raw = f["raw"].as_u64().unwrap();
            let read = |s: &mut Session, expr| {
                request(s, &json!({"cmd":"eval","expr":expr}))["value"]
                    .as_f64()
                    .unwrap()
            };
            assert_eq!(read(&mut s, "word[0x10BA]"), raw as f64);
            assert_eq!(
                read(&mut s, "word[0x0186]"),
                f["speed_raw"].as_f64().unwrap()
            );
            // Independent reads at the post-store stop, not a lookup by
            // the plant's reported name. See Q2-Q4 for the stock switches.
            let (source, expr) = if read(&mut s, "byte[0x96] & 128") != 0.0 {
                ("crank", "word[0x075C]")
            } else if read(&mut s, "byte[0xAA] & 1") != 0.0 {
                ("alternate", "word[0x075A]")
            } else {
                ("normal", "word[0x0752]")
            };
            assert_eq!(f["source"], source);
            assert_eq!(read(&mut s, expr), raw as f64);
            assert_eq!(f["reference"], 7646);
            assert_eq!(f["load_q15"], (raw * 32768 / 7646).min(65535));
            let kg = raw as f64 * 0.45359237 / 4194304.0;
            if n < 5 {
                assert_eq!(c["shaft"]["status"], "waiting");
                assert!(f["speed_states"].is_null());
            } else {
                assert_eq!(c["shaft"]["status"], "running");
                let writers = request(
                    &mut s,
                    &json!({"cmd":"last_writer","addr":"0x0186","len":2}),
                );
                let writes = writers["writes"].as_array().unwrap();
                assert_eq!(writes.len(), 2);
                assert!(writes.iter().all(|w| w["pc"] == "0:0x344F"));
                assert_eq!(c["speed_update"]["states"], f["speed_states"]);
                assert_eq!(c["speed_update"]["raw"], f["speed_raw"]);
                assert!((c["engine"]["point"]["air_kg"].as_f64().unwrap() - kg).abs() < 1e-14);
                assert_eq!(
                    f["speed_states"].as_u64().unwrap() + f["speed_age_states"].as_u64().unwrap(),
                    f["states"].as_u64().unwrap()
                );
            }
            if n == 5 {
                assert_eq!(f["source"], "normal");
                assert_eq!(raw, 4122);
                assert_eq!(f["speed_raw"], 4799);
                assert_eq!(c["shaft"]["latched_raw"], raw);
                assert_eq!(c["shaft"]["completed"], 0);
            }
            if n == 16 {
                // The first four writes preceded motion, and the fifth
                // started a sector. A store isn't a sector boundary.
                assert_eq!(c["shaft"]["completed"], 11);
                assert_eq!(f["speed_raw"], if feedback { 5151 } else { 4799 });
                assert_eq!(raw, if feedback { 5997 } else { 6059 });
            }
        }
        let log = request(&mut s, &json!({"cmd":"log"}));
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
            let q = json!({"cmd":cmd});
            assert_eq!(request(&mut fresh, &q), request(&mut s, &q));
        }
    }
}
