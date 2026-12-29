use std::path::PathBuf;
use std::time::Duration;

use reqwest::blocking::Client;
use reqwest::header::ACCEPT;
use serde_json::{Value, json};

use crate::config::GithubGlobalConfig;
use crate::error::{Error, Result};
use crate::id::TicketId;
use crate::ticket::{
    Attachment, Capabilities, Capability, CreatedTicket, NewTicket, Ticket, TicketKind,
};

use super::{ListOptions, TicketSystem, redact, truncate};

#[derive(Clone)]
pub struct GithubBackend {
    api_url: String,
    token: String,
    prefix: String,
    owner: String,
    repo: String,
    epic_label: String,
    client: Client,
}

impl GithubBackend {
    pub fn new(
        config: GithubGlobalConfig,
        prefix: String,
        owner: String,
        repo: String,
        epic_label: String,
    ) -> Result<Self> {
        if config.token.trim().is_empty() {
            return Err(Error::Config("GitHub token is empty".into()));
        }
        let client = Client::builder()
            .timeout(Duration::from_secs(60))
            .user_agent(concat!("tiny_ticket_cli/", env!("CARGO_PKG_VERSION")))
            .build()?;
        Ok(Self {
            api_url: config.api_url.trim_end_matches('/').to_string(),
            token: config.token,
            prefix,
            owner,
            repo,
            epic_label,
            client,
        })
    }

    fn url(&self, path: &str) -> String {
        format!("{}/{}", self.api_url, path.trim_start_matches('/'))
    }

    fn request(&self, method: reqwest::Method, path: &str) -> reqwest::blocking::RequestBuilder {
        self.client
            .request(method, self.url(path))
            .bearer_auth(&self.token)
            .header(ACCEPT, "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
    }

    fn issue_path(&self, number: &str) -> String {
        format!("/repos/{}/{}/issues/{}", self.owner, self.repo, number)
    }

    fn parse_issue(&self, value: &Value) -> Option<Ticket> {
        let number = value.get("number")?.as_u64()?;
        let id = TicketId::parse(&number.to_string(), &self.prefix).ok()?;
        Some(Ticket {
            id: id.canonical(),
            native_key: number.to_string(),
            title: value
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            status: value
                .get("state")
                .and_then(Value::as_str)
                .map(str::to_string),
            kind: value.get("labels").and_then(Value::as_array).map(|labels| {
                let names: Vec<&str> = labels
                    .iter()
                    .filter_map(|label| label.get("name").and_then(Value::as_str))
                    .collect();
                if names
                    .iter()
                    .any(|name| name.eq_ignore_ascii_case(&self.epic_label))
                {
                    "epic".to_string()
                } else {
                    "issue".to_string()
                }
            }),
            url: value
                .get("html_url")
                .and_then(Value::as_str)
                .map(str::to_string),
            updated: value
                .get("updated_at")
                .and_then(Value::as_str)
                .map(str::to_string),
        })
    }

    fn error_from_response(&self, response: reqwest::blocking::Response, context: &str) -> Error {
        let status = response.status();
        let body = response.text().unwrap_or_default();
        let body = truncate(&redact(&body, &self.token), 2000);
        Error::Backend(format!("GitHub {context} failed with {status}: {body}"))
    }

    fn append_subtask_line(&self, parent: &TicketId, child: &TicketId, title: &str) -> Result<()> {
        let response = self
            .request(
                reqwest::Method::GET,
                &self.issue_path(&parent.number_string()),
            )
            .send()?;
        if !response.status().is_success() {
            return Err(self.error_from_response(response, "read parent for subtask"));
        }
        let value: Value = response.json()?;
        let mut body = value
            .get("body")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if !body.is_empty() && !body.ends_with('\n') {
            body.push('\n');
        }
        body.push_str(&format!("- [ ] #{} {}\n", child.number, title));
        let payload = json!({ "body": body });
        let response = self
            .request(
                reqwest::Method::PATCH,
                &self.issue_path(&parent.number_string()),
            )
            .json(&payload)
            .send()?;
        if !response.status().is_success() {
            return Err(self.error_from_response(response, "link subtask in parent"));
        }
        Ok(())
    }

    fn create_inner(&self, ticket: &NewTicket, parent: Option<&TicketId>) -> Result<CreatedTicket> {
        let mut labels = ticket.labels.clone();
        if ticket.kind == TicketKind::Epic
            && !labels
                .iter()
                .any(|label| label.eq_ignore_ascii_case(&self.epic_label))
        {
            labels.push(self.epic_label.clone());
        }

        let payload = json!({
            "title": &ticket.title,
            "body": ticket.description.clone().unwrap_or_default(),
            "labels": labels,
        });
        let response = self
            .request(
                reqwest::Method::POST,
                &format!("/repos/{}/{}/issues", self.owner, self.repo),
            )
            .json(&payload)
            .send()?;
        if !response.status().is_success() {
            return Err(self.error_from_response(response, "create"));
        }

        let value: Value = response.json()?;
        let number = value
            .get("number")
            .and_then(Value::as_u64)
            .ok_or_else(|| Error::Backend("GitHub create returned no issue number".into()))?;
        let id = TicketId::parse(&number.to_string(), &self.prefix)?;
        let url = value
            .get("html_url")
            .and_then(Value::as_str)
            .map(str::to_string);

        if let Some(parent) = parent {
            self.append_subtask_line(parent, &id, &ticket.title)?;
        }

        Ok(CreatedTicket::new(&id, number.to_string(), url))
    }
}

impl TicketSystem for GithubBackend {
    fn system_name(&self) -> &'static str {
        "github"
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities {
            create: Capability::Native,
            list: Capability::Native,
            attach: Capability::Unsupported,
            comment: Capability::Native,
            promote_to_epic: Capability::Emulated,
            create_subticket: Capability::Emulated,
            update_description: Capability::Native,
            transition: Capability::Native,
        }
    }

    fn check(&self) -> Result<String> {
        let response = self.request(reqwest::Method::GET, "/user").send()?;
        if !response.status().is_success() {
            return Err(self.error_from_response(response, "auth check"));
        }
        let value: Value = response.json()?;
        let login = value
            .get("login")
            .and_then(Value::as_str)
            .unwrap_or("unknown");
        Ok(format!("authenticated as {login}"))
    }

    fn create(&self, ticket: &NewTicket) -> Result<CreatedTicket> {
        self.create_inner(ticket, None)
    }

    fn create_subticket(&self, parent: &TicketId, ticket: &NewTicket) -> Result<CreatedTicket> {
        self.create_inner(ticket, Some(parent))
    }

    fn list(&self, options: &ListOptions) -> Result<Vec<Ticket>> {
        let state = match options.status.as_deref() {
            None | Some("all") => "all",
            Some("open") | Some("opened") => "open",
            Some("closed") => "closed",
            Some(other) => other,
        };
        let per_page = options.limit.min(100).to_string();
        let response = self
            .request(
                reqwest::Method::GET,
                &format!("/repos/{}/{}/issues", self.owner, self.repo),
            )
            .query(&[
                ("state", state),
                ("per_page", per_page.as_str()),
                ("sort", "updated"),
                ("direction", "desc"),
            ])
            .send()?;
        if !response.status().is_success() {
            return Err(self.error_from_response(response, "list"));
        }
        let values: Vec<Value> = response.json()?;
        Ok(values
            .iter()
            .filter(|value| value.get("pull_request").is_none())
            .filter_map(|value| self.parse_issue(value))
            .collect())
    }

    fn attach(&self, _id: &TicketId, _files: &[PathBuf]) -> Result<Vec<Attachment>> {
        Err(Error::Unsupported(
            "GitHub issues have no attachment REST endpoint; upload the file elsewhere and reference its URL in a comment".into(),
        ))
    }

    fn comment(&self, id: &TicketId, body: &str) -> Result<()> {
        let payload = json!({ "body": body });
        let response = self
            .request(
                reqwest::Method::POST,
                &format!("{}/comments", self.issue_path(&id.number_string())),
            )
            .json(&payload)
            .send()?;
        if !response.status().is_success() {
            return Err(self.error_from_response(response, "comment"));
        }
        Ok(())
    }

    fn update_description(&self, id: &TicketId, description: &str) -> Result<()> {
        let payload = json!({ "body": description });
        let response = self
            .request(
                reqwest::Method::PATCH,
                &self.issue_path(&id.number_string()),
            )
            .json(&payload)
            .send()?;
        if !response.status().is_success() {
            return Err(self.error_from_response(response, "update description"));
        }
        Ok(())
    }

    fn list_transitions(&self, _id: &TicketId) -> Result<Vec<String>> {
        Ok(vec!["open".to_string(), "closed".to_string()])
    }

    fn transition(&self, id: &TicketId, to: &str) -> Result<String> {
        let state = normalize_transition_state(to)?;
        let payload = json!({ "state": state });
        let response = self
            .request(
                reqwest::Method::PATCH,
                &self.issue_path(&id.number_string()),
            )
            .json(&payload)
            .send()?;
        if !response.status().is_success() {
            return Err(self.error_from_response(response, "transition"));
        }
        Ok(state.to_string())
    }

    fn promote_to_epic(&self, id: &TicketId) -> Result<()> {
        let payload = json!({ "labels": [self.epic_label] });
        let response = self
            .request(
                reqwest::Method::POST,
                &format!("{}/labels", self.issue_path(&id.number_string())),
            )
            .json(&payload)
            .send()?;
        if !response.status().is_success() {
            return Err(self.error_from_response(response, "promote to epic (label)"));
        }
        Ok(())
    }
}

fn normalize_transition_state(to: &str) -> Result<&'static str> {
    let normalized = to.trim().to_ascii_lowercase();
    match normalized.as_str() {
        "open" | "opened" | "reopen" => Ok("open"),
        "closed" | "close" => Ok("closed"),
        other => Err(Error::InvalidArgument(format!(
            "unknown GitHub transition {other:?}; available: open, closed"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_paths_are_built_correctly() {
        let backend = GithubBackend {
            api_url: "https://api.github.com".into(),
            token: "secret".into(),
            prefix: "ED".into(),
            owner: "my_user".into(),
            repo: "my_repository".into(),
            epic_label: "epic".into(),
            client: Client::new(),
        };
        assert_eq!(
            backend.issue_path("42"),
            "/repos/my_user/my_repository/issues/42"
        );
        let caps = backend.capabilities();
        assert_eq!(caps.update_description, Capability::Native);
        assert_eq!(caps.transition, Capability::Native);
    }

    #[test]
    fn transition_state_maps_open_and_closed() {
        assert_eq!(normalize_transition_state("open").unwrap(), "open");
        assert_eq!(normalize_transition_state("reopen").unwrap(), "open");
        assert_eq!(normalize_transition_state("closed").unwrap(), "closed");
        assert!(normalize_transition_state("done").is_err());
    }
}
