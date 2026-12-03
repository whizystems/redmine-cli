//! CLI command definitions.

pub mod issue;
pub mod ping;
pub mod priority;
pub mod profile;
pub mod project;
pub mod query;
pub mod status;
pub mod time;
pub mod tracker;
pub mod user;
pub mod version;

use crate::error::{AppError, Result};
use crate::output::OutputFormat;
use clap::{Parser, Subcommand};

/// Parse custom field arguments in format "id=value".
pub fn parse_custom_fields(args: &[String]) -> Result<Vec<(u32, String)>> {
    let mut result = Vec::new();
    for arg in args {
        let parts: Vec<&str> = arg.splitn(2, '=').collect();
        if parts.len() != 2 {
            return Err(AppError::validation_with_hint(
                format!("Invalid custom field format: '{}'", arg),
                "Use format: --cf 5=value",
            ));
        }
        let id: u32 = parts[0].parse().map_err(|_| {
            AppError::validation_with_hint(
                format!("Invalid custom field ID: '{}'", parts[0]),
                "Custom field ID must be a number, e.g., --cf 5=value",
            )
        })?;
        result.push((id, parts[1].to_string()));
    }
    Ok(result)
}

/// Agent-first Redmine CLI with markdown-first output.
#[derive(Debug, Parser)]
#[command(name = "rdm", version, about, long_about = None)]
pub struct Cli {
    /// Output format (markdown or json).
    #[arg(
        long,
        short = 'f',
        value_enum,
        default_value = "markdown",
        global = true
    )]
    pub format: OutputFormat,

    /// Redmine server URL (overrides --profile, REDMINE_URL and the active profile).
    // No clap `env`: the loader reads REDMINE_URL itself so that --profile
    // can rank above the env var but below this flag.
    #[arg(long, global = true)]
    pub url: Option<String>,

    /// Redmine API key (overrides --profile, REDMINE_API_KEY and the active profile).
    #[arg(long, global = true)]
    pub api_key: Option<String>,

    /// Use this profile for this command only, without changing the active profile.
    #[arg(long, env = "REDMINE_PROFILE", global = true)]
    pub profile: Option<String>,

    /// Enable debug output to stderr.
    #[arg(long, global = true)]
    pub debug: bool,

    /// Print request without executing.
    #[arg(long, global = true)]
    pub dry_run: bool,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Check connection and authentication.
    Ping,

    /// Show current user information.
    Me,

    /// Manage configuration profiles.
    #[command(subcommand)]
    Profile(profile::ProfileCommand),

    /// Show current configuration.
    Config(profile::ConfigShow),

    /// Project commands.
    #[command(subcommand)]
    Project(project::ProjectCommand),

    /// Issue commands.
    #[command(subcommand)]
    Issue(Box<issue::IssueCommand>),

    /// Saved query commands.
    #[command(subcommand)]
    Query(query::QueryCommand),

    /// Time entry commands.
    #[command(subcommand)]
    Time(time::TimeCommand),

    /// Issue status commands (names and closed flags for status IDs).
    #[command(subcommand)]
    Status(status::StatusCommand),

    /// Tracker commands.
    #[command(subcommand)]
    Tracker(tracker::TrackerCommand),

    /// Issue priority commands.
    #[command(subcommand)]
    Priority(priority::PriorityCommand),

    /// User commands.
    #[command(subcommand)]
    User(user::UserCommand),

    /// Version (target version / milestone) commands.
    #[command(subcommand)]
    Version(version::VersionCommand),

    /// Run as an MCP (Model Context Protocol) server over stdio.
    ///
    /// Exposes rdm commands as tools for MCP clients (Claude Desktop/Cowork,
    /// Claude Code, ...). Credentials come from --url/--api-key, --profile,
    /// env, or the active profile, same as the CLI.
    Mcp,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_flag_parses_before_and_after_subcommand() {
        let cli = Cli::try_parse_from(["rdm", "--profile", "other", "ping"]).unwrap();
        assert_eq!(cli.profile.as_deref(), Some("other"));

        let cli = Cli::try_parse_from(["rdm", "issue", "list", "--profile", "other"]).unwrap();
        assert_eq!(cli.profile.as_deref(), Some("other"));
    }

    /// The only test touching REDMINE_PROFILE, so no cross-test env races.
    #[test]
    fn profile_env_and_flag_precedence() {
        std::env::set_var("REDMINE_PROFILE", "from_env");
        let from_env = Cli::try_parse_from(["rdm", "ping"]);
        let from_flag = Cli::try_parse_from(["rdm", "--profile", "from_flag", "ping"]);
        std::env::remove_var("REDMINE_PROFILE");

        assert_eq!(from_env.unwrap().profile.as_deref(), Some("from_env"));
        assert_eq!(from_flag.unwrap().profile.as_deref(), Some("from_flag"));
    }

    /// REDMINE_URL / REDMINE_API_KEY must be resolved by the loader (below
    /// --profile), not by clap, or they would masquerade as explicit flags.
    #[test]
    fn url_and_api_key_flags_do_not_read_env() {
        use clap::CommandFactory;
        let cmd = Cli::command();
        for id in ["url", "api_key"] {
            let arg = cmd.get_arguments().find(|a| a.get_id() == id).unwrap();
            assert_eq!(arg.get_env(), None, "--{id} must not have a clap env");
        }
    }
}
