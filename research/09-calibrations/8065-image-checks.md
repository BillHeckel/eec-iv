# 8065 image checks: compact and full exports

These observations identify individual exports, not interchangeable ledgers. Addresses
and register contents are hexadecimal. The calibration column is the emulator's
`identity.calibration`, not a file hash. No image or trace is needed to run the
[layout tests](../../emulator/tests/eec_dis_layout.rs).

## Reset observations

**FACT.** Independent loads using the session at `b9ca1f83` with no ledgers, no
plant and no edits. Each run stopped at the first matching word write to the
timing pointer. A breakpoint **at** the writer is too early to read the result.

| Run | Image | KiB | Calibration | Selector | Writer | Register after write |
|---|---|---:|---|---|---|---|
| R1 | CRAJ0 AOL3 | 256 | 7755a0f9c36527cb | 1:2714 = 04 | 8:243B | CE = 95EA |
| R2 | BWAK3N2 stock | 216 | 0233d5ba1598f3d4 | 1:2524 = 06 | 8:23C7 | 82 = B1B8 |
| R3 | BWAK3N2 race B | 216 | 207fb3a2817a9c93 | 1:2524 = 06 | 8:23C7 | 82 = B1B8 |
| R4 | BWAK3N2 race run | 216 | 2ad0327c8caad412 | 1:2524 = 06 | 8:23C7 | 82 = B1B8 |
| R5 | BWAK3N2 full export | 256 | f10b0aaf5a223e50 | 1:2524 = 06 | 8:23C7 | 82 = B1B8 |
| R6 | ODAL1FA | 216 | 968d52029ac206e0 | 1:25AA = 08 | 8:23DE | CC = AAFC |

**FACT.** R2 through R5 share a reset fingerprint, but the code walk gives
`v4-97cd14d271992419` for R2 and `v4-54fc0fdc6a90ce38` for R3 through R5.
At 1:3E06 the R5 byte differs from all three compact exports. Treat R5 as its
own calibration, not as padding around R2, R3 or R4. The walk alone does not
establish which differences are executable code.

**FACT.** At pointer offset +06 the word is 3800 in R1, 0010 in R2 through
R5 and 4800 in R6. **UNKNOWN:** the BWAK timer conversion cannot be obtained
by applying the [AOL3 Q16 interpretation](CRAJ0/technical-notes.md#timer-scale-and-scheduling)
at that offset. Confirm the consumers first. A session's `states_per_second`
describes the host model, not the physical module's oscillator.

## Repetition

Run `eec-bench --no-ledgers` on an unmodified local copy without a neighbouring
ledger. For R2, R3, R4 and R6 the compact slots are 0, 1 (48 KiB), 9, 8.
For R1 and R5 omit both layout fields and verify detection of 0, 1, 8, 9.
Check the calibration identity before proceeding. Example for R2:

```jsonl
{"cmd":"load","path":"compact.bin","bank_map":[0,1,9,8],"short_bank":1}
{"cmd":"inspect","addr":"1:0x2524"}
{"cmd":"watch","addr":"0x82","len":2,"on":"write","condition":"R82==0xB1B8"}
{"cmd":"run","instructions":100000}
{"cmd":"eval","expr":"R82"}
```

Require a watchpoint stop and verify its writer as well as the evaluated
word. The instruction limit is a safety bound, not the observation point.
Use the selector, register and value in the corresponding row for the other
loads. These are reset observations only, not validation of engine operation.
