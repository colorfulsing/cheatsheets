pub mod github;
pub mod gitlab;
pub mod jira;
#[cfg(test)]
pub mod mock;

use std::path::PathBuf;

use crate::config::{GlobalConfig, ProjectConfig};
use crate::error::{Error, Result};
use crate::id::TicketId;
use crate::ticket::{Attachment, Capabilities, CreatedTicket, NewTicket, Ticket};

#[derive(Debug, Clone)]
pub struct ListOptions {
    pub limit: usize,
    pub status: Option<String>,
    pub query: Option<String>,
}

impl Default for ListOptions {
    fn default() -> Self {
        Self {
            limit: 20,
            status: None,
            query: None,
        }
    }
}

pub(crate) fn truncate(value: &str, max: usize) -> String {
    if value.len() <= max {
        return value.to_string();
    }
    let mut end = max;
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}...", &value[..end])
}

pub(crate) fn redact(value: &str, secret: &str) -> String {
    if secret.is_empty() {
        value.to_string()
    } else {
        value.replace(secret, "[REDACTED]")
    }
}

pub trait TicketSystem {
    fn system_name(&self) -> &'static str;
    fn capabilities(&self) -> Capabilities;
    fn check(&self) -> Result<String>;
    fn create(&self, ticket: &NewTicket) -> Result<CreatedTicket>;
    fn create_subticket(&self, parent: &TicketId, ticket: &NewTicket) -> Result<CreatedTicket>;
    fn list(&self, options: &ListOptions) -> Result<Vec<Ticket>>;
    fn attach(&self, id: &TicketId, files: &[PathBuf]) -> Result<Vec<Attachment>>;
    fn comment(&self, id: &TicketId, body: &str) -> Result<()>;
    fn promote_to_epic(&self, id: &TicketId) -> Result<()>;
    fn update_description(&self, id: &TicketId, description: &str) -> Result<()>;
    fn list_transitions(&self, id: &TicketId) -> Result<Vec<String>>;
    fn transition(&self, id: &TicketId, to: &str) -> Result<String>;
}

pub fn build(project: &ProjectConfig, global: &GlobalConfig) -> Result<Box<dyn TicketSystem>> {
    match project {
        ProjectConfig::Jira {
            prefix,
            project,
            issue_types,
        } => {
            let config = global.jira.as_ref().ok_or_else(|| {
                Error::Config("global config has no `jira` section; run `ttc config init`".into())
            })?;
            Ok(Box::new(jira::JiraBackend::new(
                config.clone(),
                prefix.clone(),
                project.clone(),
                issue_types.clone(),
            )?))
        }
        ProjectConfig::Github {
            prefix,
            owner,
            repo,
            epic_label,
        } => {
            let config = global.github.as_ref().ok_or_else(|| {
                Error::Config("global config has no `github` section; run `ttc config init`".into())
            })?;
            Ok(Box::new(github::GithubBackend::new(
                config.clone(),
                prefix.clone(),
                owner.clone(),
                repo.clone(),
                epic_label.clone(),
            )?))
        }
        ProjectConfig::Gitlab { prefix, project } => {
            let config = global.gitlab.as_ref().ok_or_else(|| {
                Error::Config("global config has no `gitlab` section; run `ttc config init`".into())
            })?;
            Ok(Box::new(gitlab::GitlabBackend::new(
                config.clone(),
                prefix.clone(),
                project.clone(),
            )?))
        }
    }
}
