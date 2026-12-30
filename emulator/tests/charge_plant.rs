//! A generated 8065 program and a deliberately different mass and speed scale.
//! No corpus, ledger, host RAM writes or calibration edits.
use eec_emu::image::BankLayout;
use eec_emu::session::{Command, RunLength, Session};

fn fixture(raw: u16, reference: u16) -> (Session, String) {
    generated(raw, reference, 4, 2000)
}

fn generated(raw: u16, reference: u16, cylinders: u8, speed: u16) -> (Session, String) {
    let mut s = Session::new();
    let mut image = vec![0xff; 0x36000];
    let [lo, hi] = raw.to_le_bytes();
    let [sl, sh] = speed.to_le_bytes();
    // Load source R30, load speed R36, store R30 through the odd direct
    // spelling of 0142, then jump back to just the store.
    image[0x28000..0x2800d].copy_from_slice(&[
        0xa1, lo, hi, 0x30, 0xa1, sl, sh, 0x36, 0xc0, 0x43, 0x30, 0x27, 0xfb,
    ]);
    image[0xe800..0xe802].copy_from_slice(&reference.to_le_bytes());
    image[0xe802] = cylinders;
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
cylinders = {cylinders}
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

const ENGINE: &str = include_str!("../definitions/engines/ford-modular-5.4-sohc-3v.toml");
const CELL: &str = include_str!("../../research/09-calibrations/ODAL1FA/cell.toml");

fn cell_session(raw: u16, reference: u16, speed: u16) -> Session {
    let (mut s, text) = generated(raw, reference, 8, speed);
    let profile = text.replace("litres = 1.6", "litres = 5.4").replace("valves_per_cylinder = 2", "valves_per_cylinder = 3");
    s.execute(Command::ChargePlant { profile: Some(profile) }).unwrap();
    s.execute(Command::ChargeEngine { engine: ENGINE.into(), cell: CELL.into() }).unwrap();
    s
}

#[test]
fn cylinder_mass_drives_the_cycle_not_the_reference() {
    use eec_emu::charge::CycleStatus;
    let point = |raw, reference| {
        let mut s = cell_session(raw, reference, 2400);
        assert_eq!(plant(&s).cycle_at(0), CycleStatus::Waiting);
        run(&mut s, 3);
        let p = plant(&s);
        let CycleStatus::Point(c) = p.cycle_at(p.fill().unwrap().states) else { panic!("no cycle") };
        c
    };
    let full = point(1000, 2000);
    let half = point(500, 2000);
    let zero = point(0, 2000);
    assert_eq!(full, point(1000, 100)); // ratio saturated, air unchanged
    assert!((full.input.m_air - 0.00045359237).abs() < 1e-14);
    assert_eq!(full.input.rpm, 1200.0);
    assert_eq!(full.output.q_fuel_j, 2.0 * half.output.q_fuel_j);
    assert!(full.output.work_j > half.output.work_j && full.brake_nm > half.brake_nm);
    assert!(zero.output.misfire && zero.brake_nm < 0.0);
    assert_eq!((zero.output.work_j, zero.output.q_fuel_j), (0.0, 0.0));
}

#[test]
fn conditional_only_while_fresh_and_rotating() {
    use eec_emu::charge::CycleStatus;
    let mut s = cell_session(1000, 1200, 0);
    run(&mut s, 3);
    assert_eq!(plant(&s).cycle_at(plant(&s).fill().unwrap().states), CycleStatus::Stopped);
    let mut s = cell_session(1000, 1200, 2400);
    run(&mut s, 3);
    let t = plant(&s).fill().unwrap().states;
    assert!(matches!(plant(&s).cycle_at(t + 312500), CycleStatus::Point(_)));
    assert_eq!(plant(&s).cycle_at(t + 312501), CycleStatus::Stale);
    assert_eq!(plant(&s).cycle_at(t - 1), CycleStatus::Stale);
    let obs = s.execute(Command::Charge).unwrap();
    s.execute(Command::Snapshot { name: "cell".into() }).unwrap();
    s.execute(Command::Reset).unwrap();
    assert_eq!(plant(&s).cycle_at(0), CycleStatus::Waiting);
    s.execute(Command::Restore { name: "cell".into() }).unwrap();
    assert_eq!(s.execute(Command::Charge).unwrap(), obs);
    let n = s.log().len();
    for (engine, cell) in [
        (ENGINE.replace("90.2208", "100"), CELL.into()),
        (ENGINE.replace("v = 3,", "v = 4,"), CELL.into()),
        (ENGINE.into(), CELL.replace("lambda = 1.0", "lambda = 0")),
        (ENGINE.into(), format!("{CELL}\nm_air = 1")),
        (ENGINE.into(), " ".repeat(16385)),
    ] {
        assert!(s.execute(Command::ChargeEngine { engine, cell }).is_err());
    }
    assert_eq!(s.execute(Command::Charge).unwrap(), obs);
    assert_eq!(s.log().len(), n);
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
