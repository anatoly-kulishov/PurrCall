use crate::db::Database;
use crate::links::extract_conference_url;
use crate::models::CalendarEvent;
use crate::oauth::get_token;
use anyhow::{anyhow, Result};
use chrono::{DateTime, Utc};
use parking_lot::Mutex;
use std::sync::Arc;

pub async fn sync_microsoft_account(
    db: Arc<Mutex<Database>>,
    account_id: &str,
) -> Result<usize> {
    let token = get_token("microsoft")?.ok_or_else(|| {
        anyhow!("Microsoft not connected. Set PURRCALL_MICROSOFT_CLIENT_ID and sign in.")
    })?;

    let delta_link = {
        let guard = db.lock();
        guard.get_account_sync(account_id)?.1
    };

    let start = Utc::now().to_rfc3339();
    let end = (Utc::now() + chrono::Duration::days(30)).to_rfc3339();

    let url = delta_link.unwrap_or_else(|| {
        format!(
            "https://graph.microsoft.com/v1.0/me/calendarView/delta?startDateTime={start}&endDateTime={end}"
        )
    });

    let client = reqwest::Client::new();
    let resp = client
        .get(&url)
        .bearer_auth(&token.access_token)
        .header("Prefer", "odata.maxpagesize=100")
        .send()
        .await?
        .error_for_status()?;
    let body: serde_json::Value = resp.json().await?;

    let mut count = 0;
    if let Some(items) = body.get("value").and_then(|v| v.as_array()) {
        for item in items {
            if item.get("@removed").is_some() {
                continue;
            }
            if let Some(ev) = parse_graph_event(account_id, item) {
                db.lock().upsert_event(&ev)?;
                count += 1;
            }
        }
    }

    if let Some(link) = body.get("@odata.deltaLink").and_then(|v| v.as_str()) {
        db.lock().set_delta_link(account_id, Some(link))?;
    }

    Ok(count)
}

fn parse_graph_event(account_id: &str, item: &serde_json::Value) -> Option<CalendarEvent> {
    let external_id = item.get("id")?.as_str()?.to_string();
    let title = item
        .get("subject")
        .and_then(|v| v.as_str())
        .unwrap_or("(No title)")
        .to_string();
    let start_at = parse_graph_datetime(item.get("start")?)?;
    let end_at = parse_graph_datetime(item.get("end")?)?;
    let location = item
        .get("location")
        .and_then(|l| l.get("displayName"))
        .and_then(|v| v.as_str())
        .map(String::from);
    let description = item
        .get("bodyPreview")
        .and_then(|v| v.as_str())
        .map(String::from);
    let online = item
        .get("onlineMeeting")
        .and_then(|o| o.get("joinUrl"))
        .and_then(|v| v.as_str())
        .map(String::from);
    let conference_url = online.or_else(|| {
        extract_conference_url(location.as_deref(), description.as_deref())
    });
    let is_online = conference_url.is_some();

    Some(CalendarEvent {
        account_id: account_id.to_string(),
        external_id,
        title,
        start_at,
        end_at,
        location,
        description,
        conference_url,
        is_all_day: item.get("isAllDay").and_then(|v| v.as_bool()).unwrap_or(false),
        is_online,
        recurrence_rule: None,
    })
}

fn parse_graph_datetime(v: &serde_json::Value) -> Option<DateTime<Utc>> {
    let raw = v.get("dateTime")?.as_str()?;
    let normalized = if raw.ends_with('Z') {
        raw.to_string()
    } else {
        format!("{raw}Z")
    };
    DateTime::parse_from_rfc3339(&normalized)
        .ok()
        .map(|d| d.with_timezone(&Utc))
}
