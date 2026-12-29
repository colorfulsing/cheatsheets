use std::path::PathBuf;
use std::time::Duration;

use reqwest::blocking::Client;
use reqwest::header::ACCEPT;
use serde_json::{Value, json};

use crate::config::GitlabGlobalConfig;
use crate::error::{Error, Result};
use crate::id::TicketId;
use crate::ticket::{
    Attachment, Capabilities, Capability, CreatedTicket, NewTicket, Ticket, TicketKind,
};

use super::{ListOptions, TicketSystem, redact, truncate};

#[derive(Clone)]
pub struct GitlabBackend {
    base_url: String,
    token: String,
    prefix: String,
    project: String,
    client: Client,
}

impl GitlabBackend {
    pub fn new(config: GitlabGlobalConfig, prefix: String, project: String) -> Result<Self> {
        if config.token.trim().is_empty() {
            return Err(Error::Config("GitLab token is empty".into()));
        }
        let client = Client::builder()
            .timeout(Duration::from_secs(60))
            .user_agent(concat!("tiny_ticket_cli/", env!("CARGO_PKG_VERSION")))
            .build()?;
        Ok(Self {
            base_url: config.base_url.trim_end_matches('/').to_string(),
            token: config.token,
            prefix,
            project,
            client,
        })
    }

    fn project_segment(&self) -> String {
        if self.project.chars().all(|c| c.is_ascii_digit()) {
            self.project.clone()
        } else {
            urlencode(&self.project)
        }
    }

    fn numeric_project_id(&self) -> Result<u64> {
        self.project.parse::<u64>().map_err(|_| {
            Error::Unsupported(
                "GitLab create_subticket requires a numeric project id in .tiny_ticket_cli.json (e.g. \"project\": \"12345678\")".into(),
            )
        })
    }

    fn url(&self, path: &str) -> String {
        format!("{}/{}", self.base_url, path.trim_start_matches('/'))
    }

    fn request(&self, method: reqwest::Method, path: &str) -> reqwest::blocking::RequestBuilder {
        self.client
            .request(method, self.url(path))
            .header("PRIVATE-TOKEN", self.token.as_str())
            .header(ACCEPT, "application/json")
    }

    fn issue_path(&self, iid: &str) -> String {
        format!("/api/v4/projects/{}/issues/{}", self.project_segment(), iid)
    }

    fn parse_issue(&self, value: &Value) -> Option<Ticket> {
        let iid = value.get("iid")?.as_u64()?;
        let id = TicketId::parse(&iid.to_string(), &self.prefix).ok()?;
        Some(Ticket {
            id: id.canonical(),
            native_key: iid.to_string(),
            title: value
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            status: value
                .get("state")
                .and_then(Value::as_str)
                .map(str::to_string),
            kind: value
                .get("issue_type")
                .and_then(Value::as_str)
                .map(str::to_string),
            url: value
                .get("web_url")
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
        Error::Backend(format!("GitLab {context} failed with {status}: {body}"))
    }
}

impl TicketSystem for GitlabBackend {
    fn system_name(&self) -> &'static str {
        "gitlab"
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities {
            create: Capability::Native,
            list: Capability::Native,
            attach: Capability::Emulated,
            comment: Capability::Native,
            promote_to_epic: Capability::PlanGated,
            create_subticket: Capability::Emulated,
            update_description: Capability::Native,
            transition: Capability::Native,
        }
    }

    fn check(&self) -> Result<String> {
        let response = self.request(reqwest::Method::GET, "/api/v4/user").send()?;
        if !response.status().is_success() {
            return Err(self.error_from_response(response, "auth check"));
        }
        let value: Value = response.json()?;
        let name = value
            .get("username")
            .and_then(Value::as_str)
            .unwrap_or("unknown");
        Ok(format!("authenticated as {name}"))
    }

    fn create(&self, ticket: &NewTicket) -> Result<CreatedTicket> {
        let mut labels = ticket.labels.join(",");
        if ticket.kind == TicketKind::Epic && labels.is_empty() {
            labels = "epic".to_string();
        }

        let mut payload = json!({
            "title": &ticket.title,
            "description": ticket.description.clone().unwrap_or_default(),
        });
        if !labels.is_empty() {
            payload["labels"] = json!(labels);
        }

        let response = self
            .request(
                reqwest::Method::POST,
                &format!("/api/v4/projects/{}/issues", self.project_segment()),
            )
            .json(&payload)
            .send()?;
        if !response.status().is_success() {
            return Err(self.error_from_response(response, "create"));
        }

        let value: Value = response.json()?;
        let iid = value
            .get("iid")
            .and_then(Value::as_u64)
            .ok_or_else(|| Error::Backend("GitLab create returned no iid".into()))?;
        let id = TicketId::parse(&iid.to_string(), &self.prefix)?;
        let url = value
            .get("web_url")
            .and_then(Value::as_str)
            .map(str::to_string);
        Ok(CreatedTicket::new(&id, iid.to_string(), url))
    }

    fn create_subticket(&self, parent: &TicketId, ticket: &NewTicket) -> Result<CreatedTicket> {
        let created = self.create(ticket)?;
        let project_id = self.numeric_project_id()?;
        let iid: u64 = created
            .native_key
            .parse()
            .map_err(|_| Error::Backend("GitLab returned a non-numeric issue iid".into()))?;
        let payload = json!({
            "target_project_id": project_id,
            "target_issue_iid": iid,
        });
        let response = self
            .request(
                reqwest::Method::POST,
                &format!("{}/links", self.issue_path(&parent.number_string())),
            )
            .json(&payload)
            .send()?;
        if !response.status().is_success() {
            return Err(
                self.error_from_response(response, "link subtask (the child issue was created)")
            );
        }
        self.comment(
            parent,
            &format!(
                "Created child issue #{}: {}",
                created.native_key, ticket.title
            ),
        )?;
        Ok(created)
    }

    fn list(&self, options: &ListOptions) -> Result<Vec<Ticket>> {
        let state = match options.status.as_deref() {
            None | Some("all") => "all",
            Some("open") | Some("opened") => "opened",
            Some("closed") => "closed",
            Some(other) => other,
        };
        let per_page = options.limit.min(100).to_string();
        let response = self
            .request(
                reqwest::Method::GET,
                &format!("/api/v4/projects/{}/issues", self.project_segment()),
            )
            .query(&[
                ("state", state),
                ("per_page", per_page.as_str()),
                ("order_by", "updated_at"),
                ("sort", "desc"),
            ])
            .send()?;
        if !response.status().is_success() {
            return Err(self.error_from_response(response, "list"));
        }
        let values: Vec<Value> = response.json()?;
        Ok(values
            .iter()
            .filter_map(|value| self.parse_issue(value))
            .collect())
    }

    fn attach(&self, id: &TicketId, files: &[PathBuf]) -> Result<Vec<Attachment>> {
        let mut attachments = Vec::new();
        for file in files {
            let bytes = std::fs::read(file).map_err(|source| Error::Io {
                path: file.clone(),
                source,
            })?;
            let filename = file
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("attachment")
                .to_string();
            let content_type = mime_guess::from_path(file)
                .first_or_octet_stream()
                .to_string();
            let part = reqwest::blocking::multipart::Part::bytes(bytes)
                .file_name(filename.clone())
                .mime_str(&content_type)
                .map_err(|error| {
                    Error::InvalidArgument(format!("invalid MIME type {content_type}: {error}"))
                })?;
            let form = reqwest::blocking::multipart::Form::new().part("file", part);

            let response = self
                .request(
                    reqwest::Method::POST,
                    &format!("/api/v4/projects/{}/uploads", self.project_segment()),
                )
                .multipart(form)
                .send()?;
            if !response.status().is_success() {
                return Err(self.error_from_response(response, "upload attachment"));
            }

            let value: Value = response.json()?;
            let markdown = value
                .get("markdown")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let url = value.get("url").and_then(Value::as_str).map(str::to_string);
            self.comment(id, &format!("Attachment `{filename}`: {markdown}"))?;
            attachments.push(Attachment {
                filename,
                url,
                note: Some(markdown),
            });
        }
        Ok(attachments)
    }

    fn comment(&self, id: &TicketId, body: &str) -> Result<()> {
        let payload = json!({ "body": body });
        let response = self
            .request(
                reqwest::Method::POST,
                &format!("{}/notes", self.issue_path(&id.number_string())),
            )
            .json(&payload)
            .send()?;
        if !response.status().is_success() {
            return Err(self.error_from_response(response, "comment"));
        }
        Ok(())
    }

    fn update_description(&self, id: &TicketId, description: &str) -> Result<()> {
        let payload = json!({ "description": description });
        let response = self
            .request(reqwest::Method::PUT, &self.issue_path(&id.number_string()))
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
        let (event, status) = normalize_transition(to)?;
        let payload = json!({ "state_event": event });
        let response = self
            .request(reqwest::Method::PUT, &self.issue_path(&id.number_string()))
            .json(&payload)
            .send()?;
        if !response.status().is_success() {
            return Err(self.error_from_response(response, "transition"));
        }
        Ok(status.to_string())
    }

    fn promote_to_epic(&self, _id: &TicketId) -> Result<()> {
        Err(Error::Unsupported(
            "GitLab Epics are group-level and require a paid plan; a project issue cannot be promoted to an Epic via the REST API".into(),
        ))
    }
}

fn normalize_transition(to: &str) -> Result<(&'static str, &'static str)> {
    let normalized = to.trim().to_ascii_lowercase();
    match normalized.as_str() {
        "open" | "opened" | "reopen" => Ok(("reopen", "open")),
        "closed" | "close" => Ok(("close", "closed")),
        other => Err(Error::InvalidArgument(format!(
            "unknown GitLab transition {other:?}; available: open, closed"
        ))),
    }
}

fn urlencode(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(byte as char);
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_project_path() {
        assert_eq!(urlencode("group/project"), "group%2Fproject");
    }

    #[test]
    fn numeric_project_segment_is_not_encoded() {
        let backend = GitlabBackend {
            base_url: "https://gitlab.com".into(),
            token: "secret".into(),
            prefix: "ED".into(),
            project: "12345678".into(),
            client: Client::new(),
        };
        assert_eq!(backend.project_segment(), "12345678");
        let caps = backend.capabilities();
        assert_eq!(caps.update_description, Capability::Native);
        assert_eq!(caps.transition, Capability::Native);
    }

    #[test]
    fn transition_maps_open_and_closed() {
        assert_eq!(normalize_transition("open").unwrap(), ("reopen", "open"));
        assert_eq!(normalize_transition("opened").unwrap(), ("reopen", "open"));
        assert_eq!(normalize_transition("closed").unwrap(), ("close", "closed"));
        assert!(normalize_transition("done").is_err());
    }
}
