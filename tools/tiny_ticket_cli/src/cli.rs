use std::fs;
use std::io::Read;
use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};
use serde::Serialize;

use crate::backend::{self, ListOptions};
use crate::config;
use crate::error::{Error, Result};
use crate::id::TicketId;
use crate::ticket::{NewTicket, TicketKind};

#[derive(Parser, Debug)]
#[command(
    name = "ttc",
    version,
    about = "Tiny multi-backend ticket CLI (Jira, GitHub, GitLab)"
)]
pub struct Cli {
    /// Path to the project root (defaults to the current directory, searching upward for .tiny_ticket_cli.json)
    #[arg(long, global = true)]
    pub project_root: Option<PathBuf>,

    /// Emit machine-readable JSON
    #[arg(long, global = true)]
    pub json: bool,

    /// Show what would be done without calling the backend
    #[arg(long, global = true)]
    pub dry_run: bool,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Show the backend's supported operations
    Capabilities,
    /// Verify credentials and connectivity
    Check,
    /// Manage the global token configuration
    #[command(subcommand)]
    Config(ConfigCommand),
    /// Manage the project configuration
    #[command(subcommand)]
    Project(ProjectCommand),
    /// List tickets
    List(ListArgs),
    /// Create a ticket
    Create(CreateArgs),
    /// Create a sub-ticket (alias for `create --parent`)
    Subtask(SubtaskArgs),
    /// Upload attachments to an existing ticket
    Attach(AttachArgs),
    /// Add a comment to a ticket
    Comment(CommentArgs),
    /// Promote an existing ticket to an EPIC (backend-dependent)
    Promote(PromoteArgs),
    /// Update an existing ticket's description (markdown)
    Edit(EditArgs),
    /// List or apply a workflow status transition
    Transition(TransitionArgs),
    /// Show canonical/native ID mapping
    Id { raw: String },
}

#[derive(Subcommand, Debug)]
pub enum ConfigCommand {
    /// Create the global config template if it does not exist
    Init,
    /// Show config paths, project settings, and token presence
    Check,
}

#[derive(Subcommand, Debug)]
pub enum ProjectCommand {
    /// Create .tiny_ticket_cli.json in the current directory
    Init(ProjectInitArgs),
}

#[derive(Args, Debug)]
pub struct ProjectInitArgs {
    #[arg(long, value_enum)]
    pub system: SystemArg,
    #[arg(long)]
    pub prefix: String,
    #[arg(long)]
    pub force: bool,
}

#[derive(Args, Debug)]
pub struct ListArgs {
    #[arg(long)]
    pub status: Option<String>,
    #[arg(long, default_value_t = 20)]
    pub limit: usize,
    #[arg(long)]
    pub query: Option<String>,
}

#[derive(Args, Debug)]
pub struct CreateArgs {
    #[arg(long)]
    pub title: String,
    #[arg(long)]
    pub description: Option<String>,
    #[arg(long)]
    pub description_file: Option<PathBuf>,
    #[arg(long, value_enum, default_value = "task")]
    pub kind: KindArg,
    #[arg(long)]
    pub parent: Option<String>,
    #[arg(long)]
    pub label: Vec<String>,
    #[arg(long)]
    pub priority: Option<String>,
}

#[derive(Args, Debug)]
pub struct SubtaskArgs {
    #[arg(long)]
    pub parent: String,
    #[arg(long)]
    pub title: String,
    #[arg(long)]
    pub description: Option<String>,
    #[arg(long)]
    pub description_file: Option<PathBuf>,
    #[arg(long)]
    pub label: Vec<String>,
}

#[derive(Args, Debug)]
pub struct AttachArgs {
    pub id: String,
    #[arg(required = true)]
    pub files: Vec<PathBuf>,
}

#[derive(Args, Debug)]
pub struct CommentArgs {
    pub id: String,
    #[arg(long)]
    pub body: Option<String>,
    #[arg(long)]
    pub body_file: Option<PathBuf>,
}

#[derive(Args, Debug)]
pub struct PromoteArgs {
    pub id: String,
    #[arg(long, default_value = "epic")]
    pub to: String,
}

#[derive(Args, Debug)]
pub struct EditArgs {
    pub id: String,
    #[arg(long)]
    pub description: Option<String>,
    #[arg(long)]
    pub description_file: Option<PathBuf>,
}

#[derive(Args, Debug)]
pub struct TransitionArgs {
    pub id: String,
    /// Target status name (matches the transition name or the destination status)
    #[arg(long)]
    pub to: Option<String>,
    /// List the available transitions instead of applying one
    #[arg(long)]
    pub list: bool,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum SystemArg {
    Jira,
    Github,
    Gitlab,
}

impl SystemArg {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Jira => "jira",
            Self::Github => "github",
            Self::Gitlab => "gitlab",
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
pub enum KindArg {
    Task,
    Story,
    Bug,
    Epic,
    Subtask,
}

impl From<KindArg> for TicketKind {
    fn from(value: KindArg) -> Self {
        match value {
            KindArg::Task => TicketKind::Task,
            KindArg::Story => TicketKind::Story,
            KindArg::Bug => TicketKind::Bug,
            KindArg::Epic => TicketKind::Epic,
            KindArg::Subtask => TicketKind::Subtask,
        }
    }
}

pub fn run() -> i32 {
    match run_inner() {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("error: {error}");
            if matches!(error, Error::Unsupported(_)) {
                3
            } else {
                1
            }
        }
    }
}

fn run_inner() -> Result<()> {
    let cli = Cli::parse();

    if let Command::Config(command) = &cli.command {
        return handle_config(command);
    }
    if let Command::Project(command) = &cli.command {
        return handle_project(command);
    }

    let start = cli
        .project_root
        .clone()
        .unwrap_or_else(|| PathBuf::from("."));
    let (project, project_path) = config::find_project_config(&start)?;
    let (global, global_path) = config::load_global_config(None)?;
    if let Some(warning) = config::check_global_permissions(&global_path) {
        eprintln!("{warning}");
    }
    let backend = backend::build(&project, &global)?;
    let prefix = project.prefix().to_string();

    match &cli.command {
        Command::Capabilities => {
            let capabilities = backend.capabilities();
            if cli.json {
                print_json(&serde_json::json!({
                    "system": project.system(),
                    "project_config": project_path.display().to_string(),
                    "capabilities": capabilities,
                }))?;
            } else {
                println!("system: {}", backend.system_name());
                println!("project config: {}", project_path.display());
                println!("{:<18} {:?}", "create", capabilities.create);
                println!("{:<18} {:?}", "list", capabilities.list);
                println!("{:<18} {:?}", "attach", capabilities.attach);
                println!("{:<18} {:?}", "comment", capabilities.comment);
                println!(
                    "{:<18} {:?}",
                    "promote_to_epic", capabilities.promote_to_epic
                );
                println!(
                    "{:<18} {:?}",
                    "create_subticket", capabilities.create_subticket
                );
                println!(
                    "{:<18} {:?}",
                    "update_description", capabilities.update_description
                );
                println!("{:<18} {:?}", "transition", capabilities.transition);
            }
            Ok(())
        }
        Command::Check => {
            if cli.dry_run {
                println!(
                    "would check {} at {}",
                    backend.system_name(),
                    project_path.display()
                );
                return Ok(());
            }
            let message = backend.check()?;
            if cli.json {
                print_json(&serde_json::json!({
                    "system": backend.system_name(),
                    "ok": true,
                    "message": message,
                }))?;
            } else {
                println!("{message}");
            }
            Ok(())
        }
        Command::List(args) => {
            if cli.dry_run {
                println!(
                    "would list {} tickets (limit {})",
                    backend.system_name(),
                    args.limit
                );
                return Ok(());
            }
            let tickets = backend.list(&ListOptions {
                limit: args.limit,
                status: args.status.clone(),
                query: args.query.clone(),
            })?;
            if cli.json {
                print_json(&tickets)?;
            } else if tickets.is_empty() {
                println!("no tickets");
            } else {
                for ticket in &tickets {
                    println!(
                        "{:<10} {:<10} {:<10} {}",
                        ticket.id,
                        ticket.kind.as_deref().unwrap_or("-"),
                        ticket.status.as_deref().unwrap_or("-"),
                        ticket.title
                    );
                }
            }
            Ok(())
        }
        Command::Create(args) => {
            let ticket = NewTicket {
                title: args.title.clone(),
                description: read_optional_body(
                    args.description.clone(),
                    args.description_file.as_deref(),
                )?,
                kind: args.kind.into(),
                labels: args.label.clone(),
                priority: args.priority.clone(),
            };
            if cli.dry_run {
                println!(
                    "would create {} {:?} (parent: {:?})",
                    ticket.kind.as_str(),
                    ticket.title,
                    args.parent
                );
                return Ok(());
            }
            let created = match &args.parent {
                Some(parent) => {
                    let parent = TicketId::parse(parent, &prefix)?;
                    backend.create_subticket(&parent, &ticket)?
                }
                None => backend.create(&ticket)?,
            };
            print_created(&created, cli.json)
        }
        Command::Subtask(args) => {
            let parent = TicketId::parse(&args.parent, &prefix)?;
            let ticket = NewTicket {
                title: args.title.clone(),
                description: read_optional_body(
                    args.description.clone(),
                    args.description_file.as_deref(),
                )?,
                kind: TicketKind::Subtask,
                labels: args.label.clone(),
                priority: None,
            };
            if cli.dry_run {
                println!("would create subtask {:?} under {parent}", ticket.title);
                return Ok(());
            }
            let created = backend.create_subticket(&parent, &ticket)?;
            print_created(&created, cli.json)
        }
        Command::Attach(args) => {
            let id = TicketId::parse(&args.id, &prefix)?;
            if cli.dry_run {
                println!("would attach {} file(s) to {id}", args.files.len());
                return Ok(());
            }
            let attachments = backend.attach(&id, &args.files)?;
            if cli.json {
                print_json(&attachments)?;
            } else {
                for attachment in &attachments {
                    println!(
                        "attached {} -> {}",
                        attachment.filename,
                        attachment.url.as_deref().unwrap_or("(no URL)")
                    );
                }
            }
            Ok(())
        }
        Command::Comment(args) => {
            let id = TicketId::parse(&args.id, &prefix)?;
            let body = read_body(args.body.clone(), args.body_file.as_deref())?;
            if cli.dry_run {
                println!("would comment on {id}");
                return Ok(());
            }
            backend.comment(&id, &body)?;
            println!("commented on {id}");
            Ok(())
        }
        Command::Promote(args) => {
            let id = TicketId::parse(&args.id, &prefix)?;
            if !args.to.eq_ignore_ascii_case("epic") {
                return Err(Error::InvalidArgument(format!(
                    "only --to epic is supported, got {:?}",
                    args.to
                )));
            }
            if cli.dry_run {
                println!("would promote {id} to epic");
                return Ok(());
            }
            backend.promote_to_epic(&id)?;
            println!("promoted {id} to epic");
            Ok(())
        }
        Command::Edit(args) => {
            let id = TicketId::parse(&args.id, &prefix)?;
            let description =
                read_body(args.description.clone(), args.description_file.as_deref())?;
            if cli.dry_run {
                println!("would update description of {id}");
                return Ok(());
            }
            backend.update_description(&id, &description)?;
            if cli.json {
                print_json(&serde_json::json!({"id": id.canonical(), "updated": true}))?;
            } else {
                println!("updated description of {id}");
            }
            Ok(())
        }
        Command::Transition(args) => {
            let id = TicketId::parse(&args.id, &prefix)?;
            let to = transition_target(args)?;
            if let Some(to) = to {
                if cli.dry_run {
                    println!("would transition {id} to {to:?}");
                    return Ok(());
                }
                let applied = backend.transition(&id, &to)?;
                if cli.json {
                    print_json(&serde_json::json!({"id": id.canonical(), "status": applied}))?;
                } else {
                    println!("{id} -> {applied}");
                }
                return Ok(());
            }
            if cli.dry_run {
                println!("would list transitions of {id}");
                return Ok(());
            }
            let transitions = backend.list_transitions(&id)?;
            if cli.json {
                print_json(&transitions)?;
            } else if transitions.is_empty() {
                println!("no transitions available");
            } else {
                for name in &transitions {
                    println!("{name}");
                }
            }
            Ok(())
        }
        Command::Id { raw } => {
            let id = TicketId::parse(raw, &prefix)?;
            print_json(&serde_json::json!({
                "canonical": id.canonical(),
                "jira_key": id.jira_key(),
                "number": id.number,
                "prefix": id.prefix,
            }))
        }
        Command::Config(_) | Command::Project(_) => unreachable!(),
    }
}

fn transition_target(args: &TransitionArgs) -> Result<Option<String>> {
    if args.list && args.to.is_some() {
        return Err(Error::InvalidArgument(
            "use either --list or --to, not both".into(),
        ));
    }
    if args.list {
        return Ok(None);
    }
    let to = args
        .to
        .clone()
        .ok_or_else(|| Error::InvalidArgument("--to is required unless --list is given".into()))?;
    Ok(Some(to))
}

fn handle_config(command: &ConfigCommand) -> Result<()> {
    let path = config::global_config_path();
    match command {
        ConfigCommand::Init => {
            if path.exists() {
                return Err(Error::Config(format!(
                    "{} already exists; edit it instead",
                    path.display()
                )));
            }
            config::write_private_file(&path, config::global_config_template())?;
            println!("created {}", path.display());
            println!("edit it and add real tokens; keep it mode 0600");
            Ok(())
        }
        ConfigCommand::Check => {
            println!("global config: {}", path.display());
            if !path.exists() {
                println!("status: missing (run `ttc config init`)");
                return Ok(());
            }
            if let Some(warning) = config::check_global_permissions(&path) {
                println!("{warning}");
            } else {
                println!("permissions: ok");
            }
            let (global, _) = config::load_global_config(Some(&path))?;
            report_section(
                "jira",
                global.jira.as_ref().map(|jira| {
                    (
                        !jira.base_url.is_empty(),
                        Some(!jira.email.is_empty()),
                        !jira.api_token.is_empty(),
                    )
                }),
            );
            report_section(
                "github",
                global
                    .github
                    .as_ref()
                    .map(|github| (!github.api_url.is_empty(), None, !github.token.is_empty())),
            );
            report_section(
                "gitlab",
                global
                    .gitlab
                    .as_ref()
                    .map(|gitlab| (!gitlab.base_url.is_empty(), None, !gitlab.token.is_empty())),
            );
            Ok(())
        }
    }
}

fn report_section(name: &str, values: Option<(bool, Option<bool>, bool)>) {
    match values {
        None => println!("{name}: not configured"),
        Some((url, user, token)) => println!(
            "{name}: url={} user={} token={}",
            if url { "set" } else { "missing" },
            match user {
                Some(true) => "set",
                Some(false) => "missing",
                None => "n/a",
            },
            if token { "set" } else { "missing" }
        ),
    }
}

fn handle_project(command: &ProjectCommand) -> Result<()> {
    match command {
        ProjectCommand::Init(args) => {
            let path = std::env::current_dir()
                .map_err(|source| Error::Io {
                    path: PathBuf::from("."),
                    source,
                })?
                .join(config::PROJECT_CONFIG_FILE);
            if path.exists() && !args.force {
                return Err(Error::Config(format!(
                    "{} already exists; use --force to overwrite",
                    path.display()
                )));
            }
            let template = config::project_config_template(args.system.as_str(), &args.prefix)?;
            fs::write(&path, template).map_err(|source| Error::Io {
                path: path.clone(),
                source,
            })?;
            println!("created {}", path.display());
            Ok(())
        }
    }
}

fn read_optional_body(
    inline: Option<String>,
    file: Option<&std::path::Path>,
) -> Result<Option<String>> {
    match (inline, file) {
        (Some(_), Some(_)) => Err(Error::InvalidArgument(
            "use either inline text or a file, not both".into(),
        )),
        (Some(text), None) => Ok(Some(text)),
        (None, Some(path)) => Ok(Some(read_file(path)?)),
        (None, None) => Ok(None),
    }
}

fn read_body(inline: Option<String>, file: Option<&std::path::Path>) -> Result<String> {
    match read_optional_body(inline, file)? {
        Some(body) => Ok(body),
        None => {
            let mut buffer = String::new();
            std::io::stdin()
                .read_to_string(&mut buffer)
                .map_err(|source| Error::Io {
                    path: PathBuf::from("<stdin>"),
                    source,
                })?;
            if buffer.trim().is_empty() {
                return Err(Error::InvalidArgument(
                    "comment body is empty; pass --body, --body-file, or stdin".into(),
                ));
            }
            Ok(buffer)
        }
    }
}

fn read_file(path: &std::path::Path) -> Result<String> {
    fs::read_to_string(path).map_err(|source| Error::Io {
        path: path.to_path_buf(),
        source,
    })
}

fn print_json<T: Serialize>(value: &T) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

fn print_created(created: &crate::ticket::CreatedTicket, json: bool) -> Result<()> {
    if json {
        print_json(created)
    } else {
        println!("created {}", created.id);
        if let Some(url) = &created.url {
            println!("{url}");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: bool, to: Option<&str>) -> TransitionArgs {
        TransitionArgs {
            id: "ED-42".into(),
            to: to.map(str::to_string),
            list,
        }
    }

    #[test]
    fn transition_target_requires_to_or_list() {
        assert!(matches!(
            transition_target(&args(false, None)),
            Err(Error::InvalidArgument(_))
        ));
    }

    #[test]
    fn transition_target_rejects_list_with_to() {
        assert!(matches!(
            transition_target(&args(true, Some("Done"))),
            Err(Error::InvalidArgument(_))
        ));
    }

    #[test]
    fn transition_target_accepts_list_and_to() {
        assert!(matches!(transition_target(&args(true, None)), Ok(None)));
        assert!(matches!(
            transition_target(&args(false, Some("Done"))),
            Ok(Some(to)) if to == "Done"
        ));
    }
}
