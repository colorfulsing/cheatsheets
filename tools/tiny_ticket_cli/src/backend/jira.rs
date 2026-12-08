use std::path::PathBuf;
use std::time::Duration;

use reqwest::blocking::{multipart, Client, RequestBuilder};
use reqwest::header::ACCEPT;
use serde_json::{json, Value};

use crate::config::{IssueTypes, JiraAuth, JiraGlobalConfig};
use crate::error::{Error, Result};
use crate::id::TicketId;
use crate::ticket::{
    Attachment, Capabilities, Capability, CreatedTicket, NewTicket, Ticket, TicketKind,
};

use super::{redact, truncate, ListOptions, TicketSystem};

#[derive(Clone)]
pub struct JiraBackend {
    base_url: String,
    browse_base_url: String,
    email: String,
    api_token: String,
    auth: JiraAuth,
    api_version: u8,
    prefix: String,
    project: String,
    issue_types: IssueTypes,
    client: Client,
}

impl JiraBackend {
    pub fn new(
        config: JiraGlobalConfig,
        prefix: String,
        project: String,
        issue_types: IssueTypes,
    ) -> Result<Self> {
        if config.base_url.trim().is_empty() {
            return Err(Error::Config("Jira base_url is empty".into()));
        }
        if config.api_token.trim().is_empty() {
            return Err(Error::Config("Jira api_token is empty".into()));
        }
        if config.auth == JiraAuth::Basic && config.email.trim().is_empty() {
            return Err(Error::Config(
                "Jira email is required when auth is `basic`".into(),
            ));
        }
        if config.api_version != 2 && config.api_version != 3 {
            return Err(Error::Config("Jira api_version must be 2 or 3".into()));
        }

        let client = Client::builder()
            .timeout(Duration::from_secs(60))
            .user_agent(concat!("tiny_ticket_cli/", env!("CARGO_PKG_VERSION")))
            .build()?;

        let base_url = config.base_url.trim_end_matches('/').to_string();
        let browse_base_url = config
            .browse_base_url
            .clone()
            .unwrap_or_else(|| base_url.clone())
            .trim_end_matches('/')
            .to_string();

        Ok(Self {
            base_url,
            browse_base_url,
            email: config.email,
            api_token: config.api_token,
            auth: config.auth,
            api_version: config.api_version,
            prefix,
            project,
            issue_types,
            client,
        })
    }

    fn url(&self, path: &str) -> String {
        format!("{}/{}", self.base_url, path.trim_start_matches('/'))
    }

    fn request(&self, method: reqwest::Method, path: &str) -> RequestBuilder {
        let builder = self
            .client
            .request(method, self.url(path))
            .header(ACCEPT, "application/json");
        match &self.auth {
            JiraAuth::Basic => builder.basic_auth(&self.email, Some(&self.api_token)),
            JiraAuth::Bearer => builder.bearer_auth(&self.api_token),
        }
    }

    fn issue_type_for(&self, kind: TicketKind) -> &str {
        match kind {
            TicketKind::Epic => self.issue_types.epic.as_str(),
            TicketKind::Subtask => self.issue_types.subtask.as_str(),
            TicketKind::Story => {
                nonempty_or(self.issue_types.story.as_str(), self.issue_types.default.as_str())
            }
            TicketKind::Bug => {
                nonempty_or(self.issue_types.bug.as_str(), self.issue_types.default.as_str())
            }
            TicketKind::Task => self.issue_types.default.as_str(),
        }
    }

    fn text_to_adf(&self, text: &str) -> Value {
        if self.api_version == 2 {
            Value::String(text.to_string())
        } else {
            markdown_to_adf(text)
        }
    }

    fn error_from_response(&self, response: reqwest::blocking::Response, context: &str) -> Error {
        let status = response.status();
        let body = response.text().unwrap_or_default();
        let body = truncate(&redact(&body, &self.api_token), 2000);
        let mut message = format!("Jira {context} failed with {status}: {body}");
        if status == reqwest::StatusCode::UNAUTHORIZED && self.base_url.contains(".atlassian.net")
        {
            message.push_str(" (if this is a scoped API token, set base_url to https://api.atlassian.com/ex/jira/<cloudId> and browse_base_url to the site URL)");
        }
        Error::Backend(message)
    }

    fn parse_issue(&self, issue: &Value) -> Option<Ticket> {
        let key = issue.get("key")?.as_str()?;
        let fields = issue.get("fields")?;
        let id = TicketId::parse(key, &self.prefix).ok()?;
        Some(Ticket {
            id: id.canonical(),
            native_key: key.to_string(),
            title: fields
                .get("summary")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            status: fields
                .pointer("/status/name")
                .and_then(Value::as_str)
                .map(str::to_string),
            kind: fields
                .pointer("/issuetype/name")
                .and_then(Value::as_str)
                .map(str::to_string),
            url: Some(format!("{}/browse/{}", self.browse_base_url, key)),
            updated: fields
                .get("updated")
                .and_then(Value::as_str)
                .map(str::to_string),
        })
    }

    fn create_inner(
        &self,
        ticket: &NewTicket,
        parent: Option<&TicketId>,
    ) -> Result<CreatedTicket> {
        let issue_type: &str = match parent {
            Some(_) => self.issue_types.subtask.as_str(),
            None => self.issue_type_for(ticket.kind),
        };
        if issue_type.trim().is_empty() {
            return Err(Error::Unsupported(format!(
                "Jira has no issue type configured for {:?}",
                ticket.kind
            )));
        }

        let mut fields = json!({
            "project": { "key": self.project },
            "summary": ticket.title,
            "issuetype": { "name": issue_type },
        });

        if let Some(description) = &ticket.description {
            fields["description"] = self.text_to_adf(description);
        }
        if let Some(parent) = parent {
            fields["parent"] = json!({ "key": parent.jira_key() });
        }
        if !ticket.labels.is_empty() {
            fields["labels"] = json!(&ticket.labels);
        }
        if let Some(priority) = &ticket.priority {
            fields["priority"] = json!({ "name": priority });
        }

        let payload = json!({ "fields": fields });
        let response = self
            .request(
                reqwest::Method::POST,
                &format!("/rest/api/{}/issue", self.api_version),
            )
            .json(&payload)
            .send()?;

        if !response.status().is_success() {
            return Err(self.error_from_response(response, "create"));
        }

        let value: Value = response.json()?;
        let key = value
            .get("key")
            .and_then(Value::as_str)
            .ok_or_else(|| Error::Backend("Jira create returned no issue key".into()))?;
        let id = TicketId::parse(key, &self.prefix)?;
        Ok(CreatedTicket::new(
            &id,
            key.to_string(),
            Some(format!("{}/browse/{}", self.browse_base_url, key)),
        ))
    }
}

impl TicketSystem for JiraBackend {
    fn system_name(&self) -> &'static str {
        "jira"
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities {
            create: Capability::Native,
            list: Capability::Native,
            attach: Capability::Native,
            comment: Capability::Native,
            promote_to_epic: Capability::Conditional,
            create_subticket: if self.issue_types.subtask.trim().is_empty() {
                Capability::Unsupported
            } else {
                Capability::Native
            },
        }
    }

    fn check(&self) -> Result<String> {
        let response = self
            .request(
                reqwest::Method::GET,
                &format!("/rest/api/{}/myself", self.api_version),
            )
            .send()?;
        if !response.status().is_success() {
            return Err(self.error_from_response(response, "auth check"));
        }
        let value: Value = response.json()?;
        let name = value
            .get("displayName")
            .or_else(|| value.get("emailAddress"))
            .and_then(Value::as_str)
            .unwrap_or("unknown");
        Ok(format!("authenticated as {name}"))
    }

    fn create(&self, ticket: &NewTicket) -> Result<CreatedTicket> {
        self.create_inner(ticket, None)
    }

    fn create_subticket(
        &self,
        parent: &TicketId,
        ticket: &NewTicket,
    ) -> Result<CreatedTicket> {
        self.create_inner(ticket, Some(parent))
    }

    fn list(&self, options: &ListOptions) -> Result<Vec<Ticket>> {
        let jql = options.query.clone().unwrap_or_else(|| {
            let mut jql = format!("project = \"{}\"", self.project);
            if let Some(status) = &options.status {
                jql.push_str(&format!(" AND status = \"{}\"", escape_jql(status)));
            }
            jql.push_str(" ORDER BY updated DESC");
            jql
        });

        let path = if self.api_version == 3 {
            "/rest/api/3/search/jql"
        } else {
            "/rest/api/2/search"
        };
        let max_results = options.limit.to_string();
        let response = self
            .request(reqwest::Method::GET, path)
            .query(&[
                ("jql", jql.as_str()),
                ("maxResults", max_results.as_str()),
                ("fields", "summary,status,issuetype,updated"),
            ])
            .send()?;

        if !response.status().is_success() {
            return Err(self.error_from_response(response, "list"));
        }

        let value: Value = response.json()?;
        let issues = value
            .get("issues")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        Ok(issues
            .iter()
            .filter_map(|issue| self.parse_issue(issue))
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
            let part = multipart::Part::bytes(bytes)
                .file_name(filename.clone())
                .mime_str(&content_type)
                .map_err(|error| {
                    Error::InvalidArgument(format!("invalid MIME type {content_type}: {error}"))
                })?;
            let form = multipart::Form::new().part("file", part);

            let response = self
                .request(
                    reqwest::Method::POST,
                    &format!(
                        "/rest/api/{}/issue/{}/attachments",
                        self.api_version,
                        id.jira_key()
                    ),
                )
                .header("X-Atlassian-Token", "no-check")
                .multipart(form)
                .send()?;

            if !response.status().is_success() {
                return Err(self.error_from_response(response, "attach"));
            }

            let value: Value = response.json()?;
            let first = value.as_array().and_then(|items| items.first());
            attachments.push(Attachment {
                filename,
                url: first
                    .and_then(|item| item.get("content"))
                    .and_then(Value::as_str)
                    .map(str::to_string),
                note: None,
            });
        }
        Ok(attachments)
    }

    fn comment(&self, id: &TicketId, body: &str) -> Result<()> {
        let payload = if self.api_version == 3 {
            json!({ "body": markdown_to_adf(body) })
        } else {
            json!({ "body": body })
        };
        let response = self
            .request(
                reqwest::Method::POST,
                &format!(
                    "/rest/api/{}/issue/{}/comment",
                    self.api_version,
                    id.jira_key()
                ),
            )
            .json(&payload)
            .send()?;
        if !response.status().is_success() {
            return Err(self.error_from_response(response, "comment"));
        }
        Ok(())
    }

    fn promote_to_epic(&self, id: &TicketId) -> Result<()> {
        let payload = json!({
            "fields": { "issuetype": { "name": self.issue_types.epic } }
        });
        let response = self
            .request(
                reqwest::Method::PUT,
                &format!("/rest/api/{}/issue/{}", self.api_version, id.jira_key()),
            )
            .json(&payload)
            .send()?;
        if !response.status().is_success() {
            return Err(self.error_from_response(
                response,
                "promote to epic (the issue type scheme or workflow may forbid this)",
            ));
        }
        Ok(())
    }
}

fn markdown_to_adf(text: &str) -> Value {
    fn flush_paragraph(content: &mut Vec<Value>, paragraph: &mut Vec<String>) {
        if paragraph.is_empty() {
            return;
        }
        let text = paragraph.join("\n");
        paragraph.clear();
        if text.trim().is_empty() {
            return;
        }
        content.push(json!({
            "type": "paragraph",
            "content": [{ "type": "text", "text": text }]
        }));
    }

    let mut content = Vec::new();
    let mut paragraph: Vec<String> = Vec::new();
    let mut in_code = false;
    let mut code_lang: Option<String> = None;
    let mut code_lines: Vec<String> = Vec::new();

    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("```") {
            if in_code {
                content.push(json!({
                    "type": "codeBlock",
                    "attrs": { "language": code_lang.clone().unwrap_or_else(|| "text".into()) },
                    "content": [{ "type": "text", "text": code_lines.join("\n") }]
                }));
                code_lines.clear();
                code_lang = None;
                in_code = false;
            } else {
                flush_paragraph(&mut content, &mut paragraph);
                in_code = true;
                let language = rest.trim();
                code_lang = if language.is_empty() {
                    None
                } else {
                    Some(language.to_string())
                };
            }
            continue;
        }

        if in_code {
            code_lines.push(line.to_string());
            continue;
        }

        if let Some(rest) = line.strip_prefix("# ") {
            flush_paragraph(&mut content, &mut paragraph);
            content.push(json!({
                "type": "heading",
                "attrs": { "level": 1 },
                "content": [{ "type": "text", "text": rest.trim() }]
            }));
        } else if let Some(rest) = line.strip_prefix("## ") {
            flush_paragraph(&mut content, &mut paragraph);
            content.push(json!({
                "type": "heading",
                "attrs": { "level": 2 },
                "content": [{ "type": "text", "text": rest.trim() }]
            }));
        } else if let Some(rest) = line.strip_prefix("- ") {
            flush_paragraph(&mut content, &mut paragraph);
            content.push(json!({
                "type": "bulletList",
                "content": [{
                    "type": "listItem",
                    "content": [{
                        "type": "paragraph",
                        "content": [{ "type": "text", "text": rest.trim() }]
                    }]
                }]
            }));
        } else if line.trim().is_empty() {
            flush_paragraph(&mut content, &mut paragraph);
        } else {
            paragraph.push(line.to_string());
        }
    }

    if in_code {
        content.push(json!({
            "type": "codeBlock",
            "attrs": { "language": code_lang.unwrap_or_else(|| "text".into()) },
            "content": [{ "type": "text", "text": code_lines.join("\n") }]
        }));
    }
    flush_paragraph(&mut content, &mut paragraph);

    if content.is_empty() {
        content.push(json!({ "type": "paragraph", "content": [] }));
    }

    json!({ "type": "doc", "version": 1, "content": content })
}

fn nonempty_or<'a>(value: &'a str, fallback: &'a str) -> &'a str {
    if value.trim().is_empty() {
        fallback
    } else {
        value
    }
}

fn escape_jql(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adf_contains_heading_and_paragraph() {
        let doc = markdown_to_adf("# Title\n\nBody text");
        assert_eq!(doc["type"], "doc");
        let content = doc["content"].as_array().unwrap();
        assert_eq!(content[0]["type"], "heading");
        assert_eq!(content[1]["type"], "paragraph");
    }

    #[test]
    fn adf_contains_code_block() {
        let doc = markdown_to_adf("```rust\nlet x = 1;\n```");
        assert_eq!(doc["content"][0]["type"], "codeBlock");
    }

    #[test]
    fn escape_jql_quotes() {
        assert_eq!(escape_jql("a\"b\\c"), "a\\\"b\\\\c");
    }

    #[test]
    fn ticket_kinds_map_to_configured_issue_types() {
        let backend = JiraBackend {
            base_url: "https://example.atlassian.net".into(),
            browse_base_url: "https://example.atlassian.net".into(),
            email: "a@b.c".into(),
            api_token: "token".into(),
            auth: JiraAuth::Basic,
            api_version: 3,
            prefix: "ED".into(),
            project: "ED".into(),
            issue_types: IssueTypes {
                default: "Task".into(),
                story: "Story".into(),
                bug: "Bug".into(),
                epic: "Epic".into(),
                subtask: "Sub-task".into(),
            },
            client: Client::new(),
        };
        assert_eq!(backend.issue_type_for(TicketKind::Task), "Task");
        assert_eq!(backend.issue_type_for(TicketKind::Story), "Story");
        assert_eq!(backend.issue_type_for(TicketKind::Bug), "Bug");
        assert_eq!(backend.issue_type_for(TicketKind::Epic), "Epic");
        assert_eq!(backend.issue_type_for(TicketKind::Subtask), "Sub-task");
    }
}
