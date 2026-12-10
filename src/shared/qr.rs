use std::{fmt, str::FromStr};

use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QrType {
    Area,
    Leader,
    Collector,
    Resident,
}

impl QrType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Area => "area",
            Self::Leader => "leader",
            Self::Collector => "collector",
            Self::Resident => "resident",
        }
    }
}

impl FromStr for QrType {
    type Err = QrError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "area" => Ok(Self::Area),
            "leader" => Ok(Self::Leader),
            "collector" => Ok(Self::Collector),
            "resident" => Ok(Self::Resident),
            other => Err(QrError::UnsupportedType(other.to_owned())),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QrPayload {
    pub kind: QrType,
    pub id: Uuid,
}

impl FromStr for QrPayload {
    type Err = QrError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let (kind, id) = value.split_once(':').ok_or(QrError::Format)?;
        let kind = kind.parse()?;
        let id = Uuid::parse_str(id).map_err(|_| QrError::InvalidId)?;
        Ok(Self { kind, id })
    }
}

impl fmt::Display for QrPayload {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.kind.as_str(), self.id)
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum QrError {
    #[error("QR must use the <type>:<uuid> format")]
    Format,
    #[error("unsupported QR type: {0}")]
    UnsupportedType(String),
    #[error("QR id must be a UUID")]
    InvalidId,
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::{QrError, QrPayload, QrType};

    #[test]
    fn parses_and_renders_a_leader_qr() {
        let id = Uuid::new_v4();
        let payload: QrPayload = format!("leader:{id}").parse().expect("valid QR");

        assert_eq!(payload.kind, QrType::Leader);
        assert_eq!(payload.id, id);
        assert_eq!(payload.to_string(), format!("leader:{id}"));
    }

    #[test]
    fn rejects_unknown_type() {
        let result: Result<QrPayload, _> = format!("operation:{}", Uuid::new_v4()).as_str().parse();
        assert_eq!(
            result.expect_err("must fail"),
            QrError::UnsupportedType("operation".to_owned())
        );
    }

    #[test]
    fn rejects_malformed_payloads() {
        assert_eq!(
            "leader".parse::<QrPayload>().expect_err("no id"),
            QrError::Format
        );
        assert_eq!(
            "leader:not-a-uuid"
                .parse::<QrPayload>()
                .expect_err("bad id"),
            QrError::InvalidId
        );
    }
}
