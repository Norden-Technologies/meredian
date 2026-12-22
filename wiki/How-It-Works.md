## How It Works

Meredian targets the display **color transformation matrix (CTM)**: a 3x3 matrix
applied to linear RGB (`R' = M * [R, G, B]`), exposed by compositors that support
the feature. Warm tints scale down the blue/green channels relative to red.
Compositor-specific backends (e.g. IPC, protocol extensions, or DRM properties)
plug into a shared core, so any WM/DE with a color-matrix control surface can be
supported.

> Note: a linear 3x3 matrix can tint/scale channels but cannot bend the gamma
> curve like a real temperature ramp. Curve-based tools target gamma LUT
> interfaces instead; Meredian focuses on the color-matrix surface.

**Throttle discipline for future backends.** A future D-Bus-backed tint surface
writes one property per output per update, so it throttles to at most 10 Hz when
two or more outputs are active: six outputs at the fade rate of 20 Hz would be 120
D-Bus calls per second. No D-Bus backend ships in v0.1 — the policy is stated here
and on the backend contract (`CtmBackend` in `src/backend.rs`) so the next adapter
inherits it.

### The niri backend

Meredian speaks niri's own IPC over `$NIRI_SOCKET`, and **it requires the
Meredian niri fork that carries the `ColorMatrix` output action**. Upstream niri
has no per-output 3x3 matrix action at all, so on upstream niri the request is
refused and `meredian probe` says so rather than failing opaquely. On the fork,
`meredian run` drives the fade schedule on every live output through the same
`CtmBackend` seam as any other backend.

Checked against upstream `main` on 2026-12-08: no per-output `ColorMatrix`
action or client-settable matrix API has landed there. Upstream's only CTM work
is a diagonal internal gamma fallback, and its colour-matrix PR was closed
unmerged. See [upstream status](../docs/niri-backend.md#upstream-status-checked-2026-12-08).

- **There is no CTM read-back on niri.** The protocol has no matrix query, so
  a write's success is the compositor's `Applied` reply and nothing more.
  `meredian probe` therefore reports the literal
  `applied, not verifiable (niri reports no CTM read-back)` — never a bare success —
  and `meredian status`'s `verified` value is that same sentence, never a
  boolean `true`.
- **The 100 ms read deadline is Meredian's application budget, not a niri guarantee.**
  niri's IPC contract documents framing and ordering, not a maximum response
  time. A timeout is an outcome-unknown: the connection is dropped and
  re-dialled on the next tick, and the write is never reported as applied.
- **The full contract** — the exact wire shapes, the invariants, the exit codes
  and the standardization answer — is
  [docs/niri-backend.md](../docs/niri-backend.md).
