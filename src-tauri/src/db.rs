use crate::models::{AccountDto, AppSettings, CalendarEvent};
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection};
use std::path::PathBuf;
use parking_lot::Mutex;
use uuid::Uuid;

const MIGRATION: &str = include_str!("../db/migrations/001_init.sql");

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn open() -> Result<Self> {
        let path = db_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(&path)?;
        conn.execute_batch(MIGRATION)?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.ensure_default_alert_rule()?;
        Ok(db)
    }

    fn ensure_default_alert_rule(&self) -> Result<()> {
        let conn = self.conn.lock();
        let count: i64 =
            conn.query_row("SELECT COUNT(*) FROM alert_rules", [], |r| r.get(0))?;
        if count == 0 {
            conn.execute(
                "INSERT INTO alert_rules (calendar_id, offsets_minutes, enabled) VALUES (NULL, '[5,1,0]', 1)",
                [],
            )?;
        }
        Ok(())
    }

    pub fn get_settings(&self) -> Result<AppSettings> {
        let conn = self.conn.lock();
        let json: Option<String> = conn
            .query_row(
                "SELECT value FROM settings WHERE key = 'app'",
                [],
                |r| r.get(0),
            )
            .ok();
        if let Some(j) = json {
            Ok(serde_json::from_str(&j)?)
        } else {
            Ok(AppSettings::default())
        }
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<()> {
        let conn = self.conn.lock();
        let json = serde_json::to_string(settings)?;
        conn.execute(
            "INSERT INTO settings (key, value) VALUES ('app', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![json],
        )?;
        Ok(())
    }

    pub fn list_accounts(&self) -> Result<Vec<AccountDto>> {
        let conn = self.conn.lock();
        let mut stmt = conn.prepare(
            "SELECT id, provider, email, display_name FROM accounts ORDER BY created_at",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(AccountDto {
                id: r.get(0)?,
                provider: r.get(1)?,
                email: r.get(2)?,
                display_name: r.get(3)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn upsert_account(
        &self,
        provider: &str,
        email: Option<&str>,
        display_name: Option<&str>,
    ) -> Result<String> {
        let conn = self.conn.lock();
        let existing: Option<String> = conn
            .query_row(
                "SELECT id FROM accounts WHERE provider = ?1 AND (email IS ?2 OR email = ?2)",
                params![provider, email],
                |r| r.get(0),
            )
            .ok();
        let now = Utc::now().to_rfc3339();
        if let Some(id) = existing {
            conn.execute(
                "UPDATE accounts SET display_name = ?1, updated_at = ?2 WHERE id = ?3",
                params![display_name, now, id],
            )?;
            return Ok(id);
        }
        let id = Uuid::new_v4().to_string();
        conn.execute(
            "INSERT INTO accounts (id, provider, email, display_name, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
            params![id, provider, email, display_name, now],
        )?;
        Ok(id)
    }

    pub fn disconnect_account(&self, id: &str) -> Result<()> {
        let conn = self.conn.lock();
        conn.execute("DELETE FROM events WHERE account_id = ?1", params![id])?;
        conn.execute("DELETE FROM accounts WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn upsert_event(&self, event: &CalendarEvent) -> Result<()> {
        let conn = self.conn.lock();
        let id = format!("{}:{}", event.account_id, event.external_id);
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO events (id, account_id, external_id, title, start_at, end_at, location,
             description, conference_url, is_all_day, is_online, recurrence_rule, updated_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)
             ON CONFLICT(id) DO UPDATE SET
             title=excluded.title, start_at=excluded.start_at, end_at=excluded.end_at,
             location=excluded.location, description=excluded.description,
             conference_url=excluded.conference_url, is_all_day=excluded.is_all_day,
             is_online=excluded.is_online, recurrence_rule=excluded.recurrence_rule,
             updated_at=excluded.updated_at",
            params![
                id,
                event.account_id,
                event.external_id,
                event.title,
                event.start_at.to_rfc3339(),
                event.end_at.to_rfc3339(),
                event.location,
                event.description,
                event.conference_url,
                event.is_all_day as i32,
                event.is_online as i32,
                event.recurrence_rule,
                now,
            ],
        )?;
        Ok(())
    }

    pub fn events_in_range(&self, from: DateTime<Utc>, to: DateTime<Utc>) -> Result<Vec<(String, CalendarEvent)>> {
        let conn = self.conn.lock();
        let mut stmt = conn.prepare(
            "SELECT id, account_id, external_id, title, start_at, end_at, location, description,
             conference_url, is_all_day, is_online, recurrence_rule FROM events
             WHERE start_at >= ?1 AND start_at <= ?2 ORDER BY start_at",
        )?;
        let rows = stmt.query_map(
            params![from.to_rfc3339(), to.to_rfc3339()],
            |r| {
                let start: String = r.get(4)?;
                let end: String = r.get(5)?;
                Ok((
                    r.get::<_, String>(0)?,
                    CalendarEvent {
                        account_id: r.get(1)?,
                        external_id: r.get(2)?,
                        title: r.get(3)?,
                        start_at: DateTime::parse_from_rfc3339(&start)
                            .map(|d| d.with_timezone(&Utc))
                            .unwrap_or_else(|_| Utc::now()),
                        end_at: DateTime::parse_from_rfc3339(&end)
                            .map(|d| d.with_timezone(&Utc))
                            .unwrap_or_else(|_| Utc::now()),
                        location: r.get(6)?,
                        description: r.get(7)?,
                        conference_url: r.get(8)?,
                        is_all_day: r.get::<_, i32>(9)? != 0,
                        is_online: r.get::<_, i32>(10)? != 0,
                        recurrence_rule: r.get(11)?,
                    },
                ))
            },
        )?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn next_upcoming_event(&self) -> Result<Option<(String, CalendarEvent)>> {
        let now = Utc::now();
        let to = now + chrono::Duration::days(30);
        let events = self.events_in_range(now, to)?;
        Ok(events.into_iter().next())
    }

    pub fn mark_fired(&self, event_id: &str, stage: &str) -> Result<()> {
        let conn = self.conn.lock();
        conn.execute(
            "INSERT OR IGNORE INTO fired_alerts (event_id, stage, fired_at) VALUES (?1, ?2, ?3)",
            params![event_id, stage, Utc::now().to_rfc3339()],
        )?;
        Ok(())
    }

    pub fn was_fired(&self, event_id: &str, stage: &str) -> Result<bool> {
        let conn = self.conn.lock();
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM fired_alerts WHERE event_id = ?1 AND stage = ?2",
            params![event_id, stage],
            |r| r.get(0),
        )?;
        Ok(count > 0)
    }

    pub fn clear_fired_for_event(&self, event_id: &str) -> Result<()> {
        let conn = self.conn.lock();
        conn.execute(
            "DELETE FROM fired_alerts WHERE event_id = ?1",
            params![event_id],
        )?;
        Ok(())
    }

    pub fn set_sync_token(&self, account_id: &str, token: Option<&str>) -> Result<()> {
        let conn = self.conn.lock();
        conn.execute(
            "UPDATE accounts SET sync_token = ?1, updated_at = ?2 WHERE id = ?3",
            params![token, Utc::now().to_rfc3339(), account_id],
        )?;
        Ok(())
    }

    pub fn set_delta_link(&self, account_id: &str, link: Option<&str>) -> Result<()> {
        let conn = self.conn.lock();
        conn.execute(
            "UPDATE accounts SET delta_link = ?1, updated_at = ?2 WHERE id = ?3",
            params![link, Utc::now().to_rfc3339(), account_id],
        )?;
        Ok(())
    }

    pub fn get_account_sync(&self, account_id: &str) -> Result<(Option<String>, Option<String>)> {
        let conn = self.conn.lock();
        conn.query_row(
            "SELECT sync_token, delta_link FROM accounts WHERE id = ?1",
            params![account_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .context("account not found")
    }

    pub fn seed_demo_events(&self) -> Result<usize> {
        let account_id = self.upsert_account("mock", Some("demo@purrcall.local"), Some("Demo"))?;
        let now = Utc::now();
        let demos = [
            ("Team standup", 10),
            ("Design review", 15),
            ("Client call", 20),
        ];
        for (title, mins) in demos {
            let start = now + chrono::Duration::minutes(mins);
            let event = CalendarEvent {
                account_id: account_id.clone(),
                external_id: format!("demo-{}", mins),
                title: title.into(),
                start_at: start,
                end_at: start + chrono::Duration::minutes(30),
                location: None,
                description: Some(format!("Join: https://meet.google.com/demo-{}", mins)),
                conference_url: Some(format!("https://meet.google.com/demo-{}", mins)),
                is_all_day: false,
                is_online: true,
                recurrence_rule: None,
            };
            self.upsert_event(&event)?;
        }
        Ok(demos.len())
    }
}

pub fn db_path() -> PathBuf {
    let base = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("PurrCall").join("purrcall.db")
}
