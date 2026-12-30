# ODAL1FA: input, charge and monitor checks

Scope: [R6 only](8065-image-checks.md#reset-observations), calibration
`968d52029ac206e0`. All addresses and register names are hexadecimal;
arithmetic and counts are decimal unless marked otherwise. These are
unmodified-image simulations with no ledger or conventional plant. The
charge experiments specify their own optional models. The [9,000,000
states/s model](8065-image-checks.md#timer-consumers-and-nominal-rates) is
an inference. No pin assignment, physical speed, air-mass unit, shift
quality, emissions result or completed monitor follows from these runs.

## Cylinder-air model

The [external air model](ODAL1FA/charge.toml) is for R6 only. The 5.4 L,
three-valve V8 geometry is specified, not decoded. The count byte is
independently checked. See the [bench interface](../../emulator/bench/README.md#charge_plant-and-charge)
and the [scale derivation](8065-charge-scale.md#mass-scale-and-its-limits).

**FACT (air replay, V6).** On four independent loads, attach before
starting the [V6 diagnostic experiment](8065-charge-scale.md#what-the-strategy-actually-selected).
Read the model after each of the first 16 foreground stores. The model
accepted 64 publications, with 16 crank, 36 alternate and 12 normal.
At input 24576 on publication five the raw result was 4122, the speed
word 4799 and the computed Q15 ratio 17665. At that point using the
meter integral 2952 would give the wrong cylinder air.

**INFERENCE.** The model converts 4122 to about 0.446 g per induction.
The conversion assumes Q22 lb, not a measured mass. The pressure,
physical valve timing, torque and actual sequence of cylinder firings
do not follow from this test. These are air-model checks only.

## Charge-driven cycle experiment

**FACT (C6, simulation only).** Repeat V6 with the
[cycle request](../../emulator/bench/README.md#charge_engine) after each
air attachment. The four independent loads reproduced all 64 accepted
publications at the same states, sources, raw words, speeds and normalized
ratios. Sixteen had zero speed and generated no cycle. For the other 48
the fresh mass supplied to the existing closed-cycle solver agreed with
`raw × 0.45359237 / 4194304` kg, not the reference at 1:2DEA. This is
an implementation check of the [inferred scale](8065-charge-scale.md#mass-scale-and-its-limits),
not independent physical validation.

**INFERENCE (C6).** The requested head and displacement select the
[5.4 L engine definition](../../emulator/definitions/engines/ford-modular-5.4-sohc-3v.toml).
Its [family specifications](https://help.summitracing.com/knowledgebase/article/SR-05467/en-us)
give bore, stroke, rod, compression and mechanical order. They do not
identify an image or prove the injector channel order. The simulation
uses a 0.5 degree integration step and [prescribed cell conditions](ODAL1FA/cell.toml).
Gross work covers IVC to EVO. The reported all-cylinder mean torque
subtracts pumping and [example friction](https://x-engineer.org/mechanical-efficiency-friction-mean-effective-pressure-fmep/).
The pressures set pumping loss only, not mass. Cam angles, burn parameters
and friction are placeholders, not fitted to the result.

**UNKNOWN.** No measured cylinder pressure, crank phase, actuator fuel,
spark, cam phasing or torque here. Input sweeps are diagnostic comparisons,
not necessarily mutually consistent steady operating points. The 50 ms
age cutoff is an experiment policy, not a decoded firmware timeout.

## Open-loop loaded shaft

**FACT (S6, simulation only).** Repeat C6 with the [shaft section](ODAL1FA/shaft.toml)
appended to the cell, then repeat on fresh loads with only the resisting
torque changed from 200 to 400 N m. See the [command example](../../emulator/bench/README.md#optional-loaded-shaft).
All 128 sampled publications matched the respective C6 raw charge, time,
source, speed and load ratio. There were 32 waiting observations and 96
rotating observations. In 34 of the latter the latest raw charge differed
from the one already latched. Substituting the new word retroactively
would give different work. The larger load reduced final shaft speed in
all four comparisons without changing the controller's input waveform.

**INFERENCE (model).** One assumed even-fire sector covers 90 crank
degrees. The projected speed follows angular acceleration equal to net
torque divided by inertia. Over a sector, the equivalent all-cylinder
brake torque times the sector angle in radians gives one cylinder's net
work. The energy check is final minus initial kinetic energy equal to
brake work minus load work, including partial sectors. There is no extra
factor of eight. The 1 kg m² combined inertia and the two brake loads are
explicit experiments, not measured engine or drivetrain parameters.

**UNKNOWN.** The [family redline](https://help.summitracing.com/knowledgebase/article/SR-05467/en-us)
only bounds the projection. No limiter, controller synchronization,
measured actuator response, engine start, sustained idle or load tracking
is implied. The original diagnostic generators still drive the image.

## Simulated timing feedback

**FACT (FB6, simulation only).** Repeat S6 with
[`charge_feedback`](../../emulator/bench/README.md#charge_feedback)
on HSI0 and HSI6 immediately after setting the second generator. Stop
at 0:50E1 and watch the write to 10BA returning at 0:50E5. Read
`charge` and `inputs` after each store. For all eight fresh loads,
the first four publications had zero speed. The fifth handed the
existing wave phases to the shaft. The first five raw words, states,
sources, speed readings and normalized ratios matched S6 in every case.

At matching publication numbers, not matching times, 66 of 128 speed
words at 0186 and 36 of 128 selected fills at 10BA differed from S6.
The selected source never differed. With converter channel 1 at 24576,
the 16th speed word was 5151 at 200 N m and 4459 at 400 N m, versus
4799 for both open-loop runs. The corresponding selected words were
5997 and 5700, versus 6059 for both controls. Each condition also ran
without stops after arming, using the same total executed instruction
count. All eight final charge and input reports matched the stopped runs.

**INFERENCE.** With the [quarter-rpm interpretation](8065-charge-scale.md),
the two controller estimates are 1287.75 and 1114.75 rpm. The respective
shaft projections were about 1371.08 and 1114.70 rpm. They need not
coincide: the model returns timing edges, not a speed word. This tests a
simulated path from selected cylinder air through mechanical work and
edge timing to the controller. It does not identify the speed filter.

**UNKNOWN.** Actual crank and sync waveforms, physical pin assignments
and absolute cylinder phase. The cycle still assumes fuel, combustion
and spark conditions rather than measuring controller actuator delivery.
The synthetic spin-up is not evidence of a start or sustained operation.

## Reproducing the input conditions

**FACT (P0 to P7).** Use a fresh load for each condition. P0 and P1
have no stimulus and run for 2 million and 10 million instructions
respectively. P2 to P4 introduce two generators after 200000 instructions,
then run another 9800000. P5 to P7 repeat those three runs with HSI0 alone.
The limits here are **only** for comparison with previous emulator runs.
For the actual data flow below, stop on instructions and writes instead.

Example P3, using [eec-bench](../../emulator/bench/README.md#set_hsi_pulse)
with `--no-ledgers` and a local image without an adjacent ledger:

```jsonl
{"cmd":"load","path":"compact.bin","bank_map":[0,1,9,8],"short_bank":1,"states_per_second":9000000}
{"cmd":"run","instructions":200000}
{"cmd":"set_pip_rpm","rpm":1200,"pips_per_rev":4}
{"cmd":"set_hsi_pulse","pin":6,"high_states":787500,"low_states":112500}
{"cmd":"inputs"}
{"cmd":"run","instructions":9800000}
{"cmd":"info"}
```

| Paired run | HSI0 setting (RPM) | HSI0 half period (states) | HSI6 high / low (states) | HSI0-only control |
|---|---:|---:|---:|---|
| P2 | 240 | 281250 | 3937500 / 562500 | P5 |
| P3 | 1200 | 56250 | 787500 / 112500 | P6 |
| P4 | 3000 | 22500 | 315000 / 45000 | P7 |

P0 through P4 each reproduced the final banked PC and state count of
the corresponding reference run (00000 through 00004, observer on
[46409bf](https://github.com/matt-gribben/eec-iv/commit/46409bf1bdde8904061780a17e1556e27592a903)).
The HSI0-only controls differed in both measures from their paired runs
at all three settings. The earlier shorthand “PIP” included a second
signal. This is not evidence of identical intermediate execution or of
which physical sensor, if any, matches HSI6.

## From a changing raw word to selected charge

**FACT (F2 to F4).** Repeat the P2 to P4 stimuli, observing the first
12 passes each through 0:5040, 0:506C, 0:5071, 0:50AB and 0:50E1, then
the two-byte write to 10BA by 0:50E1. Distinguish these writes from
initialization by 8:246D and 8:21BE. Start after the store at 0:503C;
the base here is the **new** 0302, not the prior 10BA.

1. At 0:5040 sample 0302, 0304, 10B2, 10B6, 10BA, 1352 and 0756.
   The target at 0750 is twice 0304 less 10B2, limited to 0 through
   65535. Its store is at 0:5059.
2. Start at 0302 and move toward the target twice, using the same
   gain from 0756. At each step, let `d` be the absolute gap. If
   `d <= 1`, do nothing. Otherwise move by
   `max(1, floor(d * gain / 65536))` in the direction of the target.
   Compare R50 at 0:506C and 0:5071. The second result goes to 074E.
3. Compare R48 before the 0:50AB store with 0752 after it. All 36
   samples took the second result. **Static alternatives:** 0302 above
   1352 keeps 0302. Otherwise a second result below prior 10BA while
   10B2 exceeds 10B6 keeps prior 10BA. Otherwise the result is capped
   at 1352. The 36 samples do not validate these exceptions.
4. Verify the selected value before and after 0:50E1. R96 bit 7
   selects 075C (20 samples). Otherwise RAA bit 0 selects 075A
   (eight). Otherwise the stock selectors at 1:43E6 and 1:335E are
   both 01, selecting 0752 (eight). 0752 alone is not the final signal.

**FACT (Q2 to Q4).** Independent stops at 0:50B5, 0:50BB and 0:50DC
respectively, three observations each, followed by write watches on
10BA, confirmed each source. For example the first normal Q4 update
started at 3991 with target zero and gain 4541. The two steps produced
3715 and 3458; the published word was 3458. On the first alternate Q3
update 0752 was 4897 but the published word was 6059.

### Normalization is downstream

**FACT (N3 and N4).** In separate fresh P3 and P4 conditions, break at
9:B27D then 9:B287, or at 8:80D5 then 8:80DF. Compare the pre-divide
pair R42:R40 or R26:R24 with the charge read at 9:B274 or 8:80CC
respectively. Each dividend was the current 10BA times 32768. The
word at 1:2DEA was 7646. All four quotient and remainder pairs matched
unsigned integer division. The sites sampled different updates.

**Static boundary.** The result is `min(65535, floor(charge * 32768 / 7646))`.
An input of 7646 gives 32768. The first overflowing input is 15292;
the overflow branches at 9:B282 and 8:80DA substitute 65535. No live
overflow was observed in these four checks. The divisor is not a fill
sample. **UNKNOWN:** physical mass per count and the full upstream
derivation of the base, history, gains and alternate sources.

## Monitor and transmission limits

**FACT (M0).** From reset without generators, the two 0:C02B stops
had R26 offsets 0 and 2 and R46 equal to 01CD hex. These are initial
selected-point writes, not proof of later oxygen feedback. At 0:22B6
the two fuel-monitor indices were present but bit 4 of BD was clear.
The word 173E was zero at both sampled 0:2332 stops (minimum 15).
At 0:7328 the byte 045C was zero, not 3D hex. At both 0:994D stops
the directory pointer was 1:9980; the transmission path reached
8:DD2F. Reaching it does not establish a gear change or adaptation.

**FACT (G1, G3, G4).** Repeated P1, P3 and P4 with breakpoints at
0:22B9, 0:7331, 8:E130 and 9:6BF2. None stopped before the specified
endpoint. This bounds the negative result to those inputs. It does
not establish missing code, completed readiness or a vehicle fault.
