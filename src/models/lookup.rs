//! Read-only lookup lists: issue statuses, trackers and issue priorities.

use crate::output::{markdown::markdown_table, MarkdownOutput, Meta};
use serde::{Deserialize, Serialize};

/// Issue status as returned by `/issue_statuses.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusEntry {
    pub id: u32,
    pub name: String,
    #[serde(default)]
    pub is_closed: bool,
}

/// List of issue statuses.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueStatusList {
    pub issue_statuses: Vec<StatusEntry>,
}

/// Default status of a tracker.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DefaultStatus {
    pub id: u32,
    pub name: String,
}

/// Tracker as returned by `/trackers.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackerEntry {
    pub id: u32,
    pub name: String,
    #[serde(default)]
    pub default_status: Option<DefaultStatus>,
}

/// List of trackers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackerList {
    pub trackers: Vec<TrackerEntry>,
}

/// Issue priority as returned by `/enumerations/issue_priorities.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriorityEntry {
    pub id: u32,
    pub name: String,
    #[serde(default)]
    pub is_default: bool,
    #[serde(default)]
    pub active: Option<bool>,
}

/// List of issue priorities.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssuePriorityList {
    pub issue_priorities: Vec<PriorityEntry>,
}

fn yes_no(flag: bool) -> String {
    if flag { "Yes" } else { "-" }.to_string()
}

impl MarkdownOutput for IssueStatusList {
    fn to_markdown(&self, _meta: &Meta) -> String {
        let mut output = String::from("## Issue Statuses\n\n");
        if self.issue_statuses.is_empty() {
            output.push_str("*No statuses found*\n");
            return output;
        }
        let rows = self
            .issue_statuses
            .iter()
            .map(|s| vec![s.id.to_string(), s.name.clone(), yes_no(s.is_closed)])
            .collect();
        output.push_str(&markdown_table(&["ID", "Name", "Closed"], rows));
        output
    }
}

impl MarkdownOutput for TrackerList {
    fn to_markdown(&self, _meta: &Meta) -> String {
        let mut output = String::from("## Trackers\n\n");
        if self.trackers.is_empty() {
            output.push_str("*No trackers found*\n");
            return output;
        }
        let rows = self
            .trackers
            .iter()
            .map(|t| {
                vec![
                    t.id.to_string(),
                    t.name.clone(),
                    t.default_status
                        .as_ref()
                        .map_or_else(|| "-".to_string(), |s| s.name.clone()),
                ]
            })
            .collect();
        output.push_str(&markdown_table(&["ID", "Name", "Default Status"], rows));
        output
    }
}

impl MarkdownOutput for IssuePriorityList {
    fn to_markdown(&self, _meta: &Meta) -> String {
        let mut output = String::from("## Issue Priorities\n\n");
        if self.issue_priorities.is_empty() {
            output.push_str("*No priorities found*\n");
            return output;
        }
        let rows = self
            .issue_priorities
            .iter()
            .map(|p| vec![p.id.to_string(), p.name.clone(), yes_no(p.is_default)])
            .collect();
        output.push_str(&markdown_table(&["ID", "Name", "Default"], rows));
        output
    }
}
