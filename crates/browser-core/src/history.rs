use serde::{Deserialize, Serialize};

/// Ein Eintrag in der Browser-History.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub url: String,
    /// Sekunden seit Unix-Epoch des Aufrufs
    pub visited_at: u64,
}
