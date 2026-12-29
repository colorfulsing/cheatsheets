use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::{Error, Result};

pub const PROJECT_CONFIG_FILE: &str = ".tiny_ticket_cli.json";

#[derive(Debug, Clone, Deserialize, Default)]
pub struct GlobalConfig {
    #[serde(default)]
    pub jira: Option<JiraGlobalConfig>,
    #[serde(default)]
    pub github: Option<GithubGlobalConfig>,
    #[serde(default)]
    pub gitlab: Option<GitlabGlobalConfig>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct JiraGlobalConfig {
    pub base_url: String,
    #[serde(default)]
    pub browse_base_url: Option<String>,
    #[serde(default)]
    pub email: String,
    pub api_token: String,
    #[serde(default)]
    pub auth: JiraAuth,
    #[serde(default = "default_jira_api_version")]
    pub api_version: u8,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum JiraAuth {
    #[default]
    Basic,
    Bearer,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GithubGlobalConfig {
    #[serde(default = "default_github_api_url")]
    pub api_url: String,
    pub token: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GitlabGlobalConfig {
    #[serde(default = "default_gitlab_base_url")]
    pub base_url: String,
    pub token: String,
}

fn default_jira_api_version() -> u8 {
    3
}

fn default_github_api_url() -> String {
    "https://api.github.com".into()
}

fn default_gitlab_base_url() -> String {
    "https://gitlab.com".into()
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "system", rename_all = "lowercase")]
pub enum ProjectConfig {
    Jira {
        prefix: String,
        project: String,
        #[serde(default)]
        issue_types: IssueTypes,
    },
    Github {
        prefix: String,
        owner: String,
        repo: String,
        #[serde(default = "default_epic_label")]
        epic_label: String,
    },
    Gitlab {
        prefix: String,
        project: String,
    },
}

#[derive(Debug, Clone, Deserialize)]
pub struct IssueTypes {
    #[serde(default = "default_issue_type")]
    pub default: String,
    #[serde(default = "default_story_type")]
    pub story: String,
    #[serde(default = "default_bug_type")]
    pub bug: String,
    #[serde(default = "default_epic_type")]
    pub epic: String,
    #[serde(default = "default_subtask_type")]
    pub subtask: String,
}

impl Default for IssueTypes {
    fn default() -> Self {
        Self {
            default: default_issue_type(),
            story: default_story_type(),
            bug: default_bug_type(),
            epic: default_epic_type(),
            subtask: default_subtask_type(),
        }
    }
}

fn default_issue_type() -> String {
    "Task".into()
}

fn default_story_type() -> String {
    "Story".into()
}

fn default_bug_type() -> String {
    "Bug".into()
}

fn default_epic_type() -> String {
    "Epic".into()
}

fn default_subtask_type() -> String {
    "Sub-task".into()
}

fn default_epic_label() -> String {
    "epic".into()
}

impl ProjectConfig {
    pub fn prefix(&self) -> &str {
        match self {
            Self::Jira { prefix, .. }
            | Self::Github { prefix, .. }
            | Self::Gitlab { prefix, .. } => prefix,
        }
    }

    pub fn system(&self) -> &'static str {
        match self {
            Self::Jira { .. } => "jira",
            Self::Github { .. } => "github",
            Self::Gitlab { .. } => "gitlab",
        }
    }

    pub fn validate(&self) -> Result<()> {
        let prefix = self.prefix().trim();
        if prefix.is_empty() {
            return Err(Error::Config("project prefix is empty".into()));
        }
        if !prefix
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Err(Error::Config(format!(
                "invalid project prefix {prefix:?}; use ASCII letters, digits, or _"
            )));
        }

        match self {
            Self::Jira {
                project,
                issue_types,
                ..
            } => {
                if project.trim().is_empty() {
                    return Err(Error::Config("Jira project key is empty".into()));
                }
                if !project.eq_ignore_ascii_case(prefix) {
                    return Err(Error::Config(format!(
                        "Jira project key {project:?} must match the local prefix {prefix:?} (Jira issue keys use the project key)"
                    )));
                }
                if issue_types.default.trim().is_empty() || issue_types.epic.trim().is_empty() {
                    return Err(Error::Config(
                        "Jira issue type names cannot be empty".into(),
                    ));
                }
            }
            Self::Github { owner, repo, .. } => {
                if owner.trim().is_empty() || repo.trim().is_empty() {
                    return Err(Error::Config(
                        "GitHub owner and repo cannot be empty".into(),
                    ));
                }
            }
            Self::Gitlab { project, .. } => {
                if project.trim().is_empty() {
                    return Err(Error::Config(
                        "GitLab project id/path cannot be empty".into(),
                    ));
                }
            }
        }
        Ok(())
    }
}

pub fn global_config_path() -> PathBuf {
    let base = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| !path.as_os_str().is_empty())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from(".local/share"));
    base.join("cheatsheets/tiny_ticket_cli/config.json")
}

pub fn load_global_config(path: Option<&Path>) -> Result<(GlobalConfig, PathBuf)> {
    let path = path
        .map(Path::to_path_buf)
        .unwrap_or_else(global_config_path);
    if !path.exists() {
        return Err(Error::Config(format!(
            "global config not found at {}; run `ttc config init` and add your tokens",
            path.display()
        )));
    }
    let text = fs::read_to_string(&path).map_err(|source| Error::Io {
        path: path.clone(),
        source,
    })?;
    let mut config: GlobalConfig = serde_json::from_str(&text)
        .map_err(|error| Error::Config(format!("invalid JSON in {}: {error}", path.display())))?;
    apply_env_overrides(&mut config);
    Ok((config, path))
}

fn apply_env_overrides(config: &mut GlobalConfig) {
    if let Some(jira) = config.jira.as_mut() {
        if let Ok(value) = env::var("TINY_TICKET_CLI_JIRA_BASE_URL") {
            jira.base_url = value;
        }
        if let Ok(value) = env::var("TINY_TICKET_CLI_JIRA_EMAIL") {
            jira.email = value;
        }
        if let Ok(value) = env::var("TINY_TICKET_CLI_JIRA_API_TOKEN") {
            jira.api_token = value;
        }
    }
    if let Some(github) = config.github.as_mut() {
        if let Ok(value) = env::var("TINY_TICKET_CLI_GITHUB_API_URL") {
            github.api_url = value;
        }
        if let Ok(value) = env::var("TINY_TICKET_CLI_GITHUB_TOKEN") {
            github.token = value;
        }
    }
    if let Some(gitlab) = config.gitlab.as_mut() {
        if let Ok(value) = env::var("TINY_TICKET_CLI_GITLAB_BASE_URL") {
            gitlab.base_url = value;
        }
        if let Ok(value) = env::var("TINY_TICKET_CLI_GITLAB_TOKEN") {
            gitlab.token = value;
        }
    }
}

pub fn find_project_config(start: &Path) -> Result<(ProjectConfig, PathBuf)> {
    let mut dir = if start.is_absolute() {
        start.to_path_buf()
    } else {
        env::current_dir()
            .map_err(|source| Error::Io {
                path: PathBuf::from("."),
                source,
            })?
            .join(start)
    };

    loop {
        let candidate = dir.join(PROJECT_CONFIG_FILE);
        if candidate.is_file() {
            let text = fs::read_to_string(&candidate).map_err(|source| Error::Io {
                path: candidate.clone(),
                source,
            })?;
            let config: ProjectConfig = serde_json::from_str(&text).map_err(|error| {
                Error::Config(format!("invalid JSON in {}: {error}", candidate.display()))
            })?;
            config.validate()?;
            return Ok((config, candidate));
        }
        if !dir.pop() {
            return Err(Error::Config(format!(
                "no {PROJECT_CONFIG_FILE} found from {} upward",
                start.display()
            )));
        }
    }
}

pub fn check_global_permissions(path: &Path) -> Option<String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(metadata) = fs::metadata(path) {
            let mode = metadata.permissions().mode() & 0o777;
            if mode & 0o077 != 0 {
                return Some(format!(
                    "warning: {} is mode {:03o}; tokens are readable by other users (chmod 600)",
                    path.display(),
                    mode
                ));
            }
        }
    }
    let _ = path;
    None
}

pub fn write_private_file(path: &Path, contents: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| Error::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    fs::write(path, contents).map_err(|source| Error::Io {
        path: path.to_path_buf(),
        source,
    })?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).map_err(|source| {
            Error::Io {
                path: path.to_path_buf(),
                source,
            }
        })?;
    }
    Ok(())
}

pub fn global_config_template() -> &'static str {
    r#"{
  "jira": {
    "base_url": "https://your-site.atlassian.net",
    "browse_base_url": "https://your-site.atlassian.net",
    "email": "you@example.com",
    "api_token": "PASTE_JIRA_API_TOKEN_HERE",
    "auth": "basic",
    "api_version": 3
  },
  "github": {
    "api_url": "https://api.github.com",
    "token": "PASTE_GITHUB_TOKEN_HERE"
  },
  "gitlab": {
    "base_url": "https://gitlab.com",
    "token": "PASTE_GITLAB_TOKEN_HERE"
  }
}
"#
}

pub fn project_config_template(system: &str, prefix: &str) -> Result<String> {
    let value = match system {
        "jira" => serde_json::json!({
            "system": "jira",
            "prefix": prefix,
            "project": prefix,
            "issue_types": {
                "default": "Task",
                "story": "Story",
                "bug": "Bug",
                "epic": "Epic",
                "subtask": "Sub-task"
            }
        }),
        "github" => serde_json::json!({
            "system": "github",
            "prefix": prefix,
            "owner": "OWNER",
            "repo": "REPO",
            "epic_label": "epic"
        }),
        "gitlab" => serde_json::json!({
            "system": "gitlab",
            "prefix": prefix,
            "project": "group/project"
        }),
        other => {
            return Err(Error::InvalidArgument(format!(
                "unknown system {other:?}; use jira, github, or gitlab"
            )));
        }
    };
    Ok(serde_json::to_string_pretty(&value)? + "\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_jira_project_config() {
        let json = r#"{
            "system": "jira",
            "prefix": "ED",
            "project": "ED",
            "issue_types": { "default": "Task", "epic": "Epic", "subtask": "Sub-task" }
        }"#;
        let config: ProjectConfig = serde_json::from_str(json).unwrap();
        config.validate().unwrap();
        assert_eq!(config.prefix(), "ED");
        assert_eq!(config.system(), "jira");
    }

    #[test]
    fn rejects_jira_project_prefix_mismatch() {
        let json = r#"{ "system": "jira", "prefix": "ED", "project": "OTHER" }"#;
        let config: ProjectConfig = serde_json::from_str(json).unwrap();
        assert!(config.validate().is_err());
    }

    #[test]
    fn parses_github_project_config_with_defaults() {
        let json = r#"{ "system": "github", "prefix": "ED", "owner": "my_user", "repo": "my_repository" }"#;
        let config: ProjectConfig = serde_json::from_str(json).unwrap();
        config.validate().unwrap();
        match config {
            ProjectConfig::Github { epic_label, .. } => assert_eq!(epic_label, "epic"),
            _ => panic!("wrong variant"),
        }
    }

    #[test]
    fn project_template_is_valid_json() {
        for system in ["jira", "github", "gitlab"] {
            let template = project_config_template(system, "ED").unwrap();
            let value: serde_json::Value = serde_json::from_str(&template).unwrap();
            assert_eq!(value["prefix"], "ED");
        }
    }
}
