//! Profile management commands.

use std::io::{BufRead, IsTerminal};

use clap::{Args, Subcommand};
use serde::Serialize;

use crate::config::{Config, ConfigPaths, Profile, ProfileStore, TextFormatting};
use crate::error::{AppError, Result};
use crate::output::{markdown::markdown_table, MarkdownOutput, Meta};

#[derive(Debug, Subcommand)]
pub enum ProfileCommand {
    /// Add a new profile (replaces an existing one with the same name).
    Add(ProfileAdd),
    /// Change settings of an existing profile.
    Set(ProfileSet),
    /// Set the active profile.
    Use(ProfileUse),
    /// List all profiles.
    List,
    /// Delete a profile.
    Delete(ProfileDelete),
}

#[derive(Debug, Args)]
pub struct ProfileAdd {
    /// Profile name.
    #[arg(long)]
    pub name: String,
    /// Redmine server URL.
    #[arg(long)]
    pub url: String,
    /// API key. Avoid passing it here: command-line arguments end up in shell
    /// history and the process list. Omit it to be prompted (hidden input), or
    /// use REDMINE_API_KEY or --api-key-stdin.
    #[arg(long, env = "REDMINE_API_KEY", hide_env_values = true)]
    pub api_key: Option<String>,
    /// Read the API key from the first line of stdin (takes precedence over
    /// --api-key and REDMINE_API_KEY).
    #[arg(long)]
    pub api_key_stdin: bool,
    /// The instance's text formatting setting (Administration > Settings >
    /// General), shown by `rdm config` so callers know which markup to write
    /// in descriptions and notes. Redmine's API does not expose it.
    #[arg(long, value_enum)]
    pub text_formatting: Option<TextFormatting>,
}

#[derive(Debug, Args)]
#[command(group(clap::ArgGroup::new("change").required(true).args(["text_formatting", "unset_text_formatting"])))]
pub struct ProfileSet {
    /// Profile name.
    #[arg(long)]
    pub name: String,
    /// The instance's text formatting setting.
    #[arg(long, value_enum)]
    pub text_formatting: Option<TextFormatting>,
    /// Remove the stored text formatting.
    #[arg(long)]
    pub unset_text_formatting: bool,
}

#[derive(Debug, Args)]
pub struct ProfileUse {
    /// Profile name to activate.
    pub name: String,
}

#[derive(Debug, Args)]
pub struct ProfileDelete {
    /// Profile name to delete.
    #[arg(long)]
    pub name: String,
}

#[derive(Debug, Args)]
pub struct ConfigShow {}

/// Result of profile add command.
#[derive(Debug, Clone, Serialize)]
pub struct ProfileAdded {
    pub name: String,
    pub url: String,
    pub is_active: bool,
    pub text_formatting: Option<TextFormatting>,
}

impl MarkdownOutput for ProfileAdded {
    fn to_markdown(&self, _meta: &Meta) -> String {
        let mut output = String::new();
        output.push_str("## Profile Added\n\n");
        output.push_str(&format!("- **Name**: {}\n", self.name));
        output.push_str(&format!("- **URL**: {}\n", self.url));
        if let Some(tf) = self.text_formatting {
            output.push_str(&format!("- **Text Formatting**: {}\n", tf));
        }
        if self.is_active {
            output.push_str("- **Status**: Active\n");
        }
        output.push_str("\n*Use `rdm ping` to test the connection*\n");
        output
    }
}

/// Result of profile set command.
#[derive(Debug, Clone, Serialize)]
pub struct ProfileUpdated {
    pub name: String,
    pub text_formatting: Option<TextFormatting>,
}

impl MarkdownOutput for ProfileUpdated {
    fn to_markdown(&self, _meta: &Meta) -> String {
        format!(
            "## Profile Updated\n\n- **Name**: {}\n- **Text Formatting**: {}\n",
            self.name,
            text_formatting_label(self.text_formatting)
        )
    }
}

fn text_formatting_label(tf: Option<TextFormatting>) -> &'static str {
    tf.map_or("not set", TextFormatting::as_str)
}

/// Result of profile use command.
#[derive(Debug, Clone, Serialize)]
pub struct ProfileActivated {
    pub name: String,
}

impl MarkdownOutput for ProfileActivated {
    fn to_markdown(&self, _meta: &Meta) -> String {
        format!(
            "## Profile Activated\n\nNow using profile: **{}**\n",
            self.name
        )
    }
}

/// Result of profile list command.
#[derive(Debug, Clone, Serialize)]
pub struct ProfileList {
    pub profiles: Vec<ProfileInfo>,
    pub active: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProfileInfo {
    pub name: String,
    pub url: String,
    pub is_active: bool,
    pub text_formatting: Option<TextFormatting>,
}

impl MarkdownOutput for ProfileList {
    fn to_markdown(&self, _meta: &Meta) -> String {
        let mut output = String::new();
        output.push_str("## Profiles\n\n");

        if self.profiles.is_empty() {
            output.push_str("*No profiles configured*\n\n");
            output.push_str("Use `rdm profile add --name <name> --url <url>` to add a profile (you will be prompted for the API key).\n");
            return output;
        }

        let headers = &["Name", "URL", "Text Formatting", "Active"];
        let rows: Vec<Vec<String>> = self
            .profiles
            .iter()
            .map(|p| {
                vec![
                    p.name.clone(),
                    p.url.clone(),
                    p.text_formatting
                        .map_or("-", TextFormatting::as_str)
                        .to_string(),
                    if p.is_active { "Yes" } else { "-" }.to_string(),
                ]
            })
            .collect();

        output.push_str(&markdown_table(headers, rows));
        output
    }
}

/// Result of profile delete command.
#[derive(Debug, Clone, Serialize)]
pub struct ProfileDeleted {
    pub name: String,
}

impl MarkdownOutput for ProfileDeleted {
    fn to_markdown(&self, _meta: &Meta) -> String {
        format!(
            "## Profile Deleted\n\nProfile **{}** has been removed.\n",
            self.name
        )
    }
}

/// Result of config show command.
#[derive(Debug, Clone, Serialize)]
pub struct ConfigInfo {
    pub url: String,
    pub api_key_redacted: String,
    pub source: String,
    pub profile_name: Option<String>,
    /// From the profile in use; `null` when unset or no profile is used.
    pub text_formatting: Option<TextFormatting>,
}

impl MarkdownOutput for ConfigInfo {
    fn to_markdown(&self, _meta: &Meta) -> String {
        let mut output = String::new();
        output.push_str("## Current Configuration\n\n");
        output.push_str(&format!("- **URL**: {}\n", self.url));
        output.push_str(&format!("- **API Key**: {}\n", self.api_key_redacted));
        output.push_str(&format!("- **Source**: {}\n", self.source));
        if let Some(name) = &self.profile_name {
            output.push_str(&format!("- **Profile**: {}\n", name));
        }
        output.push_str(&format!(
            "- **Text Formatting**: {}\n",
            text_formatting_label(self.text_formatting)
        ));
        output
    }
}

/// Execute profile add command.
///
/// `global_api_key` is the top-level `rdm --api-key` value, which clap keeps
/// separate from the subcommand's own `--api-key`.
pub fn add_profile(
    args: &ProfileAdd,
    global_api_key: Option<&str>,
    paths: &ConfigPaths,
) -> Result<ProfileAdded> {
    let stdin = std::io::stdin();
    let api_key = resolve_api_key(
        args,
        global_api_key,
        stdin.lock(),
        stdin.is_terminal(),
        || rpassword::prompt_password("Redmine API key: "),
    )?;
    let mut store = ProfileStore::load(&paths.config_file)?;
    let is_first = store.profiles.is_empty();

    store.add(
        Profile::new(&args.name, &args.url, &api_key).with_text_formatting(args.text_formatting),
    );
    store.save(&paths.config_file)?;

    Ok(ProfileAdded {
        name: args.name.clone(),
        url: args.url.clone(),
        is_active: is_first,
        text_formatting: args.text_formatting,
    })
}

/// Execute profile set command.
pub fn set_profile(args: &ProfileSet, paths: &ConfigPaths) -> Result<ProfileUpdated> {
    let mut store = ProfileStore::load(&paths.config_file)?;
    let profile = store.get_mut(&args.name)?;
    // The arg group guarantees exactly one of the two is given.
    profile.text_formatting = args.text_formatting;
    store.save(&paths.config_file)?;

    Ok(ProfileUpdated {
        name: args.name.clone(),
        text_formatting: args.text_formatting,
    })
}

/// Resolve the API key for `profile add`: `--api-key-stdin`, then `--api-key` /
/// `REDMINE_API_KEY` (subcommand or global position), then `prompt` when
/// stdin is a terminal.
fn resolve_api_key(
    args: &ProfileAdd,
    global_api_key: Option<&str>,
    stdin: impl BufRead,
    stdin_is_terminal: bool,
    prompt: impl FnOnce() -> std::io::Result<String>,
) -> Result<String> {
    let key = if args.api_key_stdin {
        read_first_line(stdin)?
    } else if let Some(key) = args.api_key.as_deref().or(global_api_key) {
        key.to_string()
    } else if stdin_is_terminal {
        prompt().map_err(|e| AppError::validation(format!("Failed to read API key: {e}")))?
    } else {
        return Err(AppError::validation_with_hint(
            "No API key provided",
            "Run in a terminal to be prompted, set REDMINE_API_KEY, or pipe it with --api-key-stdin",
        ));
    };
    normalize_api_key(&key)
}

fn read_first_line(mut reader: impl BufRead) -> Result<String> {
    let mut line = String::new();
    reader
        .read_line(&mut line)
        .map_err(|e| AppError::validation(format!("Failed to read API key from stdin: {e}")))?;
    Ok(line)
}

fn normalize_api_key(key: &str) -> Result<String> {
    let key = key.trim();
    if key.is_empty() {
        return Err(AppError::validation("API key must not be empty"));
    }
    Ok(key.to_string())
}

/// Execute profile use command.
pub fn use_profile(args: &ProfileUse, paths: &ConfigPaths) -> Result<ProfileActivated> {
    let mut store = ProfileStore::load(&paths.config_file)?;
    store.set_active(&args.name)?;
    store.save(&paths.config_file)?;

    Ok(ProfileActivated {
        name: args.name.clone(),
    })
}

/// Execute profile list command.
pub fn list_profiles(paths: &ConfigPaths) -> Result<ProfileList> {
    let store = ProfileStore::load(&paths.config_file)?;

    let profiles = store
        .profiles
        .values()
        .map(|p| ProfileInfo {
            name: p.name.clone(),
            url: p.url.clone(),
            is_active: store.active.as_ref() == Some(&p.name),
            text_formatting: p.text_formatting,
        })
        .collect();

    Ok(ProfileList {
        profiles,
        active: store.active.clone(),
    })
}

/// Execute profile delete command.
pub fn delete_profile(args: &ProfileDelete, paths: &ConfigPaths) -> Result<ProfileDeleted> {
    let mut store = ProfileStore::load(&paths.config_file)?;
    store.delete(&args.name)?;
    store.save(&paths.config_file)?;

    Ok(ProfileDeleted {
        name: args.name.clone(),
    })
}

/// Execute config show command.
pub fn show_config(config: &Config) -> ConfigInfo {
    let source = if config.profile_name.is_some() {
        "config file"
    } else if std::env::var("REDMINE_URL").is_ok() {
        "environment variables"
    } else {
        "CLI flags"
    };

    ConfigInfo {
        url: config.url.clone(),
        api_key_redacted: config.redacted_api_key(),
        source: source.to_string(),
        profile_name: config.profile_name.clone(),
        text_formatting: config.text_formatting,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_first_line_takes_only_first_line() {
        let line = read_first_line("key123\nignored\n".as_bytes()).unwrap();
        assert_eq!(normalize_api_key(&line).unwrap(), "key123");
    }

    #[test]
    fn normalize_trims_crlf_and_whitespace() {
        assert_eq!(normalize_api_key("  abc\r\n").unwrap(), "abc");
    }

    fn add_args(api_key: Option<&str>, api_key_stdin: bool) -> ProfileAdd {
        ProfileAdd {
            name: "work".into(),
            url: "https://redmine.example.com".into(),
            api_key: api_key.map(Into::into),
            api_key_stdin,
            text_formatting: None,
        }
    }

    #[derive(clap::Parser)]
    struct TestCli {
        #[command(subcommand)]
        cmd: ProfileCommand,
    }

    fn parse(args: &[&str]) -> std::result::Result<ProfileCommand, clap::Error> {
        use clap::Parser;
        TestCli::try_parse_from(std::iter::once("profile").chain(args.iter().copied()))
            .map(|c| c.cmd)
    }

    #[test]
    fn add_parses_text_formatting() {
        let cmd = parse(&[
            "add",
            "--name",
            "w",
            "--url",
            "u",
            "--api-key",
            "k",
            "--text-formatting",
            "common_mark",
        ])
        .unwrap();
        let ProfileCommand::Add(a) = cmd else {
            panic!()
        };
        assert_eq!(a.text_formatting, Some(TextFormatting::CommonMark));
    }

    #[test]
    fn text_formatting_rejects_unknown_value() {
        let err = parse(&["set", "--name", "w", "--text-formatting", "html"]).unwrap_err();
        assert_eq!(err.kind(), clap::error::ErrorKind::InvalidValue);
    }

    #[test]
    fn set_requires_exactly_one_change() {
        assert!(parse(&["set", "--name", "w"]).is_err());
        assert!(parse(&[
            "set",
            "--name",
            "w",
            "--text-formatting",
            "textile",
            "--unset-text-formatting",
        ])
        .is_err());
        assert!(parse(&["set", "--name", "w", "--unset-text-formatting"]).is_ok());
    }

    #[test]
    fn set_profile_updates_and_unsets() {
        let dir = tempfile::tempdir().unwrap();
        let paths = ConfigPaths {
            config_dir: dir.path().to_path_buf(),
            config_file: dir.path().join("config.toml"),
            cache_dir: dir.path().join("cache"),
        };
        let mut store = ProfileStore::default();
        store.add(Profile::new("w", "https://w.example.com", "k"));
        store.save(&paths.config_file).unwrap();

        let set = |tf, unset| ProfileSet {
            name: "w".into(),
            text_formatting: tf,
            unset_text_formatting: unset,
        };
        set_profile(&set(Some(TextFormatting::Textile), false), &paths).unwrap();
        let loaded = ProfileStore::load(&paths.config_file).unwrap();
        assert_eq!(
            loaded.get("w").unwrap().text_formatting,
            Some(TextFormatting::Textile)
        );
        assert_eq!(loaded.get("w").unwrap().api_key, "k");

        set_profile(&set(None, true), &paths).unwrap();
        let loaded = ProfileStore::load(&paths.config_file).unwrap();
        assert_eq!(loaded.get("w").unwrap().text_formatting, None);

        let missing = ProfileSet {
            name: "nope".into(),
            ..set(None, true)
        };
        assert!(set_profile(&missing, &paths).is_err());
    }

    fn no_prompt() -> std::io::Result<String> {
        panic!("prompt must not be called")
    }

    #[test]
    fn resolve_prompts_on_terminal_when_no_key_given() {
        let key = resolve_api_key(&add_args(None, false), None, "".as_bytes(), true, || {
            Ok("prompted-key\n".into())
        })
        .unwrap();
        assert_eq!(key, "prompted-key");
    }

    #[test]
    fn resolve_reports_prompt_failure() {
        let err = resolve_api_key(&add_args(None, false), None, "".as_bytes(), true, || {
            Err(std::io::Error::other("no tty"))
        })
        .unwrap_err();
        assert!(err.to_string().contains("Failed to read API key"));
    }

    #[test]
    fn resolve_rejects_empty_prompt_input() {
        let res = resolve_api_key(&add_args(None, false), None, "".as_bytes(), true, || {
            Ok("\n".into())
        });
        assert!(res.is_err());
    }

    #[test]
    fn resolve_uses_global_api_key() {
        let key = resolve_api_key(
            &add_args(None, false),
            Some("global-key"),
            "".as_bytes(),
            true,
            no_prompt,
        )
        .unwrap();
        assert_eq!(key, "global-key");
    }

    #[test]
    fn resolve_prefers_subcommand_key_over_global() {
        let key = resolve_api_key(
            &add_args(Some("sub-key"), false),
            Some("global-key"),
            "".as_bytes(),
            true,
            no_prompt,
        )
        .unwrap();
        assert_eq!(key, "sub-key");
    }

    #[test]
    fn resolve_stdin_takes_precedence() {
        let key = resolve_api_key(
            &add_args(Some("sub-key"), true),
            Some("global-key"),
            "stdin-key\n".as_bytes(),
            true,
            no_prompt,
        )
        .unwrap();
        assert_eq!(key, "stdin-key");
    }

    #[test]
    fn resolve_without_key_or_terminal_fails() {
        let err = resolve_api_key(
            &add_args(None, false),
            None,
            "".as_bytes(),
            false,
            no_prompt,
        )
        .unwrap_err();
        assert!(err.to_string().contains("No API key provided"));
    }

    #[test]
    fn normalize_rejects_empty() {
        assert!(normalize_api_key(" \n").is_err());
        assert!(normalize_api_key("").is_err());
    }
}
