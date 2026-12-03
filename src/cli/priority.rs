//! Issue priority commands.

use clap::Subcommand;

use crate::client::RedmineClient;
use crate::error::Result;
use crate::models::IssuePriorityList;

#[derive(Debug, Subcommand)]
pub enum PriorityCommand {
    /// List issue priorities (id, name, is_default).
    List,
}

/// Execute priority list command.
pub async fn list(client: &RedmineClient) -> Result<IssuePriorityList> {
    client.list_priorities().await
}
