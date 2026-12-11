use uuid::Uuid;

use crate::shared::role::Role;

/// A user account plus its single role profile.
#[derive(Debug, Clone)]
pub struct Identity {
    pub user: UserAccount,
    pub profile: Profile,
}

#[derive(Debug, Clone)]
pub struct UserAccount {
    pub id: Uuid,
    pub role: Role,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub active: bool,
    pub password_hash: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Profile {
    Admin(AdminProfile),
    Leader(LeaderProfile),
    Resident(ResidentProfile),
    Collector(CollectorProfile),
}

#[derive(Debug, Clone)]
pub struct AdminProfile {
    pub id: Uuid,
    pub name: Option<String>,
    pub photo_key: Option<String>,
}

#[derive(Debug, Clone)]
pub struct LeaderProfile {
    pub id: Uuid,
    pub area_id: Uuid,
    pub login_qr_id: Uuid,
    pub name: Option<String>,
    pub photo_key: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ResidentProfile {
    pub id: Uuid,
    pub area_id: Uuid,
    pub login_qr_id: Uuid,
    pub name: Option<String>,
    pub photo_key: Option<String>,
    pub address: Option<String>,
    pub family_count: i16,
}

#[derive(Debug, Clone)]
pub struct CollectorProfile {
    pub id: Uuid,
    pub area_id: Uuid,
    pub login_qr_id: Uuid,
    pub name: Option<String>,
    pub photo_key: Option<String>,
}

impl Identity {
    pub fn profile_id(&self) -> Uuid {
        match &self.profile {
            Profile::Admin(profile) => profile.id,
            Profile::Leader(profile) => profile.id,
            Profile::Resident(profile) => profile.id,
            Profile::Collector(profile) => profile.id,
        }
    }

    pub fn area_id(&self) -> Option<Uuid> {
        match &self.profile {
            Profile::Admin(_) => None,
            Profile::Leader(profile) => Some(profile.area_id),
            Profile::Resident(profile) => Some(profile.area_id),
            Profile::Collector(profile) => Some(profile.area_id),
        }
    }

    pub fn resident_profile(&self) -> Option<&ResidentProfile> {
        match &self.profile {
            Profile::Resident(profile) => Some(profile),
            _ => None,
        }
    }

    pub fn name(&self) -> Option<&str> {
        match &self.profile {
            Profile::Admin(profile) => profile.name.as_deref(),
            Profile::Leader(profile) => profile.name.as_deref(),
            Profile::Resident(profile) => profile.name.as_deref(),
            Profile::Collector(profile) => profile.name.as_deref(),
        }
    }

    /// Admin is always complete; other roles need a name, and residents also need an address.
    pub fn profile_complete(&self) -> bool {
        match &self.profile {
            Profile::Admin(_) => true,
            Profile::Leader(profile) => is_present(profile.name.as_deref()),
            Profile::Collector(profile) => is_present(profile.name.as_deref()),
            Profile::Resident(profile) => {
                is_present(profile.name.as_deref()) && is_present(profile.address.as_deref())
            }
        }
    }

    /// A user who has never set a name is still considered new.
    pub fn is_new_user(&self) -> bool {
        !is_present(self.name())
    }
}

fn is_present(value: Option<&str>) -> bool {
    value.is_some_and(|value| !value.trim().is_empty())
}

/// Incoming profile update; the outer option is "field was sent", the inner is its value.
#[derive(Debug, Default, Clone)]
pub struct ProfileUpdate {
    pub name: Option<Option<String>>,
    pub address: Option<Option<String>>,
    pub family_count: Option<Option<i16>>,
    pub photo_key: Option<Option<String>>,
}

/// Normalized changes ready for the repository.
#[derive(Debug, Default, Clone)]
pub struct ProfileChanges {
    pub name: Option<Option<String>>,
    pub address: Option<Option<String>>,
    /// `Some(0)` clears the value; otherwise it is a positive count.
    pub family_count: Option<i16>,
    pub photo_key: Option<Option<String>>,
}

impl ProfileChanges {
    pub fn is_empty(&self) -> bool {
        self.name.is_none()
            && self.address.is_none()
            && self.family_count.is_none()
            && self.photo_key.is_none()
    }
}

/// Staff identities generated together with a new Area.
#[derive(Debug, Clone, Copy)]
pub struct ProvisionedStaff {
    pub leader_login_qr_id: Uuid,
    pub collector_login_qr_id: Uuid,
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::{AdminProfile, Identity, Profile, ResidentProfile, UserAccount};
    use crate::shared::role::Role;

    fn user() -> UserAccount {
        UserAccount {
            id: Uuid::new_v4(),
            role: Role::Resident,
            email: None,
            phone: None,
            active: true,
            password_hash: None,
        }
    }

    fn resident(name: Option<&str>, address: Option<&str>) -> Identity {
        Identity {
            user: user(),
            profile: Profile::Resident(ResidentProfile {
                id: Uuid::new_v4(),
                area_id: Uuid::new_v4(),
                login_qr_id: Uuid::new_v4(),
                name: name.map(str::to_owned),
                photo_key: None,
                address: address.map(str::to_owned),
                family_count: 0,
            }),
        }
    }

    #[test]
    fn resident_completion_requires_name_and_address() {
        assert!(!resident(Some("Budi"), None).profile_complete());
        assert!(!resident(None, Some("Blok A")).profile_complete());
        assert!(resident(Some("Budi"), Some("Blok A")).profile_complete());
    }

    #[test]
    fn admin_is_always_complete() {
        let identity = Identity {
            user: user(),
            profile: Profile::Admin(AdminProfile {
                id: Uuid::new_v4(),
                name: None,
                photo_key: None,
            }),
        };

        assert!(identity.profile_complete());
    }

    #[test]
    fn new_user_means_no_name_yet() {
        assert!(resident(None, None).is_new_user());
        assert!(!resident(Some("Budi"), None).is_new_user());
    }
}
