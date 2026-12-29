use crate::error::{Error, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TicketId {
    pub prefix: String,
    pub number: u32,
}

impl TicketId {
    pub fn parse(raw: &str, expected_prefix: &str) -> Result<Self> {
        let expected = expected_prefix.trim().to_ascii_uppercase();
        if expected.is_empty() {
            return Err(Error::Config("project prefix is empty".into()));
        }
        if !expected
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Err(Error::Config(format!(
                "invalid project prefix {expected:?}; use ASCII letters, digits, or _"
            )));
        }

        let raw = raw.trim();
        if raw.is_empty() {
            return Err(Error::InvalidId("empty id".into()));
        }

        let without_hash = raw.strip_prefix('#').unwrap_or(raw);
        let (prefix, digits) = if let Some((prefix, number)) = without_hash.rsplit_once('-') {
            (prefix, number)
        } else {
            let split = without_hash
                .find(|c: char| c.is_ascii_digit())
                .ok_or_else(|| Error::InvalidId(format!("{raw:?} has no number")))?;
            (&without_hash[..split], &without_hash[split..])
        };

        let prefix = if prefix.trim().is_empty() {
            expected.clone()
        } else {
            prefix.trim().to_ascii_uppercase()
        };

        if prefix != expected {
            return Err(Error::InvalidId(format!(
                "{raw:?} uses prefix {prefix:?}, but this project expects {expected:?}"
            )));
        }

        let digits = digits.trim();
        if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
            return Err(Error::InvalidId(format!(
                "{raw:?} has a non-numeric number"
            )));
        }

        let number: u32 = digits
            .parse()
            .map_err(|_| Error::InvalidId(format!("{raw:?} number is too large")))?;
        if number == 0 {
            return Err(Error::InvalidId(format!(
                "{raw:?} number must be greater than 0"
            )));
        }
        if number > 9999 {
            return Err(Error::InvalidId(format!(
                "{raw:?} number exceeds the 4-digit local ID range (max 9999)"
            )));
        }

        Ok(Self { prefix, number })
    }

    pub fn canonical(&self) -> String {
        format!("{}{:04}", self.prefix, self.number)
    }

    pub fn jira_key(&self) -> String {
        format!("{}-{}", self.prefix, self.number)
    }

    pub fn number_string(&self) -> String {
        self.number.to_string()
    }
}

impl std::fmt::Display for TicketId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.canonical())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_all_common_forms() {
        for raw in ["ED-42", "ED0042", "#42", "42", "ed-42"] {
            let id = TicketId::parse(raw, "ED").unwrap();
            assert_eq!(id.canonical(), "ED0042");
            assert_eq!(id.jira_key(), "ED-42");
        }
    }

    #[test]
    fn rejects_foreign_prefix() {
        assert!(TicketId::parse("GH-42", "ED").is_err());
    }

    #[test]
    fn rejects_zero_and_non_numeric() {
        assert!(TicketId::parse("ED-0", "ED").is_err());
        assert!(TicketId::parse("ED-x", "ED").is_err());
    }

    #[test]
    fn rejects_more_than_four_digits() {
        assert!(TicketId::parse("ED-10000", "ED").is_err());
    }
}
