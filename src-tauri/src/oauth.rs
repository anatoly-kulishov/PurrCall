use anyhow::{anyhow, Result};
use oauth2::basic::BasicClient;
use oauth2::{
    AuthUrl, AuthorizationCode, ClientId, CsrfToken, PkceCodeChallenge, PkceCodeVerifier,
    RedirectUrl, Scope, TokenResponse, TokenUrl,
};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tiny_http::{Response as HttpResponse, Server};

const REDIRECT: &str = "http://127.0.0.1:3847/oauth/callback";

#[derive(Clone, Serialize, Deserialize)]
pub struct StoredToken {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_at: Option<i64>,
}

static PKCE: Mutex<Option<(String, PkceCodeVerifier)>> = Mutex::new(None);

fn keyring_entry(provider: &str) -> Result<keyring::Entry> {
    Ok(keyring::Entry::new("purrcall", &format!("oauth_{provider}"))?)
}

pub fn save_token(provider: &str, token: &StoredToken) -> Result<()> {
    let json = serde_json::to_string(token)?;
    keyring_entry(provider)?.set_password(&json)?;
    Ok(())
}

pub fn get_token(provider: &str) -> Result<Option<StoredToken>> {
    match keyring_entry(provider)?.get_password() {
        Ok(json) => Ok(Some(serde_json::from_str(&json)?)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub fn clear_token(provider: &str) -> Result<()> {
    let _ = keyring_entry(provider)?.delete_credential();
    Ok(())
}

pub fn google_client() -> Option<BasicClient> {
    let id = std::env::var("PURRCALL_GOOGLE_CLIENT_ID").ok()?;
    Some(BasicClient::new(
        ClientId::new(id),
        None,
        AuthUrl::new("https://accounts.google.com/o/oauth2/v2/auth".to_string()).ok()?,
        Some(TokenUrl::new("https://oauth2.googleapis.com/token".to_string()).ok()?),
    ))
}

pub fn microsoft_client() -> Option<BasicClient> {
    let id = std::env::var("PURRCALL_MICROSOFT_CLIENT_ID").ok()?;
    let tenant = std::env::var("PURRCALL_MICROSOFT_TENANT").unwrap_or_else(|_| "common".into());
    Some(BasicClient::new(
        ClientId::new(id),
        None,
        AuthUrl::new(format!(
            "https://login.microsoftonline.com/{tenant}/oauth2/v2.0/authorize"
        ))
        .ok()?,
        Some(TokenUrl::new(format!(
            "https://login.microsoftonline.com/{tenant}/oauth2/v2.0/token"
        ))
        .ok()?),
    ))
}

pub fn oauth_start(provider: &str) -> Result<String> {
    let provider_owned = provider.to_string();
    let (client, scopes): (BasicClient, Vec<Scope>) = match provider {
        "google" => (
            google_client().ok_or_else(|| anyhow!("PURRCALL_GOOGLE_CLIENT_ID not set"))?,
            vec![
                Scope::new("https://www.googleapis.com/auth/calendar.readonly".into()),
                Scope::new("openid".into()),
                Scope::new("email".into()),
            ],
        ),
        "microsoft" => (
            microsoft_client().ok_or_else(|| anyhow!("PURRCALL_MICROSOFT_CLIENT_ID not set"))?,
            vec![
                Scope::new("Calendars.Read".into()),
                Scope::new("offline_access".into()),
                Scope::new("openid".into()),
                Scope::new("profile".into()),
            ],
        ),
        _ => return Err(anyhow!("unknown provider")),
    };

    let (pkce_challenge, pkce_verifier) = PkceCodeChallenge::new_random_sha256();
    let (auth_url, csrf) = client
        .authorize_url(CsrfToken::new_random)
        .add_scopes(scopes)
        .set_pkce_challenge(pkce_challenge)
        .url();

    *PKCE.lock().unwrap() = Some((csrf.secret().clone(), pkce_verifier));

    std::thread::spawn(move || {
        let _ = run_loopback_server(provider_owned, client);
    });

    Ok(auth_url.to_string())
}

fn run_loopback_server(provider: String, client: BasicClient) -> Result<()> {
    let server = Server::http("127.0.0.1:3847").map_err(|e| anyhow!("{e}"))?;
    for request in server.incoming_requests() {
        let url = request.url().to_string();
        if !url.starts_with("/oauth/callback") {
            let _ = request.respond(HttpResponse::from_string("Not found").with_status_code(404));
            continue;
        }
        let code = extract_param(&url, "code");
        let state = extract_param(&url, "state");
        let pkce = PKCE.lock().unwrap().take();
        let Some((expected_csrf, verifier)) = pkce else {
            let _ = request.respond(HttpResponse::from_string("Session expired").with_status_code(400));
            continue;
        };
        if state.as_deref() != Some(expected_csrf.as_str()) {
            let _ = request.respond(HttpResponse::from_string("Invalid state").with_status_code(400));
            continue;
        };
        let Some(code) = code else {
            let _ = request.respond(HttpResponse::from_string("Missing code").with_status_code(400));
            continue;
        };
        let rt = tokio::runtime::Runtime::new().map_err(|e| anyhow!("{e}"))?;
        let redirect = RedirectUrl::new(REDIRECT.to_string()).map_err(|e| anyhow!("{e}"))?;
        let token = rt.block_on(async {
            client
                .exchange_code(AuthorizationCode::new(code))
                .set_redirect_uri(std::borrow::Cow::Owned(redirect))
                .set_pkce_verifier(verifier)
                .request_async(oauth2::reqwest::async_http_client)
                .await
        })?;
        let stored = StoredToken {
            access_token: token.access_token().secret().clone(),
            refresh_token: token.refresh_token().map(|t| t.secret().clone()),
            expires_at: token.expires_in().map(|d| {
                chrono::Utc::now().timestamp() + d.as_secs() as i64
            }),
        };
        save_token(&provider, &stored)?;
        let _ = request.respond(
            HttpResponse::from_string(
                "<html><body><h1>PurrCall connected</h1><p>You can close this window.</p></body></html>",
            )
            .with_header(
                tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"text/html"[..]).unwrap(),
            ),
        );
        break;
    }
    Ok(())
}

fn extract_param(url: &str, key: &str) -> Option<String> {
    let query = url.split('?').nth(1)?;
    for pair in query.split('&') {
        let mut parts = pair.splitn(2, '=');
        if parts.next()? == key {
            return parts.next().map(|v| v.to_string());
        }
    }
    None
}

pub fn oauth_status() -> Vec<crate::models::OAuthStatus> {
    vec![
        crate::models::OAuthStatus {
            provider: "google".into(),
            connected: get_token("google").ok().flatten().is_some(),
            email: None,
        },
        crate::models::OAuthStatus {
            provider: "microsoft".into(),
            connected: get_token("microsoft").ok().flatten().is_some(),
            email: None,
        },
    ]
}
