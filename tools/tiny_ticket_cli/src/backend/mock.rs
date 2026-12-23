use std::path::PathBuf;
use std::sync::Mutex;

use crate::error::Result;
use crate::id::TicketId;
use crate::ticket::{
    Attachment, Capabilities, Capability, CreatedTicket, NewTicket, Ticket, TicketKind,
};

use super::{ListOptions, TicketSystem};

pub struct MockBackend {
    prefix: String,
    tickets: Mutex<Vec<Ticket>>,
}

impl MockBackend {
    pub fn new(prefix: &str) -> Self {
        Self {
            prefix: prefix.into(),
            tickets: Mutex::new(Vec::new()),
        }
    }
}

impl TicketSystem for MockBackend {
    fn system_name(&self) -> &'static str {
        "mock"
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities {
            create: Capability::Native,
            list: Capability::Native,
            attach: Capability::Native,
            comment: Capability::Native,
            promote_to_epic: Capability::Native,
            create_subticket: Capability::Native,
            update_description: Capability::Native,
            transition: Capability::Native,
        }
    }

    fn check(&self) -> Result<String> {
        Ok("mock backend ready".into())
    }

    fn create(&self, ticket: &NewTicket) -> Result<CreatedTicket> {
        let mut tickets = self.tickets.lock().unwrap();
        let number = tickets.len() as u32 + 1;
        let id = TicketId {
            prefix: self.prefix.clone(),
            number,
        };
        tickets.push(Ticket {
            id: id.canonical(),
            native_key: number.to_string(),
            title: ticket.title.clone(),
            status: Some("open".into()),
            kind: Some(ticket.kind.as_str().into()),
            url: None,
            updated: None,
        });
        Ok(CreatedTicket::new(&id, number.to_string(), None))
    }

    fn create_subticket(&self, _parent: &TicketId, ticket: &NewTicket) -> Result<CreatedTicket> {
        self.create(ticket)
    }

    fn list(&self, _options: &ListOptions) -> Result<Vec<Ticket>> {
        Ok(self.tickets.lock().unwrap().clone())
    }

    fn attach(&self, _id: &TicketId, files: &[PathBuf]) -> Result<Vec<Attachment>> {
        Ok(files
            .iter()
            .map(|file| Attachment {
                filename: file
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("attachment")
                    .to_string(),
                url: None,
                note: None,
            })
            .collect())
    }

    fn comment(&self, _id: &TicketId, _body: &str) -> Result<()> {
        Ok(())
    }

    fn update_description(&self, _id: &TicketId, _description: &str) -> Result<()> {
        Ok(())
    }

    fn list_transitions(&self, _id: &TicketId) -> Result<Vec<String>> {
        Ok(vec![
            "Open".to_string(),
            "In Progress".to_string(),
            "Done".to_string(),
        ])
    }

    fn transition(&self, _id: &TicketId, to: &str) -> Result<String> {
        Ok(to.to_string())
    }

    fn promote_to_epic(&self, _id: &TicketId) -> Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ticket(title: &str) -> NewTicket {
        NewTicket {
            title: title.into(),
            description: Some("body".into()),
            kind: TicketKind::Task,
            labels: vec![],
            priority: None,
        }
    }

    #[test]
    fn creates_and_lists() {
        let backend = MockBackend::new("ED");
        let created = backend.create(&ticket("first")).unwrap();
        assert_eq!(created.id, "ED0001");
        let tickets = backend.list(&ListOptions::default()).unwrap();
        assert_eq!(tickets.len(), 1);
        assert_eq!(tickets[0].title, "first");
    }
}
