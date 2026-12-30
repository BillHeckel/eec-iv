# BWAK3N2 charge selection and publication

The word to sample at the foreground divide is **0156**, not the divisor at
1:32D0. Two writers can change it. The downstream result at 1288 and the
copies at 012A and 012C are not necessarily current at the same instant.

Run suffixes refer to the [individual image checks](8065-image-checks.md#reset-observations):
2 stock, 3 race B, 4 race run and 5 the separate full export. Each series
starts with an independent reset per image, no ledgers, no plant, no edits
and 8,000,000 states/s (a [model estimate](8065-image-checks.md#bwak-elapsed-time-conversion)).
Addresses and flag bytes are hexadecimal. Calculations and samples are decimal.
The results describe the emulator, not a vehicle measurement.

## Where the raw word comes from

**FACT (C2 to C5, no input stimulus).** Watch byte 084E and byte 97 for changes
through the first stop at 8:6784. The write at 1:BC9D leaves 084E at 226.
The write at 9:B264 leaves 97 at 44. The lookup using 1:331A at 8:6781
returns 35138 in R3C. In each export the word at 1:32D0 is 5625.

| Check | Observed in each image |
|---|---:|
| Dividend before 8:679C: floor(35138 × 5625 × 226 / 256) | 174488994 |
| Quotient on division by 30592 | 5703 |
| Remainder | 22818 |
| 1214 after 8:67A5, then 0156 after 8:67A9 | 5703 |

**FACT (X2 to X5).** With the default 8065 word-direct rule and register
bank 0, word R57 refers to 0156. Byte R57 refers to 0057. The foreground
store at 0:4FE7 and read at 0:50EC use the word. Check both with
[`xrefs`](../../emulator/bench/README.md#program-functions-function-xrefs-ram_vars-cal_reads-coverage)
and a physical word watch. The static walk did not reach 8:67A9 or 8:6A74
in these images. A missing static reference does not exclude a writer.

## Selector and filter

**FACT (F2 to F5).** At the first 8:6A74, start a diagnostic input experiment:
request 1600 rpm with three pulses per revolution on HSI0 and a repeating
HSI6 pulse high for 500000 states, low for 100000. These are stimulus
settings, not identification of a sensor, wiring or engine speed. Check
six successive foreground updates per image. Break at 0:4F56, 0:4F7F,
0:4F84, 0:4FB5 and 0:4FE7. Inspect the stores **after** execution.

- Start at the word in 02EC. The target at 120A is twice the word in 025A
  minus the word in 014E, limited to 0 through 65535.
- The helper at 0:516E runs twice. For a gap of at most one count it leaves
  the value alone. Otherwise each step moves toward the target by
  `max(1, floor(abs(gap) × word[121A] / 65536))`. Recompute the gap
  after the first step. The second result is in 1208.
- In all 24 samples 02EC exceeded 0126. The store at 0:4FB5 retained 02EC
  in 1210 rather than publishing the second step. The first stock sample
  started at 1685 with target 5703 and gain 4912. The steps gave 1986 and
  2264, but 1210 held 1685.
- CA bit 7 selected 1214 on every sampled pass. With it clear, the decoded
  path tests 58 bit 1 for 1212, then two calibration switches before the
  path to 1210. The latter paths were not exercised. Do not use the
  unselected candidate as delivered charge.

**INFERENCE.** The selected path is consistent with a crank override:
the background calculation writes both 1214 and 0156, then the foreground
chooses 1214 despite a different normal candidate. A transition with CA bit
7 clear and a subsequent store from the normal path would test that reading.

## Normalization and copies

**FACT (E2 to E5).** Start the same diagnostic inputs earlier, after 200000
instructions from reset. Watch 0156 and 1288 for word writes by the sites
below. A change-only watch would miss the first repeated foreground value.

| Event | Raw 0156 | Normalized 1288 |
|---|---:|---:|
| First observed 0:4FE7 store | 2097 | 0 |
| Following 0:5101 store | 2097 | 12215 |
| After 8:67A9 changes 0156 and 0:5101 updates 1288 | 5703 | 33222 |

**FACT (F2 to F5).** At 0:50EC the selected word feeds a double-word shift.
Before 0:50F7 the dividend is raw × 32768. Division by the word at 1:32D0
gives the integer quotient and remainder. At raw 5703 these are 33222 and
2154. The store at 0:5101 publishes the quotient at 1288. The overflow
path substitutes 65535; for this divisor the first overflowing raw value is
11250. This limit follows from the code, not an observed overflow.

**FACT (L2 to L5, same stimulus start as F).** Watch the first two groups
of writes at 8:6A74, 8:6A89 and 8:6C08. The first copies 1288 to 012A,
the second computes a different normalization from 0150 into 1286 and the
third copies 012A to 012C. The first group gave 0, 12215, 0; the second
gave 33222 at all three sites. The agreement on the second group alone
would obscure the distinct input and timing of 1286.

**UNKNOWN (G2 to G5).** In the 4800000 instructions after the F stimulus
start, neither 0:4FC0 nor 0:FA75 was hit and 0156 did not change. CA ended
at D4 on the three compact images and C4 on the full one. These runs do
not validate a running engine, a mass unit for one raw count, or the
physical geometry. The divide establishes a dimensionless ratio. Neither
the divisor nor an engine displacement can stand in for the live numerator.
