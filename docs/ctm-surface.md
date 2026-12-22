# The compositor CTM surface Meredian needs

**Status: a discussion document, not a standard and not an accepted proposal.**
Nothing described here is implemented by any compositor, and no upstream project
has agreed to it. The surfaces Meredian speaks today are documented in
[niri-backend.md](niri-backend.md) and
[hyprland-ctm-control-v1.xml](../protocols/hyprland-ctm-control-v1.xml); this note
asks what a better one would have to contain. Feedback is welcome through the
project's issue tracker or as a pull request against this file.

Meredian is a night-light daemon: it fades a warm 3×3 matrix on each display. Every
backend it has or could have reduces to three questions a compositor must answer:
can I write a matrix to this output, what matrix is actually applied, and what does
this output do to colour? The internal vocabulary for the answers already exists in
[`src/backend.rs`](../src/backend.rs) (`CtmBackend`, `TintCapability`,
`ProbeResult`) and [`src/core/mat3.rs`](../src/core/mat3.rs) (`Mat3`,
`ColorDomain`). This document is about the surface those types would map onto.

## What exists today

| Surface | 3×3 write | Read-back | Discovery |
|---|---|---|---|
| `hyprland_ctm_control_manager_v1` | yes: nine `fixed`, non-negative, then `commit` | **not in the protocol**; only `hyprctl monitors -j` out of band | `wl_registry` global; `render:non_shader_cm*` via `hyprctl getoption` |
| niri fork IPC `ColorMatrix` | yes: `Set` / `Reset` per output | **none**: the `Applied` ack is the whole reply | `Version` and `Outputs` round trips; no matrix field |
| GNOME/Mutter, KWin, X11 | no write path | compositor-specific, probe-only | temperature or gamma reported, never presented as a matrix |

None of these answers all three questions on one surface. That gap is what this
note is about.

## The minimal surface

### 1. A per-output 3×3 write

- Address one output by a stable handle, carry nine coefficients, row-major.
- Define commit semantics precisely. Today the same write can mean opposite things
  for an output that was not mentioned: Hyprland's `commit` resets every unset
  output to identity, while the niri fork's per-output request leaves the others
  alone. A surface must say which, because a client that fades two monitors and a
  client that fades one behave differently under each rule.
- State the accepted coefficient range, whether negative or non-finite values are
  refused, and how a refusal is reported. A refusal that leaves a previous matrix
  silently in place is worse than an error: the screen freezes and the log is the
  only witness.
- s24.8 fixed-point is enough precision for a tint (Meredian's own codec is
  `S24_8`), but the precision applied must be discoverable rather than assumed.

### 2. Read-back of the applied matrix

- A per-output query that returns the matrix currently in effect, including
  identity when none was ever set.
- The **applied** value, not the requested one. If the compositor animates
  commits, the reply should say whether it is the current animated value or the
  target, or expose both.
- An explicit "read-back is not supported" capability, rather than an empty or
  absent field that a client could mistake for identity.
- Why it matters: the probe's behavioural self-test compares a write against the
  compositor's own state; `meredian status` reports whether a frame was verified;
  a restart or crash can restore what was there before; and two night-light tools
  can notice each other instead of fighting. Hyprland today needs an external
  `hyprctl` for this, and niri cannot do it at all.

### 3. Capability discovery

This is the part that is usually missing and the part that decides whether a
client can be honest.

| Question | Values Meredian needs | Why |
|---|---|---|
| Is a CTM present? | per output: yes / no / unknown | absence is a normal answer, not a broken environment |
| Which colour space does the matrix apply in? | linear-light / encoded / unknown | `Mat3` travels with a `ColorDomain`; silently reinterpreting coefficients changes the colour without saying so |
| What is the output encoding? | transfer function (sRGB, PQ, HLG, unknown), bit depth, full or limited range, HDR flag | the CTM's position relative to encoding, range compression and an HDR pipeline is exactly what is undocumented today |
| What are the coefficient constraints? | min, max, negatives allowed? | avoids `invalid_matrix` and a stale previous frame |
| Who owns the surface? | free / held by *name* | two tinting clients must not overwrite each other silently |
| What happens on lifecycle events? | manager destroy, output unplug, modeset, suspend | restore semantics differ per compositor today |

## Sketch: a Wayland protocol extension

There is no standard Wayland protocol for a per-output 3×3 matrix at the time of
writing. `wp_color_management_v1` describes colourimetry, not an output
transform; `zwlr_gamma_control_v1` sets per-channel ramps with no cross-channel
mixing; `hyprland_ctm_control_manager_v1` is one compositor's write-only
extension. A new extension could be shaped like this. The names are placeholders
and nothing below is registered anywhere.

```xml
<interface name="ctm_control_manager_v1" version="1">
  <request name="get_controller">
    <arg name="id" type="new_id" interface="ctm_control_v1"/>
    <arg name="output" type="object" interface="wl_output"/>
  </request>
  <request name="destroy" type="destructor"/>
</interface>

<interface name="ctm_control_v1" version="1">
  <!-- Sent on creation, and again if this output's capabilities change. -->
  <event name="capabilities">
    <arg name="flags" type="uint"/>        <!-- bit 0: CTM; bit 1: read-back -->
    <arg name="color_space" type="uint"/>  <!-- 0 linear-light, 1 encoded, 2 unknown -->
    <arg name="transfer" type="uint"/>     <!-- sRGB, PQ, HLG, unknown -->
    <arg name="bits" type="uint"/>         <!-- 0 = unknown -->
    <arg name="range" type="uint"/>        <!-- full, limited, unknown -->
    <arg name="coefficient_min" type="fixed"/>
    <arg name="coefficient_max" type="fixed"/>
  </event>

  <request name="set_matrix">
    <arg name="m0" type="fixed"/> <!-- … m8, row-major -->
  </request>
  <request name="commit"/>

  <request name="get_matrix"/>
  <event name="matrix">
    <arg name="m0" type="fixed"/> <!-- … m8 -->
    <arg name="serial" type="uint"/> <!-- ties the reply to the query -->
  </event>

  <event name="failed">
    <arg name="error" type="uint"/>
    <arg name="detail" type="string"/>
  </event>

  <request name="destroy" type="destructor"/>
</interface>
```

Notes on the shape:

- `wl_fixed` is signed s24.8. If more precision is ever wanted, a pair of `uint`s
  carrying an IEEE-754 `f64` is the portable route, and that should be an explicit
  decision rather than a silent truncation.
- The capability event is per output, because HDR and SDR outputs can differ and a
  monitor can be hotplugged.
- Access control is a policy question this sketch does not answer. The Hyprland
  extension calls itself privileged; a new one should say who may bind it and what
  happens when two clients do.

## Sketch: a niri IPC action

The fork's existing write stays as it is; this only adds two inner variants to
the same `ColorMatrix` envelope.

```jsonc
// capability query
{"Output":{"output":"eDP-1","action":{"ColorMatrix":{"Capabilities":null}}}}
{"Ok":{"ColorMatrixCapabilities":{"ctm":true,"read_back":true,
  "color_space":"LinearLight","transfer":"Srgb","bits":10,"range":"Full",
  "coefficient_min":0.0,"coefficient_max":8388607.99609375}}}

// read-back
{"Output":{"output":"eDP-1","action":{"ColorMatrix":{"matrix":{"Get":null}}}}}
{"Ok":{"ColorMatrix":{"matrix":[1.0,0.0,0.0,0.0,1.0,0.0,0.0,0.0,1.0],
  "color_space":"LinearLight","quantization":"s24.8"}}}

// the write that exists today
{"Output":{"output":"eDP-1","action":{"ColorMatrix":{"matrix":{"Set":{"matrix":[1.0,0.0,0.0,0.0,1.0,0.0,0.0,0.0,1.0]}}}}}}
{"Ok":{"OutputConfigChanged":"Applied"}}
```

Two cautions:

- niri's IPC refusal is a bare `{"Err":"<text>"}`. A client must not match that
  text, so a surface that adds read-back and capabilities deserves a structured
  refusal (a documented enum, or an `OutputConfigChanged` variant) rather than
  prose. This is a sketch, not a patch.
- `Outputs` has no matrix field today. Adding one would be an alternative to a new
  action, but it changes every consumer's schema; the action variant keeps the
  change additive. Which is better is an open question, not a decision.

## Error cases worth designing for

- an invalid matrix: a negative where none is allowed, NaN or infinity, or a
  coefficient outside the advertised range;
- a colour-space mismatch: a linear-light frame sent to a surface that applies in
  encoded space (refuse, never reinterpret);
- the output disappearing between the write and the reply;
- no CTM, or no read-back, on this output;
- another client already holding the surface;
- an animated commit, so a read-back is an intermediate value rather than the
  target;
- a timeout or lost reply on a write. niri's IPC has no request serials, which is
  why a write whose reply is lost must stay `outcome unknown` and never be
  recorded as applied. A `Get` is side-effect free, so it can at least be retried.

## Open questions

- Should the colour space and encoding be properties of the manager, the output,
  or the commit? An HDR output and an SDR output on one seat may not agree.
- What exactly should read-back return while the compositor animates a fade, and
  should the answer be a snapshot or the target?
- Is s24.8 enough once HDR is involved, or should the wire carry `f64`?
- Meredian only emits non-negative matrices. General colour management needs
  negative coefficients for gamut conversion, so should the surface allow them
  with the constraint advertised, or stay non-negative by design?
- Should ownership be exclusive (one manager at a time, like Hyprland's
  `blocked` event) or stackable with a defined order?
- Where should such a surface live: a Wayland protocol in `wayland-protocols`, a
  compositor-specific extension, a shared library's protocol set, or each
  compositor's IPC? Nothing here claims that any of those projects wants it.

If you run a compositor, a colour-management stack, or a client that would use
this, the most useful feedback is which of these fields you could provide
honestly and which you could not.
