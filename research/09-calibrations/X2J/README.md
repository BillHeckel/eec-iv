# 1993 Ford Taurus SHO | X2J

The owner identified a **1993 Ford Taurus SHO** as the source of the supplied
`SHO-X2J.bin` on 2026-12-31. This is an EEC-IV 8061 application. The 56 KiB
image maps to a single ROM window at `2000–FFFF`, not an 8065 bank layout.

## Donor image and stock reference

| Image | Role | Self-test word sum |
|---|---|---|
| `SHO-X2J.bin` | Original 1993 donor image | `FFD8` |
| `X2J_Josh.bin` | Separate [SHO NUT stock reference](http://www.shonutperformance.com/TwEECer.htm) used for disassembly | `0000` |

The [five-byte comparison](../worked-bin-validation.md#eec-iv-sho-x2j-static-comparison)
accounts for the checksum difference. It does not show how the differences
arose. Use the matching image and directives together; do not transfer the
original image's checksum result to the reference.

## Wiring comparison

The [1994 3.0 L MTX C191 chart](https://www.supermotors.net/getfile/604755/original/pcm-connector-191-94-mtx-sho.gif)
and [1994 engine-control diagrams](https://charm.li/Ford/1994/Taurus%20V6-182%203.0L%20DOHC%20SHO/Repair%20and%20Diagnosis/Powertrain%20Management/Diagrams/Electrical%20Diagrams/Engine%20Controls/)
are comparison sources. Their model year is not the BIN's donor year.
Confirm any pin assignment against the 1993 harness before relying on it.
Neither X2J image was part of the three EEC-V engine-plant runs.

[Calibration index](../README.md#bin-donor-vehicles)
