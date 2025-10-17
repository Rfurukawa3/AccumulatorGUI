use chrono::{DateTime, Local};

/// Represents a single addition operation recorded in the history log
#[derive(Debug, Clone)]
pub struct AdditionEntry {
    /// Unique identifier for this entry (assigned sequentially)
    pub id: usize,
    /// The integer value that was added
    pub value: i64,
    /// When this entry was created (local timezone)
    pub timestamp: DateTime<Local>,
}

impl AdditionEntry {
    /// Creates a new addition entry with the current timestamp
    pub fn new(id: usize, value: i64) -> Self {
        Self {
            id,
            value,
            timestamp: Local::now(),
        }
    }

    /// Formats the timestamp for display: "YYYY-MM-DD HH:MM:SS"
    pub fn formatted_timestamp(&self) -> String {
        self.timestamp.format("%Y-%m-%d %H:%M:%S").to_string()
    }

    /// Formats the entry for display: "2025-10-14 10:23:45  +15"
    pub fn display(&self) -> String {
        format!("{}  {:+}", self.formatted_timestamp(), self.value)
    }
}
