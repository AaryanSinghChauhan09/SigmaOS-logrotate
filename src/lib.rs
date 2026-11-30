//! SigmaOS logrotate for log rotation management.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

/// Errors that can occur in logrotate operations.
#[derive(Debug, Error)]
pub enum LogrotateError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Rule not found: {0}")]
    RuleNotFound(String),
    #[error("Invalid rule: {0}")]
    InvalidRule(String),
}

/// Log rotation frequency.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RotationFrequency {
    Daily,
    Weekly,
    Monthly,
    Yearly,
    Size(u64), // Size in MB
    Custom(String),
}

impl RotationFrequency {
    /// Returns the frequency string.
    pub fn as_str(&self) -> &str {
        match self {
            RotationFrequency::Daily => "daily",
            RotationFrequency::Weekly => "weekly",
            RotationFrequency::Monthly => "monthly",
            RotationFrequency::Yearly => "yearly",
            RotationFrequency::Size(_) => "size",
            RotationFrequency::Custom(s) => s.as_str(),
        }
    }

    /// Parses a frequency from string.
    pub fn from_str(s: &str) -> Self {
        match s {
            "daily" => RotationFrequency::Daily,
            "weekly" => RotationFrequency::Weekly,
            "monthly" => RotationFrequency::Monthly,
            "yearly" => RotationFrequency::Yearly,
            _ => RotationFrequency::Custom(s.to_string()),
        }
    }
}

/// Compression method.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CompressionMethod {
    None,
    Gzip,
    Bzip2,
    Xz,
    Zstd,
    Lz4,
}

/// Log rotation rule.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogRule {
    pub id: String,
    pub path: String,
    pub rotate_count: u32,
    pub size_mb: u32,
    pub frequency: RotationFrequency,
    pub compression: CompressionMethod,
    pub compress_cmd: Option<String>,
    pub uncompress_cmd: Option<String>,
    pub create_mode: Option<u32>,
    pub create_owner: Option<String>,
    pub create_group: Option<String>,
    pub dateext: bool,
    pub dateformat: Option<String>,
    pub postrotate: Option<String>,
    pub prerotate: Option<String>,
    pub lastrotated: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl LogRule {
    /// Creates a new log rotation rule.
    pub fn new(id: String, path: String, rotate_count: u32, size_mb: u32) -> Result<Self, LogrotateError> {
        if path.is_empty() {
            return Err(LogrotateError::InvalidRule("path cannot be empty".into()));
        }
        if rotate_count == 0 {
            return Err(LogrotateError::InvalidRule("rotate_count must be greater than 0".into()));
        }

        let now = Utc::now();
        Ok(Self {
            id,
            path,
            rotate_count,
            size_mb,
            frequency: RotationFrequency::Daily,
            compression: CompressionMethod::Gzip,
            compress_cmd: None,
            uncompress_cmd: None,
            create_mode: None,
            create_owner: None,
            create_group: None,
            dateext: false,
            dateformat: None,
            postrotate: None,
            prerotate: None,
            lastrotated: None,
            created_at: now,
            updated_at: now,
        })
    }

    /// Sets the rotation frequency.
    pub fn set_frequency(&mut self, frequency: RotationFrequency) {
        self.frequency = frequency;
        self.updated_at = Utc::now();
    }

    /// Sets the compression method.
    pub fn set_compression(&mut self, compression: CompressionMethod) {
        self.compression = compression;
        self.updated_at = Utc::now();
    }

    /// Sets the compress command.
    pub fn set_compress_cmd(&mut self, cmd: String) {
        self.compress_cmd = Some(cmd);
        self.updated_at = Utc::now();
    }

    /// Sets the uncompress command.
    pub fn set_uncompress_cmd(&mut self, cmd: String) {
        self.uncompress_cmd = Some(cmd);
        self.updated_at = Utc::now();
    }

    /// Sets the create mode.
    pub fn set_create_mode(&mut self, mode: u32) {
        self.create_mode = Some(mode);
        self.updated_at = Utc::now();
    }

    /// Sets the create owner.
    pub fn set_create_owner(&mut self, owner: String) {
        self.create_owner = Some(owner);
        self.updated_at = Utc::now();
    }

    /// Sets the create group.
    pub fn set_create_group(&mut self, group: String) {
        self.create_group = Some(group);
        self.updated_at = Utc::now();
    }

    /// Enables date extension.
    pub fn enable_dateext(&mut self) {
        self.dateext = true;
        self.updated_at = Utc::now();
    }

    /// Disables date extension.
    pub fn disable_dateext(&mut self) {
        self.dateext = false;
        self.updated_at = Utc::now();
    }

    /// Sets the date format.
    pub fn set_dateformat(&mut self, format: String) {
        self.dateformat = Some(format);
        self.updated_at = Utc::now();
    }

    /// Sets the postrotate command.
    pub fn set_postrotate(&mut self, cmd: String) {
        self.postrotate = Some(cmd);
        self.updated_at = Utc::now();
    }

    /// Sets the prerotate command.
    pub fn set_prerotate(&mut self, cmd: String) {
        self.prerotate = Some(cmd);
        self.updated_at = Utc::now();
    }

    /// Records a rotation.
    pub fn record_rotation(&mut self) {
        self.lastrotated = Some(Utc::now());
        self.updated_at = Utc::now();
    }

    /// Checks if rotation is needed based on frequency.
    pub fn needs_rotation(&self) -> bool {
        if let Some(last) = self.lastrotated {
            let now = Utc::now();
            let duration = now.signed_duration_since(last);
            match self.frequency {
                RotationFrequency::Daily => duration.num_days() >= 1,
                RotationFrequency::Weekly => duration.num_days() >= 7,
                RotationFrequency::Monthly => duration.num_days() >= 30,
                RotationFrequency::Yearly => duration.num_days() >= 365,
                RotationFrequency::Size(_) => false, // Size-based rotation handled separately
                RotationFrequency::Custom(_) => false,
            }
        } else {
            true // Never rotated
        }
    }
}

/// Logrotate configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogrotateConfig {
    pub rules: HashMap<String, LogRule>,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl LogrotateConfig {
    /// Creates a new logrotate configuration.
    pub fn new() -> Self {
        let now = Utc::now();
        Self {
            rules: HashMap::new(),
            enabled: true,
            created_at: now,
            updated_at: now,
        }
    }

    /// Adds a rule to the configuration.
    pub fn add_rule(&mut self, rule: LogRule) -> Result<(), LogrotateError> {
        self.rules.insert(rule.id.clone(), rule);
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Removes a rule from the configuration.
    pub fn remove_rule(&mut self, id: &str) -> Result<bool, LogrotateError> {
        let removed = self.rules.remove(id).is_some();
        if removed {
            self.updated_at = Utc::now();
        }
        Ok(removed)
    }

    /// Gets a rule by ID.
    pub fn get_rule(&self, id: &str) -> Option<&LogRule> {
        self.rules.get(id)
    }

    /// Gets a mutable rule by ID.
    pub fn get_rule_mut(&mut self, id: &str) -> Option<&mut LogRule> {
        self.rules.get_mut(id)
    }

    /// Lists all rules.
    pub fn list_rules(&self) -> Vec<&LogRule> {
        self.rules.values().collect()
    }

    /// Lists rules that need rotation.
    pub fn list_rules_needing_rotation(&self) -> Vec<&LogRule> {
        self.rules.values().filter(|r| r.needs_rotation()).collect()
    }

    /// Enables logrotate.
    pub fn enable(&mut self) {
        self.enabled = true;
        self.updated_at = Utc::now();
    }

    /// Disables logrotate.
    pub fn disable(&mut self) {
        self.enabled = false;
        self.updated_at = Utc::now();
    }
}

impl Default for LogrotateConfig {
    fn default() -> Self {
        Self::new()
    }
}

/// Logrotate manager.
pub struct LogrotateManager {
    pub config: LogrotateConfig,
    pub config_path: PathBuf,
}

impl LogrotateManager {
    /// Creates a new logrotate manager.
    pub fn new(config_path: PathBuf) -> Result<Self, LogrotateError> {
        let config = if config_path.exists() {
            let content = fs::read_to_string(&config_path)?;
            serde_json::from_str(&content)?
        } else {
            LogrotateConfig::new()
        };

        Ok(Self {
            config,
            config_path,
        })
    }

    /// Saves the current configuration.
    pub fn save(&self) -> Result<(), LogrotateError> {
        if let Some(parent) = self.config_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(&self.config)?;
        fs::write(&self.config_path, json)?;
        Ok(())
    }

    /// Adds a rule.
    pub fn add_rule(&mut self, rule: LogRule) -> Result<(), LogrotateError> {
        self.config.add_rule(rule)
    }

    /// Removes a rule.
    pub fn remove_rule(&mut self, id: &str) -> Result<bool, LogrotateError> {
        self.config.remove_rule(id)
    }

    /// Lists all rules.
    pub fn list_rules(&self) -> Vec<&LogRule> {
        self.config.list_rules()
    }

    /// Lists rules that need rotation.
    pub fn list_rules_needing_rotation(&self) -> Vec<&LogRule> {
        self.config.list_rules_needing_rotation()
    }

    /// Rotates a specific rule.
    pub fn rotate_rule(&mut self, id: &str) -> Result<bool, LogrotateError> {
        if let Some(rule) = self.config.get_rule_mut(id) {
            rule.record_rotation();
            self.config.updated_at = Utc::now();
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Rotates all rules that need rotation.
    pub fn rotate_all(&mut self) -> Result<usize, LogrotateError> {
        let mut count = 0;
        for rule in self.config.rules.values_mut() {
            if rule.needs_rotation() {
                rule.record_rotation();
                count += 1;
            }
        }
        if count > 0 {
            self.config.updated_at = Utc::now();
        }
        Ok(count)
    }

    /// Enables logrotate.
    pub fn enable(&mut self) {
        self.config.enable();
    }

    /// Disables logrotate.
    pub fn disable(&mut self) {
        self.config.disable();
    }

    /// Checks if logrotate is enabled.
    pub fn is_enabled(&self) -> bool {
        self.config.enabled
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_rotation_frequency_parsing() {
        assert_eq!(RotationFrequency::from_str("daily"), RotationFrequency::Daily);
        assert_eq!(RotationFrequency::from_str("weekly"), RotationFrequency::Weekly);
        assert_eq!(RotationFrequency::from_str("_custom._freq"), RotationFrequency::Custom("_custom._freq".to_string()));
    }

    #[test]
    fn test_log_rule_creation() {
        let rule = LogRule::new(
            "syslog".to_string(),
            "/var/log/syslog".to_string(),
            7,
            100,
        ).unwrap();
        assert_eq!(rule.id, "syslog");
        assert_eq!(rule.path, "/var/log/syslog");
        assert_eq!(rule.rotate_count, 7);
        assert_eq!(rule.size_mb, 100);
        assert_eq!(rule.frequency, RotationFrequency::Daily);
        assert_eq!(rule.compression, CompressionMethod::Gzip);
    }

    #[test]
    fn test_log_rule_validation() {
        // Empty path should fail
        assert!(LogRule::new(
            "syslog".to_string(),
            "".to_string(),
            7,
            100,
        ).is_err());

        // Zero rotate_count should fail
        assert!(LogRule::new(
            "syslog".to_string(),
            "/var/log/syslog".to_string(),
            0,
            100,
        ).is_err());
    }

    #[test]
    fn test_log_rule_settings() {
        let mut rule = LogRule::new(
            "syslog".to_string(),
            "/var/log/syslog".to_string(),
            7,
            100,
        ).unwrap();

        rule.set_frequency(RotationFrequency::Weekly);
        assert_eq!(rule.frequency, RotationFrequency::Weekly);

        rule.set_compression(CompressionMethod::Xz);
        assert_eq!(rule.compression, CompressionMethod::Xz);

        rule.set_compress_cmd("gzip -9".to_string());
        assert_eq!(rule.compress_cmd, Some("gzip -9".to_string()));

        rule.enable_dateext();
        assert!(rule.dateext);

        rule.set_dateformat("%Y%m%d".to_string());
        assert_eq!(rule.dateformat, Some("%Y%m%d".to_string()));

        rule.set_postrotate("systemctl reload rsyslog".to_string());
        assert_eq!(rule.postrotate, Some("systemctl reload rsyslog".to_string()));
    }

    #[test]
    fn test_log_rule_rotation() {
        let mut rule = LogRule::new(
            "syslog".to_string(),
            "/var/log/syslog".to_string(),
            7,
            100,
        ).unwrap();

        // Initially needs rotation
        assert!(rule.needs_rotation());

        // Record rotation
        rule.record_rotation();
        assert!(!rule.needs_rotation()); // Just rotated, daily frequency
    }

    #[test]
    fn test_logrotate_config_creation() {
        let config = LogrotateConfig::new();
        assert!(config.enabled);
        assert_eq!(config.rules.len(), 0);
    }

    #[test]
    fn test_add_rule() {
        let mut config = LogrotateConfig::new();
        let rule = LogRule::new(
            "syslog".to_string(),
            "/var/log/syslog".to_string(),
            7,
            100,
        ).unwrap();
        config.add_rule(rule).unwrap();

        assert_eq!(config.rules.len(), 1);
        assert!(config.get_rule("syslog").is_some());
    }

    #[test]
    fn test_remove_rule() {
        let mut config = LogrotateConfig::new();
        let rule = LogRule::new(
            "syslog".to_string(),
            "/var/log/syslog".to_string(),
            7,
            100,
        ).unwrap();
        config.add_rule(rule).unwrap();
        assert_eq!(config.rules.len(), 1);

        let removed = config.remove_rule("syslog").unwrap();
        assert!(removed);
        assert_eq!(config.rules.len(), 0);
    }

    #[test]
    fn test_list_rules_needing_rotation() {
        let mut config = LogrotateConfig::new();
        let rule1 = LogRule::new(
            "syslog".to_string(),
            "/var/log/syslog".to_string(),
            7,
            100,
        ).unwrap();
        let mut rule2 = LogRule::new(
            "auth".to_string(),
            "/var/log/auth.log".to_string(),
            7,
            100,
        ).unwrap();
        rule2.record_rotation(); // Just rotated

        config.add_rule(rule1).unwrap();
        config.add_rule(rule2).unwrap();

        let needing = config.list_rules_needing_rotation();
        assert_eq!(needing.len(), 1);
        assert_eq!(needing[0].id, "syslog");
    }

    #[test]
    fn test_logrotate_manager_creation() {
        let temp_dir = tempdir().unwrap();
        let config_path = temp_dir.path().join("logrotate.json");
        let manager = LogrotateManager::new(config_path).unwrap();
        assert_eq!(manager.config.rules.len(), 0);
        assert!(manager.is_enabled());
    }

    #[test]
    fn test_rotate_all() {
        let temp_dir = tempdir().unwrap();
        let config_path = temp_dir.path().join("logrotate.json");
        let mut manager = LogrotateManager::new(config_path).unwrap();

        let rule = LogRule::new(
            "syslog".to_string(),
            "/var/log/syslog".to_string(),
            7,
            100,
        ).unwrap();
        manager.add_rule(rule).unwrap();

        let rotated = manager.rotate_all().unwrap();
        assert_eq!(rotated, 1);
        assert!(manager.config.get_rule("syslog").unwrap().lastrotated.is_some());
    }

    #[test]
    fn test_enable_disable() {
        let temp_dir = tempdir().unwrap();
        let config_path = temp_dir.path().join("logrotate.json");
        let mut manager = LogrotateManager::new(config_path).unwrap();

        manager.disable();
        assert!(!manager.is_enabled());

        manager.enable();
        assert!(manager.is_enabled());
    }
}
