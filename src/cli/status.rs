//! Issue status commands.

use clap::Subcommand;

use crate::client::RedmineClient;
use crate::error::Result;
use crate::models::IssueStatusList;

#[derive(Debug, Subcommand)]
pub enum StatusCommand {
    /// List issue statuses (id, name, is_closed).
    List,
}

/// Execute status list command.
pub async fn list(client: &RedmineClient) -> Result<IssueStatusList> {
    client.list_statuses().await
}
