//! Configuration loader with precedence: CLI > Selected profile > Env > Active profile.

use directories::ProjectDirs;
use std::path::PathBuf;

use super::profile::{ProfileStore, TextFormatting};
use crate::error::{AppError, Result};

/// Cross-platform configuration paths.
pub struct ConfigPaths {
    /// Base config directory.
    #[allow(dead_code)]
    pub config_dir: PathBuf,
    /// Path to the config file.
    pub config_file: PathBuf,
    /// Path to the cache directory.
    pub cache_dir: PathBuf,
}

impl ConfigPaths {
    /// Get the configuration paths for this application.
    ///
    /// `RDM_CONFIG_DIR` overrides the platform default; config and cache then
    /// both live under that directory.
    pub fn new() -> Result<Self> {
        if let Some(dir) = std::env::var_os("RDM_CONFIG_DIR").filter(|d| !d.is_empty()) {
            let config_dir = PathBuf::from(dir);
            return Ok(Self {
                config_file: config_dir.join("config.toml"),
                cache_dir: config_dir.join("cache"),
                config_dir,
            });
        }

        let proj_dirs = ProjectDirs::from("", "", "redmine-agent-cli")
            .ok_or_else(|| AppError::config("Could not determine config directory"))?;

        let config_dir = proj_dirs.config_dir().to_path_buf();
        let config_file = config_dir.join("config.toml");
        let cache_dir = proj_dirs.cache_dir().to_path_buf();

        Ok(Self {
            config_dir,
            config_file,
            cache_dir,
        })
    }
}

impl Default for ConfigPaths {
    fn default() -> Self {
        Self::new().unwrap_or_else(|_| Self {
            config_dir: PathBuf::from("."),
            config_file: PathBuf::from("config.toml"),
            cache_dir: PathBuf::from(".cache"),
        })
    }
}

/// Resolved configuration with URL and API key.
#[derive(Debug, Clone)]
pub struct Config {
    /// Redmine server URL.
    pub url: String,
    /// API key for authentication.
    pub api_key: String,
    /// Profile name if loaded from config.
    pub profile_name: Option<String>,
    /// Text formatting of the profile in use, if set.
    pub text_formatting: Option<TextFormatting>,
}

impl Config {
    /// Redact the API key for display.
    pub fn redacted_api_key(&self) -> String {
        if self.api_key.len() <= 8 {
            "****".to_string()
        } else {
            format!(
                "{}...{}",
                &self.api_key[..4],
                &self.api_key[self.api_key.len() - 4..]
            )
        }
    }
}

/// Load configuration.
///
/// Precedence, highest first:
/// 1. CLI flags (`--url`, `--api-key`)
/// 2. Selected profile (`--profile` / `REDMINE_PROFILE`)
/// 3. Environment variables (`REDMINE_URL`, `REDMINE_API_KEY`)
/// 4. Active profile in the config file
///
/// Higher tiers override individual values of lower ones, so `--url` with
/// `--profile work` uses the given URL and the `work` profile's API key.
pub fn load_config(
    cli_url: Option<&str>,
    cli_api_key: Option<&str>,
    cli_profile: Option<&str>,
    paths: &ConfigPaths,
) -> Result<Config> {
    let mut url = cli_url.map(str::to_string);
    let mut api_key = cli_api_key.map(str::to_string);
    let mut profile_name = None;
    let mut text_formatting = None;

    // A selected profile beats env vars: it is a deliberate per-command
    // choice, so an unknown name is an error, never a silent fallthrough.
    if let Some(name) = cli_profile {
        let store = ProfileStore::load(&paths.config_file)?;
        let profile = store.get(name).ok_or_else(|| {
            let available = store.list();
            let hint = if available.is_empty() {
                "No profiles configured. Use `rdm profile add` to create one.".to_string()
            } else {
                format!("Available profiles: {}", available.join(", "))
            };
            AppError::config_with_hint(format!("Profile '{name}' not found"), hint)
        })?;
        // Formatting describes the instance, so only take it with the URL.
        if url.is_none() {
            url = Some(profile.url.clone());
            text_formatting = profile.text_formatting;
        }
        api_key.get_or_insert_with(|| profile.api_key.clone());
        profile_name = Some(profile.name.clone());
    }

    if url.is_none() {
        url = std::env::var("REDMINE_URL").ok();
    }
    if api_key.is_none() {
        api_key = std::env::var("REDMINE_API_KEY").ok();
    }

    if url.is_none() || api_key.is_none() {
        let store = ProfileStore::load(&paths.config_file)?;
        if let Some(profile) = store.get_active() {
            if url.is_none() {
                url = Some(profile.url.clone());
                text_formatting = profile.text_formatting;
            }
            api_key.get_or_insert_with(|| profile.api_key.clone());
            profile_name = Some(profile.name.clone());
        }
    }

    match (url, api_key) {
        (Some(url), Some(api_key)) => Ok(Config {
            url,
            api_key,
            profile_name,
            text_formatting,
        }),
        _ => Err(AppError::config_with_hint(
            "No Redmine credentials configured",
            "Set REDMINE_URL and REDMINE_API_KEY environment variables, or use `rdm profile add` to create a profile.",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use tempfile::tempdir;

    // Mutex to serialize tests that manipulate environment variables
    // Environment variables are process-global, so tests that set/read them
    // must not run in parallel
    static ENV_MUTEX: Mutex<()> = Mutex::new(());

    fn test_paths(dir: &std::path::Path) -> ConfigPaths {
        ConfigPaths {
            config_dir: dir.to_path_buf(),
            config_file: dir.join("config.toml"),
            cache_dir: dir.join("cache"),
        }
    }

    #[test]
    fn test_cli_flags_highest_precedence() {
        let _lock = ENV_MUTEX.lock().unwrap();
        let dir = tempdir().unwrap();
        let paths = test_paths(dir.path());

        // Clear any existing env vars first
        std::env::remove_var("REDMINE_URL");
        std::env::remove_var("REDMINE_API_KEY");

        // Set env vars
        std::env::set_var("REDMINE_URL", "https://env.example.com");
        std::env::set_var("REDMINE_API_KEY", "env_key");

        // CLI should override
        let config = load_config(
            Some("https://cli.example.com"),
            Some("cli_key"),
            None,
            &paths,
        )
        .unwrap();

        assert_eq!(config.url, "https://cli.example.com");
        assert_eq!(config.api_key, "cli_key");

        // Cleanup
        std::env::remove_var("REDMINE_URL");
        std::env::remove_var("REDMINE_API_KEY");
    }

    #[test]
    fn test_env_vars_over_config_file() {
        let _lock = ENV_MUTEX.lock().unwrap();
        let dir = tempdir().unwrap();
        let paths = test_paths(dir.path());

        // Clear any existing env vars first
        std::env::remove_var("REDMINE_URL");
        std::env::remove_var("REDMINE_API_KEY");

        // Create config file
        let mut store = ProfileStore::default();
        store.add(super::super::profile::Profile::new(
            "test",
            "https://file.example.com",
            "file_key",
        ));
        store.save(&paths.config_file).unwrap();

        // Set env vars
        std::env::set_var("REDMINE_URL", "https://env.example.com");
        std::env::set_var("REDMINE_API_KEY", "env_key");

        let config = load_config(None, None, None, &paths).unwrap();

        assert_eq!(config.url, "https://env.example.com");
        assert_eq!(config.api_key, "env_key");

        // Cleanup
        std::env::remove_var("REDMINE_URL");
        std::env::remove_var("REDMINE_API_KEY");
    }

    #[test]
    fn test_config_file_fallback() {
        let _lock = ENV_MUTEX.lock().unwrap();
        let dir = tempdir().unwrap();
        let paths = test_paths(dir.path());

        // Make sure env vars are not set
        std::env::remove_var("REDMINE_URL");
        std::env::remove_var("REDMINE_API_KEY");

        // Create config file
        let mut store = ProfileStore::default();
        store.add(super::super::profile::Profile::new(
            "test",
            "https://file.example.com",
            "file_key",
        ));
        store.save(&paths.config_file).unwrap();

        let config = load_config(None, None, None, &paths).unwrap();

        assert_eq!(config.url, "https://file.example.com");
        assert_eq!(config.api_key, "file_key");
        assert_eq!(config.profile_name, Some("test".to_string()));
    }

    #[test]
    fn test_no_config_error() {
        let _lock = ENV_MUTEX.lock().unwrap();
        let dir = tempdir().unwrap();
        let paths = test_paths(dir.path());

        // Make sure env vars are not set
        std::env::remove_var("REDMINE_URL");
        std::env::remove_var("REDMINE_API_KEY");

        let result = load_config(None, None, None, &paths);
        assert!(result.is_err());
    }

    /// Two profiles; "work" is active (added first).
    fn two_profiles(paths: &ConfigPaths) {
        let mut store = ProfileStore::default();
        store.add(super::super::profile::Profile::new(
            "work",
            "https://work.example.com",
            "work_key",
        ));
        store.add(super::super::profile::Profile::new(
            "other",
            "https://other.example.com",
            "other_key",
        ));
        store.save(&paths.config_file).unwrap();
    }

    #[test]
    fn test_selected_profile_over_active_and_env() {
        let _lock = ENV_MUTEX.lock().unwrap();
        let dir = tempdir().unwrap();
        let paths = test_paths(dir.path());
        two_profiles(&paths);

        std::env::set_var("REDMINE_URL", "https://env.example.com");
        std::env::set_var("REDMINE_API_KEY", "env_key");

        let config = load_config(None, None, Some("other"), &paths).unwrap();

        std::env::remove_var("REDMINE_URL");
        std::env::remove_var("REDMINE_API_KEY");

        assert_eq!(config.url, "https://other.example.com");
        assert_eq!(config.api_key, "other_key");
        assert_eq!(config.profile_name, Some("other".to_string()));

        // Active profile is unchanged on disk.
        let store = ProfileStore::load(&paths.config_file).unwrap();
        assert_eq!(store.active, Some("work".to_string()));
    }

    #[test]
    fn test_cli_flag_overrides_selected_profile_value() {
        let _lock = ENV_MUTEX.lock().unwrap();
        let dir = tempdir().unwrap();
        let paths = test_paths(dir.path());
        two_profiles(&paths);
        std::env::remove_var("REDMINE_URL");
        std::env::remove_var("REDMINE_API_KEY");

        let config =
            load_config(Some("https://cli.example.com"), None, Some("other"), &paths).unwrap();

        assert_eq!(config.url, "https://cli.example.com");
        assert_eq!(config.api_key, "other_key");
    }

    #[test]
    fn test_text_formatting_follows_profile_url() {
        use super::super::profile::Profile;
        let _lock = ENV_MUTEX.lock().unwrap();
        let dir = tempdir().unwrap();
        let paths = test_paths(dir.path());
        let mut store = ProfileStore::default();
        store.add(
            Profile::new("work", "https://work.example.com", "work_key")
                .with_text_formatting(Some(TextFormatting::Textile)),
        );
        store.save(&paths.config_file).unwrap();
        std::env::remove_var("REDMINE_URL");
        std::env::remove_var("REDMINE_API_KEY");

        // Profile URL used (selected and active): formatting applies.
        let selected = load_config(None, None, Some("work"), &paths).unwrap();
        assert_eq!(selected.text_formatting, Some(TextFormatting::Textile));
        let active = load_config(None, None, None, &paths).unwrap();
        assert_eq!(active.text_formatting, Some(TextFormatting::Textile));

        // URL from elsewhere, only the key from the profile: unknown instance.
        let cli_url =
            load_config(Some("https://cli.example.com"), None, Some("work"), &paths).unwrap();
        assert_eq!(cli_url.text_formatting, None);

        std::env::set_var("REDMINE_URL", "https://env.example.com");
        let env_url = load_config(None, None, None, &paths);
        std::env::remove_var("REDMINE_URL");
        let env_url = env_url.unwrap();
        assert_eq!(env_url.api_key, "work_key");
        assert_eq!(env_url.text_formatting, None);
    }

    #[test]
    fn test_unknown_profile_errors() {
        let _lock = ENV_MUTEX.lock().unwrap();
        let dir = tempdir().unwrap();
        let paths = test_paths(dir.path());
        two_profiles(&paths);

        // Even with full env credentials, a bad profile name must not fall through.
        std::env::set_var("REDMINE_URL", "https://env.example.com");
        std::env::set_var("REDMINE_API_KEY", "env_key");

        let result = load_config(None, None, Some("nope"), &paths);

        std::env::remove_var("REDMINE_URL");
        std::env::remove_var("REDMINE_API_KEY");

        let err = result.unwrap_err().to_string();
        assert!(err.contains("Profile 'nope' not found"), "{err}");
    }
}
