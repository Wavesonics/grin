//! App settings, usage history, and custom tags stored as JSON files in the
//! user's config directory. No UI dependencies.
//!
//! `usage_history.json` and `custom_tags.json` keep the layout used by
//! the original Smile so existing user data carries over.

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Most recent emojis kept in the usage history.
const MAX_HISTORY_ENTRIES: usize = 30;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageEntry {
    pub count: u32,
    #[serde(rename = "lastUsage")]
    pub last_usage: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomTagsEntry {
    pub tags: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    /// Paste the emoji into the focused app after copying it.
    pub auto_paste: bool,
    /// Use xdotool for auto-paste on X11.
    pub auto_paste_xdotool: bool,
    pub load_hidden_on_startup: bool,
    pub iconify_on_esc: bool,
    /// Skin tone modifier hexcode applied to human emojis; empty for none.
    pub skintone_modifier: String,
    pub check_for_updates: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            auto_paste: true,
            auto_paste_xdotool: true,
            load_hidden_on_startup: false,
            iconify_on_esc: false,
            skintone_modifier: String::new(),
            check_for_updates: true,
        }
    }
}

/// A published release that can be installed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Release {
    pub version: String,
    /// Tarball download URL.
    pub url: String,
    /// Hex digest of the tarball.
    pub sha256: String,
    /// Human-readable release page.
    pub page_url: String,
}

/// What the updater remembers between runs. Times are Unix seconds.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdateState {
    /// Last successful check.
    pub last_check: i64,
    /// Release found by the last successful check.
    pub latest: Option<Release>,
    pub snoozed_version: String,
    pub snoozed_until: i64,
    /// Why installing `latest` failed, if the user has not seen it yet.
    pub install_error: Option<String>,
}

pub struct ConfigManager {
    config_dir: PathBuf,
}

impl ConfigManager {
    /// Use the platform config directory (`~/.config` on Linux).
    pub fn new() -> Result<Self> {
        let config_dir = dirs::config_dir().ok_or("could not determine config directory")?;
        Ok(Self { config_dir })
    }

    pub fn with_config_dir(config_dir: PathBuf) -> Self {
        Self { config_dir }
    }

    pub fn load_settings(&self) -> Result<AppSettings> {
        read_json(&self.config_dir.join("settings.json"))
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<()> {
        write_json(&self.config_dir.join("settings.json"), settings)
    }

    pub fn load_update_state(&self) -> Result<UpdateState> {
        read_json(&self.config_dir.join("grin_update.json"))
    }

    pub fn save_update_state(&self, state: &UpdateState) -> Result<()> {
        write_json(&self.config_dir.join("grin_update.json"), state)
    }

    pub fn load_usage_history(&self) -> Result<HashMap<String, UsageEntry>> {
        read_json(&self.config_dir.join("usage_history.json"))
    }

    pub fn save_usage_history(&self, history: &HashMap<String, UsageEntry>) -> Result<()> {
        write_json(&self.config_dir.join("usage_history.json"), history)
    }

    /// Increment an emoji's use count and keep only the most recent entries.
    pub fn record_usage(&self, hexcode: &str) -> Result<()> {
        let mut history = self.load_usage_history()?;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs() as i64;

        let entry = history.entry(hexcode.to_string()).or_insert(UsageEntry {
            count: 0,
            last_usage: now,
        });
        entry.count += 1;
        entry.last_usage = now;

        if history.len() > MAX_HISTORY_ENTRIES {
            let mut by_age: Vec<_> = history
                .iter()
                .map(|(k, v)| (k.clone(), v.last_usage))
                .collect();
            by_age.sort_by_key(|&(_, last_usage)| last_usage);
            let excess = history.len() - MAX_HISTORY_ENTRIES;
            for (key, _) in by_age.into_iter().take(excess) {
                history.remove(&key);
            }
        }

        self.save_usage_history(&history)
    }

    pub fn load_custom_tags(&self) -> Result<HashMap<String, CustomTagsEntry>> {
        read_json(&self.config_dir.join("custom_tags.json"))
    }

    pub fn save_custom_tags(&self, tags: &HashMap<String, CustomTagsEntry>) -> Result<()> {
        write_json(&self.config_dir.join("custom_tags.json"), tags)
    }

    /// Set the custom tags for an emoji; empty `tags` removes the entry.
    pub fn set_custom_tags(&self, hexcode: &str, tags: &str) -> Result<()> {
        let mut all_tags = self.load_custom_tags()?;

        if tags.is_empty() {
            all_tags.remove(hexcode);
        } else {
            // Stored with a trailing comma, as earlier versions wrote it.
            let mut normalized = tags.to_string();
            if !normalized.ends_with(',') {
                normalized.push(',');
            }
            all_tags.insert(hexcode.to_string(), CustomTagsEntry { tags: normalized });
        }

        self.save_custom_tags(&all_tags)
    }
}

/// Read a JSON file; a missing file yields the default value.
fn read_json<T: DeserializeOwned + Default>(path: &Path) -> Result<T> {
    match fs::read_to_string(path) {
        Ok(content) => Ok(serde_json::from_str(&content)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(e.into()),
    }
}

/// Write a JSON file via a temp file and rename so readers never see a partial write.
fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp_path = path.with_extension("json.tmp");
    fs::write(&tmp_path, serde_json::to_string_pretty(value)?)?;
    fs::rename(tmp_path, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn manager() -> (TempDir, ConfigManager) {
        let dir = TempDir::new().unwrap();
        let config = ConfigManager::with_config_dir(dir.path().to_path_buf());
        (dir, config)
    }

    #[test]
    fn missing_files_load_as_defaults() {
        let (_dir, config) = manager();
        assert!(config.load_usage_history().unwrap().is_empty());
        assert!(config.load_custom_tags().unwrap().is_empty());
        assert!(config.load_settings().unwrap().auto_paste);
    }

    #[test]
    fn settings_roundtrip() {
        let (_dir, config) = manager();
        let settings = AppSettings {
            auto_paste: false,
            skintone_modifier: "1F3FB".into(),
            ..AppSettings::default()
        };
        config.save_settings(&settings).unwrap();

        let loaded = config.load_settings().unwrap();
        assert!(!loaded.auto_paste);
        assert_eq!(loaded.skintone_modifier, "1F3FB");
    }

    #[test]
    fn partial_settings_file_falls_back_to_defaults() {
        let (dir, config) = manager();
        fs::write(
            dir.path().join("settings.json"),
            r#"{"iconify_on_esc": true}"#,
        )
        .unwrap();

        let loaded = config.load_settings().unwrap();
        assert!(loaded.iconify_on_esc);
        assert!(loaded.auto_paste);
        assert!(loaded.check_for_updates);
    }

    #[test]
    fn update_state_roundtrip() {
        let (_dir, config) = manager();
        assert_eq!(config.load_update_state().unwrap(), UpdateState::default());

        let state = UpdateState {
            last_check: 1234567890,
            latest: Some(Release {
                version: "3.2.0".into(),
                url: "https://example.com/grin.tar.gz".into(),
                sha256: "abc".into(),
                page_url: "https://example.com".into(),
            }),
            snoozed_version: "3.2.0".into(),
            snoozed_until: 1234567891,
            install_error: Some("boom".into()),
        };
        config.save_update_state(&state).unwrap();
        assert_eq!(config.load_update_state().unwrap(), state);
    }

    #[test]
    fn usage_history_roundtrip() {
        let (_dir, config) = manager();
        let history = HashMap::from([(
            "1F600".to_string(),
            UsageEntry {
                count: 5,
                last_usage: 1234567890,
            },
        )]);

        config.save_usage_history(&history).unwrap();
        let loaded = config.load_usage_history().unwrap();

        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded["1F600"].count, 5);
        assert_eq!(loaded["1F600"].last_usage, 1234567890);
    }

    #[test]
    fn record_usage_counts_per_emoji() {
        let (_dir, config) = manager();
        config.record_usage("1F600").unwrap();
        config.record_usage("1F600").unwrap();
        config.record_usage("1F603").unwrap();

        let history = config.load_usage_history().unwrap();
        assert_eq!(history.len(), 2);
        assert_eq!(history["1F600"].count, 2);
        assert_eq!(history["1F603"].count, 1);
    }

    #[test]
    fn record_usage_evicts_oldest_beyond_cap() {
        let (_dir, config) = manager();
        let history: HashMap<_, _> = (0..MAX_HISTORY_ENTRIES)
            .map(|i| {
                (
                    format!("E{i}"),
                    UsageEntry {
                        count: 1,
                        last_usage: i as i64,
                    },
                )
            })
            .collect();
        config.save_usage_history(&history).unwrap();

        config.record_usage("NEW").unwrap();

        let loaded = config.load_usage_history().unwrap();
        assert_eq!(loaded.len(), MAX_HISTORY_ENTRIES);
        assert!(loaded.contains_key("NEW"));
        assert!(!loaded.contains_key("E0"));
    }

    #[test]
    fn custom_tags_get_trailing_comma() {
        let (_dir, config) = manager();
        config.set_custom_tags("1F600", "happy,joy").unwrap();

        let tags = config.load_custom_tags().unwrap();
        assert_eq!(tags["1F600"].tags, "happy,joy,");
    }

    #[test]
    fn empty_custom_tags_delete_the_entry() {
        let (_dir, config) = manager();
        config.set_custom_tags("1F600", "happy").unwrap();
        config.set_custom_tags("1F600", "").unwrap();

        assert!(config.load_custom_tags().unwrap().is_empty());
    }
}
