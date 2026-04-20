# Dive Computer Project — Project Instructions

> **Living document.** Update this file whenever decisions are made, approaches change, or new constraints are discovered.

---

## 1. Project Overview

A custom wearable dive computer built from scratch, targeting **technical and mixed-gas diving**. This is a solo side project driven by personal learning, engineering curiosity, and the desire to build a capable piece of dive equipment from the ground up.

The device will handle decompression tracking, gas management, and real-time dive data display in a ruggedised wrist-worn form factor.

---

## 2. Goals & Vision

### Primary Goals
- Build a fully functional wearable dive computer capable of supporting technical diving profiles
- Learn embedded Rust development through a meaningful, real-world project
- Design custom hardware (PCB) with full understanding of every component

### Capability Goals
- The ability to calculate decompression accurately on a dive
- The ability to detect and log dives for future recording
- Easily export dives to another piece of software / a phone to work with other logs

### Stretch Goals
- Extended wearable functionality
  - Activity tracking
  - GPS
  - Mobile / notification integration

### Non-Goals (for now)
- Certification or commercial sale
- Multi-user or fleet management features

### Guiding Principles
- **Safety first.** This device will be used underwater. Every decision — from algorithm choice to hardware component selection — must prioritise reliability and fail-safe behaviour over cleverness or convenience.
- **Understand before you build.** Don't copy circuits or algorithms without understanding them. Document the reasoning behind every significant decision.
- **Iterative progress.** Get something working at each stage before expanding scope. A working pressure sensor on a breadboard beats a half-finished PCB.
- **Rust idioms.** Lean into Rust's ownership model, `no_std` ecosystem, and type system to make incorrect states unrepresentable where possible.

---

## 3. Hardware

### Approach
- **Custom PCB from scratch.** No off-the-shelf dev boards in the final design. Prototyping on dev boards (e.g. RP2040, STM32 Nucleo) is acceptable for early software development.

### Key Hardware Decisions (update as confirmed)

| Component | Decision | Status | Notes |
|---|---|---|---|
| Microcontroller | ESP32-S3 | ✅ Decided | Dual application cores, native BT 5.0 + WiFi, esp-rs + embassy Rust support. See `docs/decisions/mcu-selection.md` |
| Pressure sensor | TBD | 🔲 Undecided | Needs depth accuracy to ±0.1m; consider MS5837 or similar |
| Display | TBD | 🔲 Undecided | Sunlight readability critical; consider transflective or e-ink; must be readable in low visibility |
| Battery | TBD | 🔲 Undecided | LiPo; target minimum 10hr dive + surface time |
| Gas interface | TBD | 🔲 Undecided | Consider digital compass + optional transmitter |
| Connectivity | TBD | 🔲 Undecided | BLE for log download post-dive; avoid during dive |
| Housing / seal | TBD | 🔲 Undecided | Target depth rating; O-ring vs potting decision |
| RTC | TBD | 🔲 Undecided | Required for accurate log timestamps |

### Hardware Design Standards
- All schematics and PCB layout files live in `/hardware`
- Use PCB Design Software (TBD) (open-source, version-controllable)
- Every component choice must be documented with: rationale, datasheet link, alternatives considered
- Design for hand-solderability where possible  / plug and play for prototyping (avoid ultra-fine pitch ICs without strong justification)
  - If easy manufacture can be achieved go for that for final design
- Include test points on all critical nets
- Waterproofing approach must be decided before finalising form factor

---

## 4. Software Architecture

### Language & Environment
- **Primary language:** Rust
- **Target:** Bare-metal embedded (`no_std`, no OS initially; RTOS if complexity demands it)
- **Toolchain:** `rustup` with the appropriate ARM/RISC-V target triple (e.g. `thumbv7em-none-eabihf`)

### Repository Structure (provisional)
```
/
├── firmware/          # Rust embedded firmware (no_std)
│   ├── deco/          # Decompression domain library (entities + use cases)
│   └── src/           # HAL implementations and hardware wiring (TBD)
├── sim/               # Host-side simulation / testing harness (std Rust)
├── hardware/          # Schematics and PCB files
├── docs/              # Design documents, algorithm references, decisions
└── INSTRUCTIONS.md    # This file
```

### Key Architectural Decisions
- Decompression logic must be **independently testable on the host** (i.e. compiled for `std` in a `sim/` crate) — never test deco maths only on hardware
- Sensor drivers must be written against **trait abstractions**, not concrete hardware, to enable simulation and unit testing
- Use **typestate patterns** where appropriate (e.g. dive states: `Surface`, `Descending`, `AtDepth`, `Ascending`, `Deco`) to make invalid transitions a compile error
- All timing-critical sections must be documented with worst-case execution time estimates
- **Deco calculation is pinned exclusively to Core 1.** No other tasks or ISRs may be assigned to Core 1. All other work (BT stack, display driver, sensor polling) runs on Core 0. This is a safety-relevant constraint — see `SAFETY_LOG.md` and `docs/decisions/mcu-selection.md`.

### Decompression Algorithm
> 🔲 **Decision pending.** Document chosen algorithm here once confirmed.

Candidates:
- **Bühlmann ZHL-16C** — well-understood, widely implemented, good reference material available; strong starting point
- **VPM-B** — bubble model, preferred by many technical divers; more complex to implement correctly
- **Gradient factors** — commonly applied on top of Bühlmann; Must be included regardless of base algorithm

The algorithm implementation must:
- Be validated against published test vectors or reference implementations
- Handle multiple gas mixes (O₂, He, N₂) and mid-dive gas switches
- Produce ceiling, NDL, and TTS (time to surface) values
- Be clearly separated from hardware/display code

### Gas Management
- Support for multiple gases (minimum 5 mixes for technical profiles)
- Track O₂ partial pressure (ppO₂) — hard ceiling at configurable limit (default 1.6 bar)
- CNS% and OTU tracking
- Gas switch prompts and confirmation

---

## 5. Coding Standards

### General
- All public APIs must have doc comments (`///`)
- No `unwrap()` or `expect()` in firmware code without a documented justification comment
- Prefer `#[must_use]` on results from safety-relevant functions
- All `unsafe` blocks must have a `// SAFETY:` comment explaining the invariant being upheld
- Avoid `panic!` in firmware paths — use `Result` and handle errors explicitly

### Style
- Follow standard Rust formatting: `cargo fmt` enforced
- `cargo clippy` with `deny(warnings)` in CI
- Meaningful variable names — no single-letter variables outside of short loop counters
- Units in variable names or types where ambiguity exists (e.g. `depth_m`, `pressure_mbar`, `temp_celsius`)

### Commit & Branch Conventions
- Commit messages: imperative mood, brief subject line, body for non-obvious changes
  - ✅ `Add Bühlmann ZHL-16C tissue compartment initialisation`
  - ❌ `fixed stuff`
- Feature branches for anything non-trivial; merge via PR-style review even as a solo project (gives a review checkpoint)

---

## 6. Testing Strategy

- **Deco algorithm:** Unit tested on host with known dive profiles and reference outputs
- **Sensor drivers:** Tested against mock/simulated hardware implementing the same trait
- **Integration:** Simulation harness in `sim/` replays recorded pressure/sensor data through the full firmware stack
- **Hardware-in-the-loop:** Manual testing in a pressure chamber before any wet testing
- **Wet testing:** Pool testing before open water; open water before technical depth

---

## 7. Safety Considerations

> This section is non-negotiable. A dive computer failure at depth can be fatal.

- The device must **never silently fail**. Any sensor read error must surface to the diver via a clear alarm/display state.
- Decompression obligation must be **conservative by default**. Err on the side of more deco, not less. User-adjustable conservatism (gradient factors etc.) should require deliberate configuration.
- The device must handle **power loss gracefully** — if battery dies mid-dive, the diver must not surface without deco information. Consider: non-volatile storage of deco state written at regular intervals.
- No UI feature or cosmetic improvement should be merged if it introduces risk to the deco or sensor reading loop.
- Keep a `SAFETY_LOG.md` for any decision that has a safety implication — document what was decided and why.

---

## 8. Open Decisions Log

> Track significant undecided questions here. Move to relevant sections once resolved.

| # | Question | Priority | Notes |
|---|---|---|---|
| 1 | Decompression algorithm choice | High | Bühlmann ZHL-16C recommended starting point |
| 2 | Display type | Medium | Transflective TFT vs e-ink vs OLED |
| 3 | RTOS vs bare-metal | Medium | Depends on task complexity |
| 4 | Pressure sensor model | High | Core sensor — choose early |
| 5 | Depth rating target | Medium | Affects housing design significantly |
| 6 | Wrist strap / mounting approach | Low | Ergonomics and comfort |
| 7 | Dive log storage medium | Medium | SPI flash? SD card? |

---

## 9. Reference Material

> Add links and notes as you collect them.

- [ ] Bühlmann, A.A. — *Decompression–Decompression Sickness* (source text)
- [ ] Erik Baker gradient factor papers
- [ ] `subsurface` open-source dive computer software (reference implementation)
- [ ] MS5837 pressure sensor datasheet
- [ ] Embassy-rs — async embedded Rust framework (evaluate for this project)
- [ ] `defmt` — efficient logging for embedded Rust

---

*Last updated: 2026-04-19 | Status: Early planning*
