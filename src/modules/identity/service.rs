use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::shared::error::AppError;
use crate::shared::qr::QrType;
use crate::shared::validation::validation_error;

use super::domain::{Identity, Profile, ProfileChanges, ProfileUpdate, ProvisionedStaff};
use super::repository;

pub async fn find_by_identifier(
    pool: &PgPool,
    identifier: &str,
) -> Result<Option<Identity>, AppError> {
    Ok(repository::find_by_identifier(pool, identifier).await?)
}

pub async fn find_by_login_qr(
    pool: &PgPool,
    qr_type: QrType,
    qr_id: Uuid,
) -> Result<Option<Identity>, AppError> {
    Ok(repository::find_by_login_qr(pool, qr_type, qr_id).await?)
}

pub async fn find_by_id(pool: &PgPool, user_id: Uuid) -> Result<Option<Identity>, AppError> {
    Ok(repository::find_by_id(pool, user_id).await?)
}

pub async fn update_profile(
    pool: &PgPool,
    identity: &Identity,
    update: ProfileUpdate,
    actor: Uuid,
) -> Result<Identity, AppError> {
    let changes = normalize(identity, update)?;

    if changes.is_empty() {
        return Ok(identity.clone());
    }

    repository::update_profile(pool, identity, &changes, actor).await?;

    repository::find_by_id(pool, identity.user.id)
        .await?
        .ok_or(AppError::NotFound)
}

fn normalize(identity: &Identity, update: ProfileUpdate) -> Result<ProfileChanges, AppError> {
    let name = update.name.map(|value| value.and_then(clean_optional));
    if let Some(Some(name)) = &name
        && name.chars().count() > 100
    {
        return Err(validation_error("name", "Nama maksimal 100 karakter."));
    }

    let photo_key = update.photo_key.map(|value| value.and_then(clean_optional));
    if let Some(Some(photo_key)) = &photo_key
        && photo_key.chars().count() > 255
    {
        return Err(validation_error(
            "photo_key",
            "Photo key maksimal 255 karakter.",
        ));
    }

    let (address, family_count) = if matches!(identity.profile, Profile::Resident(_)) {
        let address = update.address.map(|value| value.and_then(clean_optional));
        if let Some(Some(address)) = &address
            && address.chars().count() > 500
        {
            return Err(validation_error("address", "Alamat maksimal 500 karakter."));
        }

        let family_count = match update.family_count {
            None => None,
            Some(None) => Some(0),
            Some(Some(count)) if count >= 1 => Some(count),
            Some(Some(_)) => {
                return Err(validation_error(
                    "family_count",
                    "Jumlah keluarga minimal 1.",
                ));
            }
        };

        (address, family_count)
    } else {
        // Address and family count belong to resident profiles only.
        (None, None)
    };

    Ok(ProfileChanges {
        name,
        address,
        family_count,
        photo_key,
    })
}

/// Trims and turns an empty string into an explicit clear (`None`).
fn clean_optional(value: String) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_owned())
    }
}

/// Creates the Leader and Collector identities (users + profiles + login QRs) for a new Area.
pub async fn provision_area_staff(
    conn: &mut PgConnection,
    area_id: Uuid,
    actor: Uuid,
) -> Result<ProvisionedStaff, AppError> {
    let leader_role = repository::find_role_id(&mut *conn, "leader")
        .await?
        .ok_or_else(|| AppError::Unexpected(anyhow::anyhow!("leader role seed is missing")))?;
    let collector_role = repository::find_role_id(&mut *conn, "collector")
        .await?
        .ok_or_else(|| AppError::Unexpected(anyhow::anyhow!("collector role seed is missing")))?;

    let actor = actor.to_string();
    let leader_login_qr_id = Uuid::new_v4();
    let collector_login_qr_id = Uuid::new_v4();

    repository::provision_leader(&mut *conn, leader_role, area_id, leader_login_qr_id, &actor)
        .await?;
    repository::provision_collector(
        &mut *conn,
        collector_role,
        area_id,
        collector_login_qr_id,
        &actor,
    )
    .await?;

    Ok(ProvisionedStaff {
        leader_login_qr_id,
        collector_login_qr_id,
    })
}

/// Resolves a seeded role id or fails loudly if the role seed is missing.
pub async fn find_role_id(conn: &mut PgConnection, code: &str) -> Result<Uuid, AppError> {
    repository::find_role_id(&mut *conn, code)
        .await?
        .ok_or_else(|| AppError::Unexpected(anyhow::anyhow!("role seed is missing: {code}")))
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::normalize;
    use crate::modules::identity::domain::{
        AdminProfile, Identity, Profile, ProfileUpdate, ResidentProfile, UserAccount,
    };
    use crate::shared::role::Role;

    fn identity(profile: Profile, role: Role) -> Identity {
        Identity {
            user: UserAccount {
                id: Uuid::new_v4(),
                role,
                email: None,
                phone: None,
                active: true,
                password_hash: None,
            },
            profile,
        }
    }

    fn resident() -> Identity {
        identity(
            Profile::Resident(ResidentProfile {
                id: Uuid::new_v4(),
                area_id: Uuid::new_v4(),
                login_qr_id: Uuid::new_v4(),
                name: None,
                photo_key: None,
                address: None,
                family_count: 0,
            }),
            Role::Resident,
        )
    }

    #[test]
    fn resident_update_normalizes_empty_strings_and_family_count() {
        let update = ProfileUpdate {
            name: Some(Some("  Budi  ".to_owned())),
            address: Some(Some("   ".to_owned())),
            family_count: Some(None),
            photo_key: None,
        };

        let changes = normalize(&resident(), update).expect("valid update");

        assert_eq!(changes.name, Some(Some("Budi".to_owned())));
        assert_eq!(changes.address, Some(None));
        assert_eq!(changes.family_count, Some(0));
    }

    #[test]
    fn resident_family_count_must_be_positive_when_set() {
        let update = ProfileUpdate {
            family_count: Some(Some(0)),
            ..ProfileUpdate::default()
        };

        assert!(normalize(&resident(), update).is_err());
    }

    #[test]
    fn non_resident_address_fields_are_ignored() {
        let admin = identity(
            Profile::Admin(AdminProfile {
                id: Uuid::new_v4(),
                name: None,
                photo_key: None,
            }),
            Role::Admin,
        );
        let update = ProfileUpdate {
            address: Some(Some("Blok A".to_owned())),
            family_count: Some(Some(3)),
            ..ProfileUpdate::default()
        };

        let changes = normalize(&admin, update).expect("valid update");

        assert!(changes.address.is_none());
        assert!(changes.family_count.is_none());
    }
}
