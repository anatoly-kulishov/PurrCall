# PurrCall Beta (v0.1.0)

## Build locally

Requirements: Node 20+, Rust stable, platform Tauri prerequisites.

```bash
cd ~/Projects/purrcall
npm install
npm run tauri dev
```

## Demo without OAuth

1. Launch app → onboarding → **Try demo calendar**.
2. Settings → **Test T-5** to preview cat alert overlay.

## Real OAuth

See [OAUTH_SETUP.md](./OAUTH_SETUP.md). Set `PURRCALL_GOOGLE_CLIENT_ID` and/or `PURRCALL_MICROSOFT_CLIENT_ID` before `tauri dev`.

## Beta metrics (manual)

- Track missed meetings (user survey).
- D7 retention: did user open app day 7?
- Connected calendars count.

## Distribution (pre-store)

- macOS: `npm run tauri build` → `src-tauri/target/release/bundle/dmg/`
- Windows: `src-tauri/target/release/bundle/msi/`

Signing: Developer ID (macOS) and Authenticode (Windows) required for public beta.
