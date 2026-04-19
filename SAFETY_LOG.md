# Safety Log

> Record every decision with a safety implication here. Include what was decided, why, and any constraints that must be maintained going forward.

---

## [2026-04-19] Deco calculation pinned to Core 1

**Decision:** The Bühlmann ZHL-16C decompression calculation runs exclusively on Core 1 of the ESP32-S3. Core 1 is reserved for this task only — no other tasks, interrupts, or ISRs may be assigned to it.

**Why:** The deco calculation must start on a fixed schedule (every 1–2 seconds) without jitter introduced by other system activity. On a single core, ISRs already in flight (display, BT, sensors) can delay a high-priority timer callback by their worst-case execution time. Pinning deco to a dedicated core reduces scheduling jitter to timer ISR latency (~microseconds). See `docs/decisions/mcu-selection.md` for full rationale.

**Constraint:** Any future change that assigns a task or ISR to Core 1 is a safety-relevant decision and requires explicit review before merging.
