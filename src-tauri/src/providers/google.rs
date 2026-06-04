use crate::db::Database;
use crate::links::extract_conference_url;
use crate::models::CalendarEvent;
use crate::oauth::get_token;
use anyhow::{anyhow, Result};
use chrono::{DateTime, Utc};
use parking_lot::Mutex;
use std::sync::Arc;

const EVENTS: &str = "https://www.googleapis.com/calendar/v3/calendars/primary/events";

pub async fn sync_google_account(
    db: Arc<Mutex<Database>>,
    account_id: &str,
) -> Result<usize> {
    let token = get_token("google")?
        .ok_or_else(|| anyhow!("Google not connected. Set PURRCALL_GOOGLE_CLIENT_ID and sign in."))?;

    let sync_token = {
        let guard = db.lock();
        guard.get_account_sync(account_id)?.0
    };

    let client = reqwest::Client::new();
    let time_min = Utc::now().to_rfc3339();
    let time_max = (Utc::now() + chrono::Duration::days(30)).to_rfc3339();

    let mut url = if let Some(st) = sync_token {
        format!("{EVENTS}?syncToken={}", urlencoding_simple(&st))
    } else {
        format!(
            "{EVENTS}?singleEvents=true&orderBy=startTime&timeMin={}&timeMax={}&maxResults=250",
            urlencoding_simple(&time_min),
            urlencoding_simple(&time_max)
        )
    };

    let mut count = 0;
    let mut next_sync: Option<String> = None;

    loop {
        let resp = client
            .get(&url)
            .bearer_auth(&token.access_token)
            .send()
            .await?
            .error_for_status()?;
        let body: serde_json::Value = resp.json().await?;

        if let Some(items) = body.get("items").and_then(|v| v.as_array()) {
            for item in items {
                if let Some(ev) = parse_google_event(account_id, item) {
                    db.lock().upsert_event(&ev)?;
                    count += 1;
                }
            }
        }

        if let Some(next) = body.get("nextSyncToken").and_then(|v| v.as_str()) {
            next_sync = Some(next.to_string());
        }

        if let Some(page) = body.get("nextPageToken").and_then(|v| v.as_str()) {
            url = format!("{EVENTS}?pageToken={}", urlencoding_simple(page));
            continue;
        }
        break;
    }

    if let Some(st) = next_sync {
        db.lock().set_sync_token(account_id, Some(&st))?;
    }

    Ok(count)
}

fn parse_google_event(account_id: &str, item: &serde_json::Value) -> Option<CalendarEvent> {
    let external_id = item.get("id")?.as_str()?.to_string();
    let title = item
        .get("summary")
        .and_then(|v| v.as_str())
        .unwrap_or("(No title)")
        .to_string();
    let (start_at, is_all_day) = parse_google_time(item.get("start")?)?;
    let (end_at, _) = parse_google_time(item.get("end")?)?;
    let location = item
        .get("location")
        .and_then(|v| v.as_str())
        .map(String::from);
    let description = item
        .get("description")
        .and_then(|v| v.as_str())
        .map(String::from);
    let hangout = item
        .get("hangoutLink")
        .and_then(|v| v.as_str())
        .map(String::from);
    let conference_url = hangout.or_else(|| {
        extract_conference_url(location.as_deref(), description.as_deref())
    });
    let is_online = conference_url.is_some();
    let recurrence_rule = item
        .get("recurrence")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        .and_then(|v| v.as_str())
        .map(String::from);

    Some(CalendarEvent {
        account_id: account_id.to_string(),
        external_id,
        title,
        start_at,
        end_at,
        location,
        description,
        conference_url,
        is_all_day,
        is_online,
        recurrence_rule,
    })
}

fn parse_google_time(v: &serde_json::Value) -> Option<(DateTime<Utc>, bool)> {
    if let Some(dt) = v.get("dateTime").and_then(|x| x.as_str()) {
        return DateTime::parse_from_rfc3339(dt)
            .ok()
            .map(|d| (d.with_timezone(&Utc), false));
    }
    if let Some(d) = v.get("date").and_then(|x| x.as_str()) {
        let parsed = format!("{d}T00:00:00Z");
        return DateTime::parse_from_rfc3339(&parsed)
            .ok()
            .map(|d| (d.with_timezone(&Utc), true));
    }
    None
}

fn urlencoding_simple(s: &str) -> String {
    s.replace(':', "%3A").replace('+', "%2B")
}
