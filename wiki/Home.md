# Meredian Wiki

Detailed technical reference for [Meredian](../README.md). Start with the
[README](../README.md) for installation, quick start, configuration basics and troubleshooting.

## Technical reference

- [How It Works](How-It-Works.md) — the 3×3 color transformation matrix, backend contract and throttle policy
- [Tint Specification](Tint.md) — temperature, intensity, luminance compensation and custom matrices
- [Fade Specification](Fade.md) — fade durations, directional warm/cool fades and curves
- [Wake Specification](Wake.md) — reset behaviour after sleep, hibernation and session lock
- [Output Selection](Output-Selection.md) — selector resolution, per-output control, mirrors and `meredian outputs`
- [Known limitations](Known-Limitations.md) — what a color matrix and the compositor surfaces cannot do

## Comparison

- [Why Meredian?](Comparison.md) — how Meredian compares with other night-light tools

## Further documentation

- [docs/color-science.md](../docs/color-science.md) — why the temperature setting works the way it does
- [docs/geoclue-authorization.md](../docs/geoclue-authorization.md) — authorising automatic location
- [docs/niri-backend.md](../docs/niri-backend.md) — the niri fork and its limits
- [docs/outputs-report.md](../docs/outputs-report.md) — reading `meredian outputs`
- [docs/polar-policy.md](../docs/polar-policy.md) — what happens above the polar circles
