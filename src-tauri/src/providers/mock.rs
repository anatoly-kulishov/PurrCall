use crate::db::Database;
use anyhow::Result;

pub fn seed_mock_provider(db: &Database) -> Result<usize> {
    db.seed_demo_events()
}
