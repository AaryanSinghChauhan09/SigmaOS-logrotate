//! SigmaOS logrotate.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug)]
pub enum LogrotateError { InvalidRule(String), }
impl fmt::Display for LogrotateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self { Self::InvalidRule(e) => write!(f, "invalid rule: {e}"), }
    }
}
impl std::error::Error for LogrotateError {}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LogRule { pub id: String, pub path: String, pub rotate_count: u32, pub size_mb: u32 }

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LogrotateConfig { pub rules: BTreeMap<String, LogRule> }

impl LogrotateConfig {
    pub fn new() -> Self { Self { rules: BTreeMap::new() } }
    pub fn add_rule(&mut self, rule: LogRule) -> Result<(), LogrotateError> {
        if rule.path.is_empty() { return Err(LogrotateError::InvalidRule("path empty".into())); }
        self.rules.insert(rule.id.clone(), rule);
        Ok(())
    }
    pub fn list_rules(&self) -> Vec<&LogRule> { self.rules.values().collect() }
    pub fn to_json(&self) -> Result<String, serde_json::Error> { serde_json::to_string_pretty(self) }
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> { serde_json::from_str(s) }
}

#[cfg(test)]
mod tests { use super::*; #[test] fn test_add_rule() { let mut cfg = LogrotateConfig::new(); cfg.add_rule(LogRule { id: "1".to_string(), path: "/var/log/syslog".to_string(), rotate_count: 7, size_mb: 100 }).unwrap(); assert_eq!(cfg.list_rules().len(), 1); } }
