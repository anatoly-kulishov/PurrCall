use crate::db::Database;
use parking_lot::Mutex;
use std::sync::Arc;
use std::time::Instant;

pub struct AppState {
    pub db: Arc<Mutex<Database>>,
    pub last_sync: Mutex<Instant>,
    pub snoozed_until: Mutex<Option<chrono::DateTime<chrono::Utc>>>,
}

impl AppState {
    pub fn new() -> anyhow::Result<Arc<Self>> {
        Ok(Arc::new(Self {
            db: Arc::new(Mutex::new(Database::open()?)),
            last_sync: Mutex::new(Instant::now() - std::time::Duration::from_secs(300)),
            snoozed_until: Mutex::new(None),
        }))
    }
}
