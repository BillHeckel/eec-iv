//! A generated 8065 program and a deliberately different mass and speed scale.
//! No corpus, ledger, host RAM writes or calibration edits.
use eec_emu::image::BankLayout;
use eec_emu::session::{Command, RunLength, Session};

fn fixture(raw: u16, reference: u16) -> (Session, String) {
    let mut s = Session::new();
    let mut image = vec![0xff; 0x36000];
    let [lo, hi] = raw.to_le_bytes();
    // Load source R30, load speed R36, store R30 through the odd direct
    // spelling of 0142, then jump back to just the store.
    image[0x28000..0x2800d].copy_from_slice(&[
        0xa1, lo, hi, 0x30, 0xa1, 0xd0, 0x07, 0x36, 0xc0, 0x43, 0x30, 0x27, 0xfb,
    ]);
    image[0xe800..0xe802].copy_from_slice(&reference.to_le_bytes());
    image[0xe802] = 4;
    let layout = BankLayout { map: vec![0, 1, 9, 8], short: Some(1) };
    s.execute(Command::LoadAtRate {
        path: "generated".into(), image, layout: Some(layout), states_per_second: 6_250_000,
    }).unwrap();
    let id = s.identity().unwrap();
    let text = format!(r#"
name = "generated"
src = "Test fixture"
strategy = "{}"
calibration = "{}"
states_per_second = 6250000
litres = 1.6
cylinders = 4
valves_per_cylinder = 2
count_at = "1:0x2802"
divisor = "1:0x2800"
writer = "8:0x2008"
next_pc = "8:0x200B"
selected = "0x0142"
speed = "0x0036"
speed_counts_per_rpm = 2
counts_per_lb = 1000000
sources = [{{name = "direct", word = "0x0030"}}]
"#, id.key(), id.calibration);
    (s, text)
}

fn run(s: &mut Session, n: u64) {
    s.execute(Command::Run(RunLength::Instructions(n))).unwrap();
}

fn plant(s: &Session) -> &eec_emu::charge::ChargePlant {
    s.runtime().unwrap().charge.as_deref().unwrap()
}

#[test]
fn sample_after_the_store_including_repeated_identical_writes() {
    let (mut s, profile) = fixture(1000, 2000);
    s.execute(Command::ChargePlant { profile: Some(profile) }).unwrap();
    run(&mut s, 2);
    assert_eq!(plant(&s).fill(), None);
    run(&mut s, 1);
    let f = plant(&s).fill().unwrap();
    assert_eq!((f.raw, f.reference, f.load_q15, f.saturated), (1000, 2000, 16384, false));
    assert_eq!(f.rpm, 1000.0);
    assert!((f.grams - 0.45359237).abs() < 1e-10);
    assert!((f.cyl_air_kgh - 54.4310844).abs() < 1e-9);
    assert_eq!(plant(&s).source(), Some("direct"));
    s.execute(Command::Snapshot { name: "first".into() }).unwrap();
    run(&mut s, 2);
    assert_eq!(plant(&s).publications(), 2);
    assert!(plant(&s).fill().unwrap().states > f.states);
    s.execute(Command::Restore { name: "first".into() }).unwrap();
    assert_eq!(plant(&s).fill(), Some(f));
    s.execute(Command::Reset).unwrap();
    assert_eq!(plant(&s).publications(), 0);
    assert_eq!(plant(&s).fill(), None);
    s.execute(Command::ChargePlant { profile: None }).unwrap();
    assert!(s.runtime().unwrap().charge.is_none());
}

#[test]
fn zero_is_data_and_saturation_only_limits_the_ratio() {
    for (raw, load, sat) in [(0, 0, false), (1999, 65503, false), (2000, 65535, true), (65535, 65535, true)] {
        let (mut s, profile) = fixture(raw, 1000);
        s.execute(Command::ChargePlant { profile: Some(profile) }).unwrap();
        run(&mut s, 3);
        let f = plant(&s).fill().unwrap();
        assert_eq!((f.raw, f.load_q15, f.saturated), (raw, load, sat));
    }
}

#[test]
fn bad_binding_is_atomic_and_bad_source_is_not_a_fallback() {
    let (mut s, text) = fixture(1234, 1000);
    s.execute(Command::ChargePlant { profile: Some(text.clone()) }).unwrap();
    let log = s.log().len();
    for profile in [
        text.replace("6250000", "6000000"), text.replace("cylinders = 4", "cylinders = 3"),
        text.replace("0x0030", "0x0031"), text.replace("1:0x2800", "1:0xE000"),
        text.replace("8:0x200B", "9:0x200B"), text.replace("0x0142", "0x2000"),
        text.replace("1000000", "0"), text.replace(&s.identity().unwrap().calibration.to_string(), "0123456789abcdef"),
        format!("{text}\nunknown = 3"), " ".repeat(eec_emu::charge::MAX_PROFILE_BYTES + 1),
    ] {
        assert!(s.execute(Command::ChargePlant { profile: Some(profile) }).is_err());
        assert_eq!(s.log().len(), log);
    }
    run(&mut s, 3);
    assert_eq!(plant(&s).fill().unwrap().raw, 1234);
    s.execute(Command::ChargePlant { profile: Some(text.replace("0x0030", "0x0036")) }).unwrap();
    run(&mut s, 2);
    assert_eq!(plant(&s).rejected(), 1);
    assert_eq!(plant(&s).fill(), None);
    let (mut s, profile) = fixture(1, 0);
    assert!(s.execute(Command::ChargePlant { profile: Some(profile) }).is_err());
}
