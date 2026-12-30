# parts

A catalog of real-world parts and materials for the [robots engine](https://github.com/timroboticus/engine),
as data. Each part is one RON file transcribed from its datasheet; the engine supplies the
behaviour (`Model`) and checks how parts are wired.

## Contents

| Part | Model | Notes |
| --- | --- | --- |
| `samsung-25r-2s1p-pack` | Battery | 2× INR18650-25R, 7.2 V nominal, 8.4 V full |
| `lm2596-buck-5v` | Passive (regulator) | 4.5–40 V → 5 V, 2 A, ~80% efficient |
| `pololu-d24v50f5` | Passive (regulator) | 6–38 V → 5 V, 5 A, ~90% efficient |
| `pololu-d42v110f12` | Passive (regulator) | up to 60 V → 12 V, 9 A, **efficiency and dropout estimated** |
| `raspberry-pi-5` | Computer | With Active Cooler; 2.8 W idle, 9.7 W busy, throttles from 80 °C, one camera port, 4 USB ports |
| `raspberry-pi-zero-2-w` | Computer | 65 x 30 mm, 0.5 W idle, 2.5 W busy, one USB port, I2C and two GPIO pins listed |
| `arducam-b0454-wide-usb` | Camera | 95° × 76°, USB, **colour calibration and mass estimated** |
| `camera-module-3-wide` | Camera | 102° wide, IMX708, calibrated from libcamera's tuning file |
| `realsense-d435i` | Camera | depth 87° × 58°, 0.3 to 3 m, and colour, USB; **colour calibration estimated** |
| `xpg2-headlight-rcd24` | Lamp | 152 lm white LED with driver, lit while its input is **low** |
| `esp32-devkitc` | Microcontroller | 5 V in, 3.3 V logic, onboard LDO, 16 PWM, I2C |
| `tb6612fng-carrier` | MotorDriver | 2 channels, VM ≤ 13.5 V, 1.2 A (3.2 A peak) |
| `pololu-mmg-100-hp-6v` | DcMotor | 310 rpm, 0.167 N·m stall at 6 V, 100.37:1 |
| `pololu-magnetic-encoder-12cpr` | Encoder | 12 counts per motor revolution |
| `vl53l0x-breakout` | RangeSensor | ToF, 2 m, 25°, I2C 0x29 at VIN level; reaches less far in dust |
| `hc-sr04` | RangeSensor | Ultrasonic, 4 m, 15°, **5 V ECHO** |
| `bss138-level-shifter-4ch` | LevelShifter | LV ↔ HV, 4 channels |
| `gy-521-mpu6050` | Imu | ±2 g / ±250 dps, I2C 0x68 |
| `hiwonder-im10a` | Imu | ±16 g / ±2000 dps, works out its tilt, USB |
| `mad-m6c12-150kv` | BrushlessMotor | 72 mm outrunner, 257 g |
| `mad-5010-110kv` | BrushlessMotor | 56 mm outrunner, 162 g, **winding values estimated** |
| `b-g431b-esc1` | JointDrive | 3S–6S, 40 A peak, CAN; needs open-source firmware for holding angles |
| `as5600-breakout` | Encoder | 4096 counts per turn, I2C 0x36 |
| `dynamixel-xm430-w350-t` | Servo | 4.1 N·m stall at 12 V, 353.5:1 metal gears, 82 g; its shaft takes 40 N sideways |
| `robotis-u2d2` | ServoAdapter | USB to servo bus, no power |
| `feetech-sts3215-12v` | Servo | 2.94 N·m stall at 12 V, 45 rpm, 1:345, 55 g, for the SO-101 arm, and in its wheel mode for LeKiwi's wheels |
| `feetech-sts3215-7v4` | Servo | 1.91 N·m stall at 7.4 V, 52 rpm, 1:345, 55 g, for the Open Duck Mini |
| `feetech-sts3250` | Servo | 4.9 N·m stall at 12 V, 1.57 N·m rated, 75 rpm, 1:345, 74.5 g, aluminium, the frame of the STS3215, for the humanoid's grippers |
| `robstride-05` | Servo | 5.5 N·m at 48 V, 1.6 N·m rated, 480 rpm, 15 to 60 V, over CAN, 191 g; **weaker below 48 V than the real one** |
| `robstride-06` | Servo | 36 N·m at 48 V, 11 N·m rated, 480 rpm, 15 to 60 V, over CAN, 621 g; **weaker below 48 V than the real one** |
| `waveshare-bus-servo-adapter-a` | ServoAdapter | USB-C to servo bus, for 9 to 12.6 V, **height estimated** |
| `nsk-6806zz` | Passive (bearing) | 30 x 42 x 7 mm, 3650 N at rest |
| `skf-623-2z` | Passive (bearing) | 3 x 10 x 4 mm, 180 N at rest, **mass estimated** |
| `skf-626-2z` | Passive (bearing) | 6 x 19 x 6 mm, 950 N at rest, 8.8 g |
| `dynatect-efs16` | Passive (slip clutch) | Up to 1.8 N·m, set by the factory, 25.4 x 30 mm, 8 mm bore, **mass estimated** |
| `robotis-fr12-h101` | Passive (frame) | Holds an X430 servo on both sides, **mass estimated** |
| `waveshare-usb-can-a` | CanAdapter | One bus, up to 1 Mbps |
| `anker-a7516-usb-hub` | UsbHub | 4 ports |
| `beelink-mini-s12-n95` | Computer | 12 V mini PC; 8 W idle, 18 W busy, 4 USB ports |
| `spektrum-6s-4000mah-30c` | Battery | 22.2 V nominal, 25.2 V full, 120 A |
| `meanwell-gst60a12-p1j` | Passive (wall adapter) | Mains → 12 V, 5 A, 5.5 x 2.1 mm plug |
| `keeppower-3s2p-5200mah` | Battery | 11.1 V nominal, 12.6 V full, **5 A and resistance estimated** |
| `dfrobot-fit0170-12v` | Passive (regulator) | 15–40 V → 12 V, 10 A, 90% efficient |
| `vex-omni-wheel-4in` | OmniWheel | 101.6 mm, 2 × 6 rollers, **mass estimated** |
| `pololu-ball-caster-3-4in-metal` | BallCaster | 3/4" steel ball, 20.8 mm tall (+4.8 mm spacers) |

Every material has `heat` and `strength`, and parts have `limits` where their maker publishes them. Where a file says nothing,
the engine's estimates for that kind of part count (see "Heat and damage" in its README). `source` and `notes` say which numbers are
estimates.

Materials (`catalog/materials.ron`): rubber, rubber for finger pads (friction 0.5 against household things), ABS, PLA, TPU, aluminium 6061 and 7075, steel, plywood, concrete, FR-4, nylon 66 (cable ties), PVC (the
insulation of cables), satin vinyl flooring (with reflections, for cameras).

## Public API

- `parts::catalog() -> PartCatalog`: everything above.
- `PART_FILES`, `MATERIALS`: the raw RON text.

```toml
[dependencies]
parts = { git = "https://github.com/timroboticus/parts", tag = "v0.21.0" }
```

## Adding a part (here or in your own catalog)

1. Find the datasheet. Copy `catalog/parts/<similar part>.ron` to `<id>.ron`; the id must match
   the file name.
2. Fill in every value from the datasheet, with the URL in `datasheet`. Put anything estimated or
   uncertain in `notes`, saying so.
3. Pins: power inputs, power outputs (onboard regulators are `PowerOut(Regulated(..))`), signals
   with their logic level (`Fixed` volts or `Rail("VCC")` when they follow a supply pin), I2C with
   its address, CAN, servo bus, USB, motor terminals.
4. `power`: each supply pin's allowed range and typical current.
5. `model`: one of the engine's models. If no model fits, the engine needs a new one first.
6. Add the file to the `files!` list in `src/lib.rs`; `task check` verifies it.

Your own catalog works the same way: `PartCatalog::load_dir("my-catalog")` and `merge` it with
`parts::catalog()`.

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
