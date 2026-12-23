use serde::Serialize;

use crate::id::TicketId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TicketKind {
    Task,
    Story,
    Bug,
    Epic,
    Subtask,
}

impl TicketKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Task => "task",
            Self::Story => "story",
            Self::Bug => "bug",
            Self::Epic => "epic",
            Self::Subtask => "subtask",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    Native,
    Emulated,
    Conditional,
    PlanGated,
    Unsupported,
}

#[derive(Debug, Clone, Serialize)]
pub struct Capabilities {
    pub create: Capability,
    pub list: Capability,
    pub attach: Capability,
    pub comment: Capability,
    pub promote_to_epic: Capability,
    pub create_subticket: Capability,
    pub update_description: Capability,
    pub transition: Capability,
}

#[derive(Debug, Clone)]
pub struct NewTicket {
    pub title: String,
    pub description: Option<String>,
    pub kind: TicketKind,
    pub labels: Vec<String>,
    pub priority: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Ticket {
    pub id: String,
    pub native_key: String,
    pub title: String,
    pub status: Option<String>,
    pub kind: Option<String>,
    pub url: Option<String>,
    pub updated: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CreatedTicket {
    pub id: String,
    pub native_key: String,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Attachment {
    pub filename: String,
    pub url: Option<String>,
    pub note: Option<String>,
}

impl CreatedTicket {
    pub fn new(id: &TicketId, native_key: String, url: Option<String>) -> Self {
        Self {
            id: id.canonical(),
            native_key,
            url,
        }
    }
}
