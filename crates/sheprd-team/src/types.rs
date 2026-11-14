//! The team record types: membership, bulletin, task board, and findings.
//!
//! One definition per record. The wire enums keep their serde spellings
//! exactly (`snake_case`, variant order untouched): the control socket sends
//! one JSON line each way and its fixtures pin the forms. The store-side
//! helpers (`as_str`, `parse`) live on the same enums so the store and the
//! wire never drift apart.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Where a member's session lives. The legacy columns are authoritative while
/// a team's `delivery` is `legacy`; phase 2's address columns take over when
/// a team adopts the daemon path.
#[derive(Clone, Debug, Hash, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionTarget {
    pub host: String,
    pub session: String,
    pub workspace: Option<String>,
    pub pane: Option<String>,
}

/// One registered member. The supervisor is the `Team`'s `supervisor` field
/// until phase 2 folds roles into a column.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Member {
    pub member_id: String,
    pub display_name: String,
    pub target: SessionTarget,
}

/// A team: its supervisor, its other members, and its name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Team {
    pub team_id: String,
    pub name: String,
    pub supervisor: Member,
    pub members: Vec<Member>,
}

/// Who wrote a post, a task, or a finding.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Author {
    Human { user_id: String },
    Member { member_id: String },
}

/// One bulletin entry. `mentions` is the persisted recipient snapshot, not a
/// re-scan of the body: `All` was resolved to explicit ids at creation time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Post {
    pub post_id: String,
    pub team_id: String,
    pub author: Author,
    pub reply_to: Option<String>,
    pub body: String,
    pub mentions: Vec<String>,
    pub created_at: DateTime<Utc>,
}

/// One recipient's acknowledgement of a post.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Acknowledgement {
    pub post_id: String,
    pub recipient_id: String,
    pub acknowledged_at: DateTime<Utc>,
}

/// Whether a mentioned recipient has acknowledged a post; absent
/// acknowledgements remain [`RecipientStatus::Pending`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RecipientStatus {
    Pending,
    Acknowledged(DateTime<Utc>),
}

/// One task on the team board.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub task_id: String,
    pub team_id: String,
    pub creator: Author,
    pub title: String,
    pub brief: String,
    pub assignee: Option<String>,
    pub status: TaskState,
    pub blocker_reason: Option<String>,
    pub result: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// One durable finding with its evidence reference.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    pub finding_id: String,
    pub team_id: String,
    pub author: Author,
    pub task_id: Option<String>,
    pub description: String,
    pub evidence: String,
    pub confidence: ConfidenceLevel,
    pub supersedes: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// A bulletin entry's delivery state relative to one member.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeliveryState {
    NotMentioned,
    Pending,
    Acknowledged,
}

/// A task's lifecycle state. The store persists and parses the same words
/// [`TaskState::as_str`] writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskState {
    Open,
    InProgress,
    Blocked,
    Done,
    Cancelled,
}

impl TaskState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::InProgress => "in_progress",
            Self::Blocked => "blocked",
            Self::Done => "done",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "open" => Some(Self::Open),
            "in_progress" => Some(Self::InProgress),
            "blocked" => Some(Self::Blocked),
            "done" => Some(Self::Done),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }
}

/// A finding's confidence level, as the store persists it and the wire sends it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConfidenceLevel {
    Low,
    Medium,
    High,
}

impl ConfidenceLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "low" => Some(Self::Low),
            "medium" => Some(Self::Medium),
            "high" => Some(Self::High),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
