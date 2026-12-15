## Why Meredian?

The name is a mash-up of **meridian** — the sun's high point that the schedule
follows — and **red**, the warm end of the spectrum the tint moves toward. It's
the red line in the logo, and the solar line the daemon computes from.

The popular alternatives are `hyprsunset` on Hyprland, `wlsunset` and
`gammastep` (plus the older `redshift`) elsewhere, and the built-in GNOME and
Plasma night-light features. Meredian is built around a different control
surface and a different standard of honesty about what it can actually do.

✓ yes · ≈ partial/workaround · ✗ no documented support

| Feature | Meredian | hyprsunset | wlsunset | gammastep / redshift | GNOME / Plasma built-in |
|---|---|---|---|---|---|
| **3×3 CTM + configurable tint spec** | ✓ | ✓¹ | ✗ gamma tables | ✗ gamma ramps | ✗ built-in switch |
| **Solar schedule with manual fallback** | ✓ | ✗ wall-clock profiles | ≈ manual coordinates only | ✓ | ✓ |
| **Advisory failures + honest status** | ✓ | ✗ | ✗ | ✗ | ✗ |
| **Elevation overrides** | ✓ | ✗ | ✗ | ✗ | ✗ |
| **Polar-day policy** | ✓ | ✗ | ✗ | ✗ | ✗ |
| **Separate warm/cool fades** | ✓ | ✗ | ≈ one duration, manual times only | ≈ one interval | ≈ Plasma custom times only |
| **Per-output control** | ✓ | ✗ | ≈ select outputs, settings shared | ≈ X11 `crtc=` only | ✗ all outputs |
| **On/off, D-Bus + reset on stop** | ✓ | ≈ `hyprctl`, no D-Bus | ≈ SIGUSR1 | ✗ | ≈ GSettings/tray |
| **Backend/refusal reporting** | ✓ `status`, `probe`, JSON | ✗ | ✗ | ✗ | ✗ |
| **Cross-compositor adapter layer** | ✓ | ✗ Hyprland only | ✗ wlroots gamma only | ≈ X11 + wlroots, gamma only | ✗ one desktop only |

¹ hyprsunset does write a CTM on Hyprland, but only a diagonal matrix derived
from Kelvin + gamma. Redshift is unmaintained; gammastep is its maintained fork.
See the [Hyprland wiki](https://wiki.hypr.land/hypr-ecosystem/user/hyprsunset/),
[wlsunset](https://sr.ht/~kennylevinsen/wlsunset/) and
[gammastep](https://man.archlinux.org/man/extra/gammastep/gammastep.1.en) docs.

Meredian is not a drop-in replacement for every night-light tool yet:
GNOME/Mutter, KWin and X11 are **probe-only** today, and upstream niri does not
expose the action Meredian needs. As of 2026-12-08 upstream niri
(`niri-wm/niri`, `main`) has not added a per-output `ColorMatrix` action or a
client-settable 3×3 matrix API; its only CTM work is a narrow internal gamma
fallback. The niri fork remains required. See the
[known limitations](Known-Limitations.md) before you decide. If your compositor has
a real 3×3 CTM surface, Meredian's
combination of solar scheduling, elevation overrides, polar handling, fades,
per-output control and D-Bus control is the thing no other daemon bundles into
one service.
