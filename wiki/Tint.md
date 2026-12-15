## Tint Specification

The `[tint]` table decides what the screen fades to. Every key is optional:

```toml
[tint]
temperature = 4500.0            # Kelvin, 1000–10000 (out-of-band values clamp
                                # and are announced, never silently accepted)
intensity = 1.0                 # 0.0–1.0, scales the whole target matrix
preserve_luminance = false      # raise red to put back the luminance a
                                # warm diagonal tint removes
# multipliers = { r = 1.0, g = 0.8, b = 0.6 }   # per-channel override of temperature
```

Want content re-routed rather than just warmed? `matrix` is a **full 3×3
override**, row-major, that replaces both `temperature` and `multipliers`. Every
coefficient must be a finite number `>= 0` — a negative or `nan` entry is rejected
with a message naming the element (`tint.matrix[1][2] = -0.5 is negative`), never
silently clamped. Under `matrix`, `intensity` still multiplies all nine
coefficients, while `preserve_luminance` is ignored: the compensation exists to
undo the luminance a *diagonal* warm tint removes, and on a custom matrix there is
nothing to put back. The red-mono example sends every channel into red at Rec.709
luma weights, so the screen shows the picture's brightness in red and nothing in
green or blue:

```toml
[tint]
matrix = [[0.2126, 0.7152, 0.0722],
          [0.0,    0.0,    0.0   ],
          [0.0,    0.0,    0.0   ]]
```

Because the matrix is interpolated coefficient-by-coefficient, a custom matrix
fades in and out exactly like a temperature tint does. `meredian check-config`
validates the file before the daemon starts.
