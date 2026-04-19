# MCU selection: ESP32-S3

**Date:** 2026-04-19
**Status:** Decided
**Deciders:** Solo project

## Decision
ESP32-S3 (Espressif, dual Xtensa LX7 @ 240 MHz, native BT 5.0 + WiFi 802.11 b/g/n)

## Context
A wearable dive computer targeting technical diving requires:
- Real-time decompression calculation on a guaranteed schedule (cannot be delayed by other system activity)
- BLE for post-dive log download
- A display interface faster than plain SPI
- Embedded Rust support
- A reasonably small PCB footprint with minimal external component count

## Scheduling requirement — the core constraint

A reference implementation of the Bühlmann ZHL-16C ascent calculation on the original ESP32 (LX6 @ 240 MHz) takes approximately 44ms for a 65m, 30-minute dive profile. This calculation must start on a fixed schedule (every 1–2 seconds) and cannot be delayed.

On a single-core chip, even at maximum task priority, an ISR that is already in flight when the timer fires will delay the calculation start. This jitter is bounded by worst-case ISR duration but is difficult to prove formally and varies with display framerate, sensor poll rate, and BT activity.

**The chosen solution:** pin the deco calculation exclusively to Core 1. No other tasks, no other ISRs are assigned to Core 1. Core 1 sits idle until the hardware timer fires, then runs the calculation immediately. Jitter is reduced to the timer ISR latency (~microseconds). Core 0 handles all other tasks (BT stack, display, sensor reads) without interference.

```
Core 0: [BT task] [SPI ISR] [display task] [BT ISR] [sensor task] ...
Core 1: [idle ........] -> timer fires -> [deco calc ~35ms] -> [idle ........]
```

> **Note:** BT is disabled during the dive phase per project spec. The scheduling guarantee matters most at the surface when BT may be active simultaneously with a live deco obligation.

## Alternatives considered

| Chip | Reason not chosen |
|---|---|
| nRF5340 | Second core is the network core, locked to Nordic radio firmware — not a free application core. Effectively single application core. |
| RP2350 | Two free application cores, excellent Rust support, but no native BT. External BT module required, adding a second antenna keepout zone, extra BOM components, and separate radio firmware to manage. |
| ESP32-H4 | Correct architecture (dual application cores + native BT 5.4) but still in sampling as of April 2026. No certified modules, no published full power datasheet, embryonic Rust support. |
| STM32H7B3 | Single Cortex-M7 core, no native radio, TFBGA-225 package requires professional SMT assembly. Poor fit for a standalone wearable. |

## Key properties of the chosen chip

- **Cores:** 2× Xtensa LX7 @ 240 MHz (both fully general-purpose application cores)
- **BT:** 5.0 BLE + Classic (native, single antenna keepout zone)
- **WiFi:** 802.11 b/g/n (native — useful for OTA firmware updates at surface)
- **Display:** 8-bit parallel LCD interface beyond plain SPI
- **Deep sleep:** ~8 µA (RTC timer wakeup; ULP RISC-V coprocessor can poll pressure sensor without waking main cores)
- **Rust:** esp-rs + embassy, mature and actively maintained
- **Package:** QFN-56 7×7 mm (hand-solderable for prototyping)
- **Module option:** ESP32-S3-MINI-1 (15.4×13.2 mm) consolidates chip, flash, crystal, and antenna into a pre-certified part — recommended for first hardware revision to avoid RF bring-up

## Consequences and open questions

- The BT stack is BT 5.0, not BT 5.4. No LE Audio. Acceptable for post-dive log download use case.
- External QSPI flash required (no on-chip application flash). Plan for 4–8 MB.
- An external RTC module may be worth adding for accurate timekeeping independent of the main oscillator — decision pending.
- The esp-rs Rust toolchain targets xtensa, requiring the Espressif fork of LLVM. This is well-maintained but is a different toolchain from the standard ARM/RISC-V embedded Rust setup used by RP2350 and nRF5340. Document toolchain setup carefully.
- Deep sleep current (~8 µA) is not as low as nRF5340 system-ON sleep (~1.4 µA). This should be evaluated against the battery budget once display and sensor power draws are known.

## Safety note

> **Safety-relevant:** The core-pinning architecture is the mechanism by which the decompression calculation is guaranteed to start on schedule. Any future task added to Core 1 must be reviewed for its impact on deco scheduling. This must be enforced in code review and is logged in `SAFETY_LOG.md`.
