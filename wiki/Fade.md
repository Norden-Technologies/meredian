## Fade Specification

The `[fade]` table decides how long a transition takes. Every key is optional:

```toml
[fade]
duration_secs = 3          # seconds, the fallback for both directions (default 3, minimum 1)
warm_secs = 4              # optional: a fade TOWARD the tint
cool_secs = 3              # optional: a fade back to neutral
# curve = "smoothstep"     # "linear" or "smoothstep"
```

A fade toward the tint WARMS the screen and takes `warm_secs`; a fade back to
identity COOLS it and takes `cool_secs` — whether it was started by a scheduled
boundary, a location change that flips the phase, or a manual on/off toggle. Either
key omitted falls back to `duration_secs`, so a file that sets only the base behaves
exactly as before the directional keys existed. Fades are transitions, not ramps: the
default is 3 s and the shortest legal value is 1 s — 0 is rejected with a message
naming the key, because a zero-length "fade" would be a switch with no ramp at all.
