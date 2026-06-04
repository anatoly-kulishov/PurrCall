# OAuth setup (Google + Microsoft)

## Google Calendar

1. Create a project in [Google Cloud Console](https://console.cloud.google.com/).
2. Enable **Google Calendar API**.
3. Create **OAuth 2.0 Client ID** → Application type: **Desktop app**.
4. Add authorized redirect URI: `http://127.0.0.1:3847/oauth/callback` (default in PurrCall).
5. Set environment variables before running:

```bash
export PURRCALL_GOOGLE_CLIENT_ID="your-client-id.apps.googleusercontent.com"
```

## Microsoft Graph (Outlook / M365)

1. Register an app in [Microsoft Entra](https://entra.microsoft.com/) → App registrations.
2. Platform: **Mobile and desktop applications**.
3. Redirect URI: `http://127.0.0.1:3847/oauth/callback`.
4. API permissions (delegated): `Calendars.Read`, `offline_access`, `openid`, `profile`.
5. Set:

```bash
export PURRCALL_MICROSOFT_CLIENT_ID="your-application-id"
```

## Notes

- PurrCall uses PKCE; no client secret is embedded in the desktop binary.
- Without env vars, **mock calendar** mode seeds demo events for development.
