use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NextEventDto {
    pub title: String,
    pub start: String,
    pub conference_url: Option<String>,
    pub minutes_left: i64,
    pub event_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub offsets_minutes: Vec<i64>,
    pub silent_hours_start: Option<String>,
    pub silent_hours_end: Option<String>,
    pub professional_mode: bool,
    pub skip_all_day: bool,
    pub sound_enabled: bool,
    pub meow_pack_enabled: bool,
    pub onboarding_complete: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            offsets_minutes: vec![5, 1, 0],
            silent_hours_start: Some("22:00".into()),
            silent_hours_end: Some("08:00".into()),
            professional_mode: false,
            skip_all_day: true,
            sound_enabled: true,
            meow_pack_enabled: false,
            onboarding_complete: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountDto {
    pub id: String,
    pub provider: String,
    pub email: Option<String>,
    pub display_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlertPayload {
    pub stage: String,
    pub title: String,
    pub start: String,
    pub minutes_left: i64,
    pub conference_url: Option<String>,
    pub event_id: String,
    pub professional_mode: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OAuthStatus {
    pub provider: String,
    pub connected: bool,
    pub email: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncResult {
    pub events_synced: usize,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct CalendarEvent {
    pub account_id: String,
    pub external_id: String,
    pub title: String,
    pub start_at: chrono::DateTime<chrono::Utc>,
    pub end_at: chrono::DateTime<chrono::Utc>,
    pub location: Option<String>,
    pub description: Option<String>,
    pub conference_url: Option<String>,
    pub is_all_day: bool,
    pub is_online: bool,
    pub recurrence_rule: Option<String>,
}
