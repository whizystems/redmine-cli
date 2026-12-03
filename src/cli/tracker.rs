//! Tracker commands.

use clap::Subcommand;

use crate::client::RedmineClient;
use crate::error::Result;
use crate::models::TrackerList;

#[derive(Debug, Subcommand)]
pub enum TrackerCommand {
    /// List trackers (id, name, default status).
    List,
}

/// Execute tracker list command.
pub async fn list(client: &RedmineClient) -> Result<TrackerList> {
    client.list_trackers().await
}
