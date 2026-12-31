# Cylinder-fill dynamometer: a bounded accessory load

These are controlled **simulations**, not dyno measurements. The stock strategy selects the air mass. An external engine definition supplies geometry and firing order, and the cell supplies hypothetical mixture, spark, temperatures, pressures and residuals. A shaft accessory takes work out of that same rotating system. Neither the engine model nor the accessory writes a fill, speed estimate, flag or calibration into the controller.

## Reproduce a paired experiment

Build the bench from `emulator/` with `cargo build --release --locked -p eec-bench`. Run the following from this directory with Python 3.11 or later. Each command uses a new session without ledgers and checks the image against the existing experiment and charge profile.

```sh
python3 run-dyno.py CRAJ0 "$AOL3_ROM" --watts 0
python3 run-dyno.py CRAJ0 "$AOL3_ROM"
python3 run-dyno.py ODAL1FA "$ODAL1FA_ROM" --watts 0
python3 run-dyno.py ODAL1FA "$ODAL1FA_ROM"
python3 run-dyno.py BWAK3N2 "$BWAK3N2_ROM" --watts 0
python3 run-dyno.py BWAK3N2 "$BWAK3N2_ROM"
```

For each image also try `--watts 2400 --cap 12` to exercise the torque cap, `--curve` for a speed-dependent brake or `--fixed` for independent timing inputs. Fixed timing does not hold the projected shaft speed. Feedback transfers the two seed waveforms to shaft timing at the first eligible rotating estimate, not at reset. Neither mode is a physical start procedure.

| Definition | Selected publication, bank:PC to RAM | Generator seed | Converter step | Constant brake | Stop after |
|---|---|---|---|---|---|
| [CRAJ0, 4.6 L 4V V8](../CRAJ0/charge.toml) | 0:4031 to 01A0 | 1200 rpm | External 1 after write 8 | 200 N m | 64 writes |
| [ODAL1FA, 5.4 L 3V V8](../ODAL1FA/charge.toml) | 0:50E1 to 10BA | 1200 rpm | External 1 after write 8 | 200 N m | 64 writes |
| [BWAK3N2, 3.5 L 4V V6](../BWAK3N2/charge.toml) | 0:4FE7 to 0156 | 1600 rpm | On-chip 8 after write 10 | 150 N m | 46 writes |

**FACT, experiment inputs:** The V8 external-converter step is 24576 to 32768 counts. The V6 on-chip step is 512 to 256 counts. It exercises the crank preparation path, not another MAF channel. The V6 profile admits only the positively identified source. A rejected publication is not replaced with a guessed estimate.

**INFERENCE:** The [mass scale](../8065-charge-scale.md), clocks and mechanical assumptions retain their existing uncertainty. The specified ODAL1FA 3V and BWAK3N2 3.5 L test engines are not claims about the [candidate donor harnesses](../sad-4.14/README.md). The charge model does not establish an injector, ignition or cylinder-to-connector assignment.

## What the model checks

The optional accessory is a positive shaft-power demand limited by a maximum resisting torque. The two are separate from the dynamometer command. At each sector start, torque is the smaller of the cap and power divided by angular speed in radians per second. Work is the held torque times angle, not requested watts times elapsed time. The default inertia is 1 kg m². The optional brake curve is linear from zero to the chosen brake at the seed rpm, then level.

The sector history records the publication and its producing instruction independently from the latest live sample. The replay checks the publication time, raw value, source, source time, writer, firing order, accumulated air and energy balance. One publication can feed more than one sector. A later publication cannot relabel an earlier sector. The output separates completed sector accessory work from total accessory work, which can include partial rotation.

## D1: same stopping event, different demand

**FACT, model output:** With feedback, the no-accessory control and 1.2 kW, 20 N m cap runs reached the same number of selected writes and completed sectors in each pair. Speeds are projections at the final monitored publication. They are not speed commands or observed road rpm.

| Image | Completed sectors | Control rpm | Loaded rpm | Total accessory work | Capped sectors at 2.4 kW, 12 N m |
|---|---:|---:|---:|---:|---:|
| CRAJ0 | 62 | 1652.51 | 1602.60 | 859.84 J | 62 of 62 |
| ODAL1FA | 59 | 2082.82 | 2049.32 | 664.95 J | 49 of 59 |
| BWAK3N2 | 41 | 2205.78 | 2183.61 | 522.18 J | 21 of 41 |

At 2.4 kW and 12 N m the transition is about 1910 rpm. The last column is a third run, not the 1.2 kW column. For a counterexample to an uninterrupted run use CRAJ0 with `--load 350` and the default feedback and accessory. Check the returned `end` and `status` rather than assuming every requested write occurred. A watch window can end without another publication, and a stale modeled shaft is not proof of a real stall. See each strategy's PIP return note in the [SAD index](../sad-4.14/README.md).
