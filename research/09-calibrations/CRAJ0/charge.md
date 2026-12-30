# AOL3: foreground charge and the background copy

**Use the input at the consumer, not whichever charge word is convenient to
log.** On AOL3 the calculation at 0:7B4E uses a snapshot at 019E. The
calculations at 8:5812 and 9:B633 use 01A0 directly. All three divide by
the same calibration word at 1:2756. It is a reference, not a live charge.

These are [AOL3](sources.md#pinned-sources) results only. The tests used
the [R1 load](../8065-image-checks.md#checking-a-per-load-clock) with
7,000,000 states/s, no ledger, no plant and no edits. Addresses are hex;
arithmetic and sample counts are decimal. Do not apply these addresses to
LAQ2 or substitute another strategy's clock or divisor.

## How to reproduce the checks

- **A0, reset only.** Set a two-byte read watch on 1:2756. The first 14
  stops included 0:7834, 0:789F, 0:7B4E, 0:7C35 and 0:7D75. They are not
  all divisions. The [stock regression](../../../emulator/tests/program_aol3.rs)
  isolates the 0:7B4E read using the PC **after** the access.
- **F, B and S, input experiments.** Each run starts afresh. After 200000
  instructions, set HSI0 using `set_pip_rpm` with four pulses per revolution
  and the indicated rpm setting. Set HSI6 using `set_hsi_pulse` with seven
  HSI0 periods high and one low. In F1/B1/S1, F2/B2/S2 and F3/B3/S3 the
  periods are 437500, 87500 and 35000 states respectively. No airflow
  override. These are diagnostic waveforms, not measured phasing, polarity
  or actual engine speed.
- **D2 and X2.** Repeat the middle stimulus from reset. For D2 watch the
  second load writer. For X2 run 2600000 instructions after starting the
  inputs, then query [operands](../../../emulator/bench/README.md#operands)
  at each site. In all series confirm the actual PC or writer before using a
  value. An instruction budget is not a breakpoint hit.

## Foreground selection

**FACT (F1 to F3).** The stores at 0:3EB9, 0:3F9E and 0:4031 write
0194, 0192 and 01A0 respectively. These are word-direct R95, R93 and RA1
with the default A0 rule. Their low-byte register numbers are not the
physical word addresses. The current input at 0194 and the intermediate
at 0192 need not equal the selected charge at 01A0.

The target at 029C is twice 0194 minus the previous word at 0198, limited
to the unsigned word range. Starting with 0192, the helper at 0:4035 takes
two steps toward the target using gain 02A2. A gap of zero or one is left
alone; otherwise the step magnitude is
`max(1, floor(abs(gap) × gain / 65536))`. The second result goes to 029A.
The subsequent limit and hold logic produced that same value at 029E in
all 48 samples. This does not test an active limit.

**FACT (F1 to F3).** Check 0:3F9E, 0:3FC6, 0:3FC8, 0:3FCD, 0:4001 and
0:4031, and watch 01A0 for the completed store. The first 16 publications
per run matched these selections in priority order. The switch bytes at
1:4370 and 1:339E both read 01 on AOL3.

| Run | Input setting | 9A bit 7: 02AA | Else AB bit 0: 02A8 | Else stock path: 029E |
|---|---:|---:|---:|---:|
| F1 | 240 | 16 | 0 | 0 |
| F2 | 1200 | 8 | 6 | 2 |
| F3 | 3000 | 8 | 0 | 8 |

For example, F2 update 9 went from 1890 through 1813 to 1739 and published
1739. Update 11 produced a candidate of 2105 but published 4612 from 02A8.
The alternate path, not a filter error, explains the difference.

## Three consumers, two times of sampling

**FACT (B1 to B3).** The read at 0:79B3 and write at 0:79B6 copy 01A0 to
019E. The read at 0:7B2C takes that snapshot. At 0:7B4E the dividend is
the snapshot times 32768 and the divisor is 6514 (RF4 = 2712, offset 44).
All 30 quotients and remainders matched unsigned division. The store at
0:7B57 writes the quotient to 012E. Neither overflow nor a change of the
snapshot between the copy and the divide occurred in those checks.

**FACT (S2 and S3).** At 9:B62B the direct read of 01A0 was newer than the
background snapshot. Check the dividend before 9:B633 and quotient and
remainder at 9:B63C. S1 did not reach the first site within 1400000
instructions after stimulus. No S1 arithmetic is inferred.

| Run | 0192 intermediate | 019E snapshot | 012E prior load | 01A0 direct | Direct quotient | Remainder |
|---|---:|---:|---:|---:|---:|---:|
| S2 | 2016 | 1649 | 8295 | 4612 | 23200 | 1216 |
| S3 | 1530 | 1100 | 5533 | 4916 | 24729 | 2782 |

**FACT (D2).** A second writer of 012E at 8:581B follows the direct
read of 01A0 at 8:580A and the divide at 8:5812. Six consecutive results
matched the direct word. On the second, 01A0 had fallen to 4475 while
019E was still 4476. The new result was 22511 rather than 22516.

**FACT (X2).** The static walk listed no references to 1:2756, but execution
counts at 0:7B4E, 8:5812 and 9:B633 were 77, 29 and 1 respectively. An
explicit decode at 9:5A18 also names this divisor, but its count was zero.
Do not promote a decoded candidate to an observed path.

**INFERENCE and limits.** The word relationships are consistent with
cylinder charge and a normalized load ratio. That interpretation is based
on the foreground filter, selection, background copy and independent
divides. They establish the ratio in units of 1/32768, not grams per raw
count. Independent mass scaling and validation under measured operating
conditions remain open.
