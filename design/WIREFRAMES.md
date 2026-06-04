# PurrCall — Wireframe spec (MVP)

## Screens

1. **Onboarding / Welcome** — mascot + Connect Google / Microsoft / Skip (demo).
2. **Onboarding / Permissions** — calendar read-only explanation, privacy link.
3. **Onboarding / Test alert** — button triggers T-5 preview.
4. **Settings / Accounts** — connected providers, disconnect.
5. **Settings / Alerts** — offsets [5,1,0], silent hours, skip all-day.
6. **Settings / Appearance** — Professional mode, sound pack toggle.
7. **Overlay T-5** — corner card 420px, cat animation, event title, countdown.
8. **Overlay T-1** — stronger border glow, same layout.
9. **Overlay T-0** — Join primary, Snooze 2/5/10, Dismiss.
10. **Tray menu** — Next event, Open settings, Test T-5, Quit.

## Layout (overlay)

```
+----------------------------------+
|  [Cat animation area 160px]      |
|  Meeting title                   |
|  Starts in 4:32                  |
|  [ Join ]  [ Snooze v ] [ x ]    |
+----------------------------------+
```

## Decisions (discovery defaults)

- Default alert: **T-5 card** (not full-screen at T-5).
- Full-screen optional at T-0 (setting off by default).
- Cat visible by default; Professional mode in Settings.
