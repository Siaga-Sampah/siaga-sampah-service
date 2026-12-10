use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Admin,
    Leader,
    Resident,
    Collector,
}

impl Role {
    pub const ALL: [Self; 4] = [Self::Admin, Self::Leader, Self::Resident, Self::Collector];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::Leader => "leader",
            Self::Resident => "resident",
            Self::Collector => "collector",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|role| role.as_str() == code)
    }

    pub const fn is_admin(self) -> bool {
        matches!(self, Self::Admin)
    }
}

#[cfg(test)]
mod tests {
    use super::Role;

    #[test]
    fn code_roundtrip() {
        for role in Role::ALL {
            assert_eq!(Role::from_code(role.as_str()), Some(role));
        }
        assert_eq!(Role::from_code("unknown"), None);
    }
}
