## Wake Specification

The `[wake]` table decides what the warm/neutral status is reset against when
the session comes back from sleep or hibernation, or is locked:

```toml
[wake]
mode = "time"    # "time" (default) or "manual"
```

- `time` (the default) drops an **ephemeral** pin (a warm or neutral override
  made by hand) so the schedule for the current time and timezone decides what
  the screen should be. A **standing** pin is the user's explicit "ignore the
  schedule" and survives.
- `manual` re-applies the last status the user set by hand, so a warm screen
  stays warm across a suspend even when the schedule would have cooled it. The
  remembered status lives in memory only: a daemon restart starts from the
  schedule again.

The events come from systemd-logind: `PrepareForSleep` (the resume half) and
the session's `Lock` signal. A lockscreen that does not tell logind it locked
(for example a bare compositor screensaver) is not observed. The listener is
part of the D-Bus build (`dbus`, on by default); without it the table is
accepted and nothing listens.
