## Known limitations

A linear 3x3 colour matrix has boundaries, and the compositor surface it is
written to has more. These are Meredian's known limitations — each is a limit of
the design or of the platform, stated here so that a screen which never changes
is not a mystery:

- **The `render:non_shader_cm` gate.** Hyprland's `render:non_shader_cm` option
  decides whether the compositor colour-manages content that is not drawn through
  a shader. It defaults to `3` (*ignore*) on current releases, and with `3` the
  compositor has not been told to colour-manage: CTM-protocol writes are ignored
  for that content, so the tint never appears. `meredian probe` and
  `meredian status` report the value they read on their `settings:` line
  (`render:non_shader_cm=3 … (reported, never set)`); Meredian never changes the
  option for you. If your screen never changes, set it to `1`:
  `hyprctl keyword render:non_shader_cm 1`.
- **Fullscreen photo/video/game content drops the external CTM.** Hyprland's
  `render:non_shader_cm_interop` path lets a fullscreen client's buffer go to a
  hardware plane without the compositor's colour management, so a fullscreen
  video, photo viewer or game can appear untinted while the desktop around it is
  tinted. Meredian writes the CTM and cannot change this — the interop path
  bypasses the external CTM by design.
- **The hardware cursor is not tinted.** The cursor is composited outside the
  colour transform, so it keeps its own colours while the rest of the screen is
  tinted.
- **The tint is absent from screenshots and screen recordings.** Capture reads the
  buffer before the colour transform is applied, so a screenshot of a tinted
  screen comes out untinted.
- **HDR behaviour is undocumented.** Whether the CTM is honoured, bypassed or
  composed differently in HDR mode is not documented by the compositors. Meredian
  does not detect HDR, promises no result, and HDR is out of scope for v0.1.
- **The CTM's position relative to limited-range (16–235) scaling is not
  documented.** Meredian's coefficients are applied as the DRM colour transform
  describes, in linear light; but where the CTM sits relative to the compositor's
  intermediate buffer and its limited-range (16–235) scaling is not specified by
  the compositors, so the colour-science claim carries that caveat.
- **The niri backend needs the CTM fork, and its writes cannot be confirmed.**
  Meredian's niri backend speaks the fork's own `ColorMatrix` IPC action;
  **upstream niri does not have it**, so on a non-fork niri the request is
  refused and `meredian probe` reports the refusal rather than attempting a
  silent fallback. The fork exposes **no CTM read-back**, so a write that
  succeeds cannot be confirmed — the honest report is the literal
  `applied, not verifiable (niri reports no CTM read-back)`, and
  `meredian status`'s `verified` value is that same sentence, never a boolean
  success. Upstream niri (`niri-wm/niri`, `main`, checked 2026-12-08) has not
  added the action or a client-facing matrix API; its colour-matrix PR was
  closed unmerged under the project's LLM policy. See
  [upstream status](../docs/niri-backend.md#upstream-status-checked-2026-12-08).
  The 100 ms read deadline is
  Meredian's own application budget, not a niri guarantee; see
  [docs/niri-backend.md](../docs/niri-backend.md) for the full contract.
