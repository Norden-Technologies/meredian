<p align="center">
  <img src="logo.png" alt="Meredian — a red-to-orange circle beside the word Meredian" width="600">
</p>

# Meredian

A night-light daemon for Linux desktops. Meredian applies a warm tint to your
displays by driving the compositor's **color matrix** (CTM) control surface —
on a schedule, with smooth fades — on any window manager or desktop
environment that supports the feature.

[![CI](https://github.com/nsrkn2n/meredian/actions/workflows/ci.yml/badge.svg)](https://github.com/nsrkn2n/meredian/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/nsrkn2n/meredian)](https://github.com/nsrkn2n/meredian/releases)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)
[![Rust 1.88+](https://img.shields.io/badge/rust-1.88%2B-orange.svg)](rust-toolchain.toml)

> **New here?** Start with [Get started](#get-started), [Configuration basics](#configuration-basics) and
> [Troubleshooting](#troubleshooting). The detailed technical reference lives in the
> [wiki](wiki/Home.md) — it describes features Meredian actually ships.

- [Requirements](#requirements) · [Install](#install) · [Quick start](#quick-start) · [Configuration basics](#configuration-basics)
- [Everyday commands](#everyday-commands) · [Troubleshooting](#troubleshooting) · [Wiki](#wiki) · [Status](#status)

## Features

- **Automatic sunrise/sunset scheduling** — `mode = "auto"` resolves a location through a
  four-tier chain (`[location] lat`/`lon`, manual `[schedule]`, GeoClue2, then the cached last
  fix) and computes transitions from real solar times. Errors at every tier are **advisory,
  never fatal**; `meredian status` names the reason and retry count. Authorisation needs the
  shipped `org.meredian.Meredian.desktop` file plus one of geoclue's three routes — see
  [docs/geoclue-authorization.md](docs/geoclue-authorization.md), which also names the
  `whitelist=` stanza that authorises *agents* and does nothing for applications.
- **Elevation overrides** — `[location] elevation_high_deg` / `elevation_low_deg` move the
  evening and morning transitions; see the tint and schedule notes in the
  [README configuration table](#configuration-basics).
- **The polar policy** — above the polar circle a day with no horizon crossing is treated as that
  solar phase for the whole local day and re-evaluated at every midnight. `meredian status` names
  the policy rather than leaving a screen that never tints; see
  [docs/polar-policy.md](docs/polar-policy.md).
- **Manual schedule override** — specify explicit on/off times instead.
- **Fade-in / fade-out** — configurable warm and cool durations; see
  [Fade Specification](wiki/Fade.md).
- **Tint specification** — temperature, intensity, luminance compensation and full 3×3
  matrices; see [Tint Specification](wiki/Tint.md).
- **Per-output control** — target individual monitors by name, with a documented resolution
  chain and fallback behaviour; see [Output Selection](wiki/Output-Selection.md).
- **On/off switch** — toggle a running daemon from a keybind or the command line.
- **Wake and lock handling** — reset warm/neutral status after sleep, hibernation or a session
  lock; see [Wake Specification](wiki/Wake.md).
- **Compositor backends** — a small adapter layer translates Meredian's neutral core into
  whatever control surface each WM/DE exposes; see [How It Works](wiki/How-It-Works.md).

## Why Meredian?

The name is a mash-up of **meridian** — the sun's high point that the schedule follows — and
**red**, the warm end of the spectrum the tint moves toward.

Meredian is built around a 3×3 color-matrix control surface and a different standard of honesty
about what it can actually do. See [Why Meredian?](wiki/Comparison.md) for the comparison with
`hyprsunset`, `wlsunset`, `gammastep`/`redshift` and the GNOME/Plasma built-ins.

## Get started

### Requirements

- **Linux with a Wayland session.** Meredian reads `WAYLAND_DISPLAY` and `XDG_RUNTIME_DIR`; it does not use `DISPLAY`.
- **A compositor with a colour-matrix control surface.** The current support matrix:

  | Compositor | Probe | Tint (write) | Notes |
  |---|---|---|---|
  | **Hyprland** ≥ 0.45 | yes | **yes** | Needs `hyprctl` on your `PATH` and the `hyprland_ctm_control_manager_v1` protocol. Check with `meredian probe`. |
  | **niri**, Meredian fork | yes | **yes** | The fork's `ColorMatrix` output action over `$NIRI_SOCKET`; no read-back. **Upstream niri cannot be tinted.** |
  | **GNOME / Mutter** | yes | no | Probe-only: `SetOutputCTM` is a no-op on this mutter. |
  | **KWin** | yes | no | Probe-only: its night light is Kelvin-based. |
  | **X11** | yes | no | Probe-only: gamma control, no CTM surface. |
  | Anything else | yes | no | `meredian probe` reports what it finds; there is no write path for an unlisted surface. |

  `meredian probe` is the authority for your session; the table says what the adapters can do.
- **For automatic sunrise/sunset times:** GeoClue2, plus the shipped `org.meredian.Meredian.desktop` file authorised with it. You can skip GeoClue entirely by putting `lat` and `lon` in the config, or by using a manual schedule.
- **For installing:** [Home Manager](https://github.com/nix-community/home-manager) — the only supported install path (see [Install](#install)).

> [!NOTE]
> Meredian changes the colors **your display shows**. It does not alter the files, photos or videos themselves.

### Install

The supported install path is the **Home Manager module**: you need Nix and Home Manager.
There is no other supported install.

Add this flake as a Home Manager input, import the module, and enable it:

```nix
# flake.nix (inputs)
inputs.meredian.url = "github:nsrkn2n/meredian";

# home.nix
imports = [ inputs.meredian.homeModules.default ];

services.meredian.enable = true;

services.meredian.settings = {
  schedule.mode = "auto";
  tint.temperature = 4000;
};
```

Apply with `home-manager switch`. This installs the binary, writes
`~/.config/meredian/config.toml` from `settings`, and sets up a systemd user service
that starts with your graphical session and resets the tint when it stops. Your
compositor still has to expose the surface it needs (the matrix above).

### Development builds

These give you a binary only — no config file, no service, no session integration —
so they are for testing a checkout, not for installing:

```sh
nix run github:nsrkn2n/meredian -- probe   # run once without installing
nix build                                 # ./result/bin/meredian
cargo build --release                     # Rust 1.88+; ./target/release/meredian
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for the development workflow.

### Quick start

With the Home Manager module installed, configure `services.meredian.settings` and run
`home-manager switch`; the config file and the service already exist. Then:

1. Check what your compositor supports:

   ```console
   $ meredian probe
   ```

2. See what the daemon decided:

   ```console
   $ meredian status
   $ meredian outputs
   ```

3. Flip it on or off (handy for a keybind):

   ```console
   $ meredian toggle
   ```

**Running from a checkout without Home Manager (development only).** Create
`~/.config/meredian/config.toml` (or set `$XDG_CONFIG_HOME`):

```toml
[schedule]
mode = "manual"   # try "auto" for real sunrise/sunset times
on = "20:00"      # start warming at 8 pm
off = "07:00"     # return to normal at 7 am

[tint]
temperature = 4500.0
```

Validate it, then start the daemon in the foreground:

```console
$ meredian check-config ~/.config/meredian/config.toml
meredian: /home/you/.config/meredian/config.toml is valid
$ meredian run
```

For an always-on setup, use the Home Manager module above. `packaging/meredian.service`
exists for packagers; it is not a supported user install path.

### Configuration basics

The config file lives at `$XDG_CONFIG_HOME/meredian/config.toml`, or `~/.config/meredian/config.toml` when
that variable is unset. A missing file is not an error — the defaults apply.

| What you want | Where to set it |
|---|---|
| Follow sunrise and sunset automatically | `[schedule] mode = "auto"` (GeoClue2 supplies your location) |
| Use fixed on/off times | `[schedule] mode = "manual"` with `on` and `off` as `HH:MM` |
| Skip GeoClue completely | `[location] lat` and `lon` (or use a manual schedule) |
| Warmer or cooler tint | `[tint] temperature` in Kelvin — lower is warmer, default `4500.0` |
| Softer or stronger tint | `[tint] intensity` from `0.0` to `1.0` |
| Longer or shorter fades | `[fade] duration_secs`, or `warm_secs` / `cool_secs` separately |
| Tint only some monitors | `[outputs] include = ["DP-1"]`, and/or `exclude = [...]` |

All keys are optional. `[outputs] include = []` means **all** monitors, never "none". For the complete rules,
see [Tint Specification](wiki/Tint.md), [Fade Specification](wiki/Fade.md) and
[Selecting Outputs](wiki/Output-Selection.md).

### Everyday commands

| Command | What it does |
|---|---|
| `meredian run [--config <path>]` | Start the daemon and its fade schedule |
| `meredian check-config <path.toml>` | Check a config file before starting |
| `meredian probe` | Check what your compositor supports |
| `meredian status` | See the current tint and schedule state |
| `meredian status --json` | The same daemon state as one line of JSON, for scripts |
| `meredian outputs [--json]` | See every monitor and whether it is selected |
| `meredian toggle` | Flip a running daemon on or off — handy for a keybind |
| `meredian on` / `meredian off` | Give control back to the schedule / pause the tint for now |
| `meredian reset [--quiet]` | Restore normal colors |

`meredian help` or `meredian --help` prints the full usage.

### Troubleshooting

**The screen never changes on Hyprland.** Run `meredian probe`. If it reports `render:non_shader_cm=3`, the
compositor is ignoring color writes for ordinary window content. Set it to `1`:

```sh
hyprctl keyword render:non_shader_cm 1
```

Meredian reports this setting but never changes it for you. If the value is already `1` and fullscreen video or
games still look normal, check `render:non_shader_cm_interop` too (set it to `2` if it is `0`); fullscreen
content can bypass the external tint by design.

**Sunrise/sunset times are missing or wrong.** GeoClue2 may not know you are authorised. Install the shipped
`org.meredian.Meredian.desktop` file in `~/.local/share/applications/` (or `/usr/share/applications/` when
packaging), then authorise it with GeoClue. See [docs/geoclue-authorization.md](docs/geoclue-authorization.md).
To skip GeoClue entirely, set `[location] lat` and `lon`, or use a manual schedule.

**A monitor name does not match, or nothing gets tinted.** An unknown selector warns once and tints **all**
monitors until it resolves. Run `meredian outputs` and compare its names with what your compositor reports
(`hyprctl monitors -j` on Hyprland). See [docs/outputs-report.md](docs/outputs-report.md).

**niri refuses the request.** Tinting requires a fork of niri with the `ColorMatrix` output action and a working
`$NIRI_SOCKET`; upstream niri has no such action. The fork also offers no read-back, so a successful write is
reported as "applied, not verifiable" rather than as a confirmed tint. See
[docs/niri-backend.md](docs/niri-backend.md).

**The fade takes 30 minutes with no config file.** With no config file at all, the built-in fallback fade is
1800 seconds. Writing a config file — even one without a `[fade]` table — uses the documented 3-second default.

**Not sure the config is valid.** `meredian check-config <path.toml>` exits with an error and names the bad key
instead of starting with a broken file.

## Wiki

The detailed technical reference lives in [`wiki/`](wiki/Home.md):

- [Wiki home](wiki/Home.md) — index of every page
- [How It Works](wiki/How-It-Works.md) — CTM basics, throttle policy and the niri backend
- [Tint Specification](wiki/Tint.md) — every `[tint]` key and custom matrices
- [Fade Specification](wiki/Fade.md) — every `[fade]` key and directional fades
- [Wake Specification](wiki/Wake.md) — every `[wake]` key and logind events
- [Output Selection](wiki/Output-Selection.md) — selector chain, `[outputs]`, mirrors and `meredian outputs`
- [Known limitations](wiki/Known-Limitations.md) — what a color matrix and compositor surfaces cannot do
- [Why Meredian?](wiki/Comparison.md) — comparison with other night-light tools

### More documentation

- [docs/color-science.md](docs/color-science.md) — why the temperature setting works the way it does
- [docs/geoclue-authorization.md](docs/geoclue-authorization.md) — authorising automatic location
- [docs/niri-backend.md](docs/niri-backend.md) — the niri fork and its limits
- [docs/outputs-report.md](docs/outputs-report.md) — reading `meredian outputs`
- [docs/polar-policy.md](docs/polar-policy.md) — what happens above the polar circles

Run `meredian --help` for the command reference. Contributions are welcome — see
[CONTRIBUTING.md](CONTRIBUTING.md).

## Status

Meredian v0.1 ("First Light") is released. The Hyprland CTM backend and the
scheduling, fade, output-selection and D-Bus control layers are implemented and
covered by an automated test suite. The niri backend needs the Meredian niri
fork; GNOME/Mutter, KWin and X11 are probe-only — they report what they find but
do not write a tint. Home Manager is the only supported install path.
Real-desktop testing on the probe-only compositors is the main open work; see
[CONTRIBUTING.md](CONTRIBUTING.md) and
[Known limitations](wiki/Known-Limitations.md).

## License

GPL-3.0-or-later — see [LICENSE](LICENSE).
