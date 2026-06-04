pub mod eventkit;
mod google;
mod microsoft;
mod mock;

pub use google::sync_google_account;
pub use microsoft::sync_microsoft_account;
pub use mock::seed_mock_provider;

use crate::db::Database;
use anyhow::Result;

pub trait CalendarProvider {
    fn provider_id(&self) -> &'static str;
    fn sync(&self, db: &Database, account_id: &str) -> Result<usize>;
}
