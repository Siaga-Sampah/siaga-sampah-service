use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use crate::shared::qr::QrType;
use crate::shared::role::Role;

use super::domain::{
    AdminProfile, CollectorProfile, Identity, LeaderProfile, Profile, ProfileChanges,
    ResidentProfile, UserAccount,
};

const IDENTITY_SELECT: &str = r#"
SELECT
    u.id,
    r.code AS role,
    u.email,
    u.phone,
    u.active,
    u.password AS password_hash,
    COALESCE(ua.id, ul.id, ur.id, uc.id) AS profile_id,
    COALESCE(ul.area_id, ur.area_id, uc.area_id) AS area_id,
    COALESCE(ul.login_qr_id, ur.login_qr_id, uc.login_qr_id) AS login_qr_id,
    COALESCE(ua.name, ul.name, ur.name, uc.name) AS name,
    COALESCE(ua.photo_key, ul.photo_key, ur.photo_key, uc.photo_key) AS photo_key,
    ur.address,
    ur.family_count
FROM users u
JOIN roles r ON r.id = u.role_id AND r.deleted = false
LEFT JOIN user_admins ua ON ua.user_id = u.id AND ua.deleted = false
LEFT JOIN user_leaders ul ON ul.user_id = u.id AND ul.deleted = false
LEFT JOIN user_residents ur ON ur.user_id = u.id AND ur.deleted = false
LEFT JOIN user_collectors uc ON uc.user_id = u.id AND uc.deleted = false
WHERE u.deleted = false
"#;

#[derive(Debug, FromRow)]
struct IdentityRow {
    id: Uuid,
    role: String,
    email: Option<String>,
    phone: Option<String>,
    active: bool,
    password_hash: Option<String>,
    profile_id: Option<Uuid>,
    area_id: Option<Uuid>,
    login_qr_id: Option<Uuid>,
    name: Option<String>,
    photo_key: Option<String>,
    address: Option<String>,
    family_count: Option<i16>,
}

impl IdentityRow {
    fn into_identity(self) -> Option<Identity> {
        let role = Role::from_code(&self.role)?;
        let profile_id = self.profile_id?;

        let profile = match role {
            Role::Admin => Profile::Admin(AdminProfile {
                id: profile_id,
                name: self.name,
                photo_key: self.photo_key,
            }),
            Role::Leader => Profile::Leader(LeaderProfile {
                id: profile_id,
                area_id: self.area_id?,
                login_qr_id: self.login_qr_id?,
                name: self.name,
                photo_key: self.photo_key,
            }),
            Role::Resident => Profile::Resident(ResidentProfile {
                id: profile_id,
                area_id: self.area_id?,
                login_qr_id: self.login_qr_id?,
                name: self.name,
                photo_key: self.photo_key,
                address: self.address,
                family_count: self.family_count.unwrap_or(0),
            }),
            Role::Collector => Profile::Collector(CollectorProfile {
                id: profile_id,
                area_id: self.area_id?,
                login_qr_id: self.login_qr_id?,
                name: self.name,
                photo_key: self.photo_key,
            }),
        };

        Some(Identity {
            user: UserAccount {
                id: self.id,
                role,
                email: self.email,
                phone: self.phone,
                active: self.active,
                password_hash: self.password_hash,
            },
            profile,
        })
    }
}

pub async fn find_by_identifier(
    pool: &PgPool,
    identifier: &str,
) -> Result<Option<Identity>, sqlx::Error> {
    let sql = format!("{IDENTITY_SELECT} AND (u.email = $1 OR u.phone = $1) LIMIT 1");
    let row = sqlx::query_as::<_, IdentityRow>(sqlx::AssertSqlSafe(sql))
        .bind(identifier)
        .fetch_optional(pool)
        .await?;

    Ok(row.and_then(IdentityRow::into_identity))
}

pub async fn find_by_login_qr(
    pool: &PgPool,
    qr_type: QrType,
    qr_id: Uuid,
) -> Result<Option<Identity>, sqlx::Error> {
    let sql = format!(
        "{IDENTITY_SELECT} AND (
            ($1 = 'leader' AND ul.login_qr_id = $2) OR
            ($1 = 'collector' AND uc.login_qr_id = $2) OR
            ($1 = 'resident' AND ur.login_qr_id = $2)
        ) LIMIT 1"
    );
    let row = sqlx::query_as::<_, IdentityRow>(sqlx::AssertSqlSafe(sql))
        .bind(qr_type.as_str())
        .bind(qr_id)
        .fetch_optional(pool)
        .await?;

    Ok(row.and_then(IdentityRow::into_identity))
}

pub async fn find_by_id(pool: &PgPool, user_id: Uuid) -> Result<Option<Identity>, sqlx::Error> {
    let sql = format!("{IDENTITY_SELECT} AND u.id = $1 LIMIT 1");
    let row = sqlx::query_as::<_, IdentityRow>(sqlx::AssertSqlSafe(sql))
        .bind(user_id)
        .fetch_optional(pool)
        .await?;

    Ok(row.and_then(IdentityRow::into_identity))
}

pub async fn update_profile(
    pool: &PgPool,
    identity: &Identity,
    changes: &ProfileChanges,
    actor: Uuid,
) -> Result<(), sqlx::Error> {
    let profile_id = identity.profile_id();
    let actor = actor.to_string();

    match &identity.profile {
        Profile::Admin(_) => {
            sqlx::query(
                "UPDATE user_admins
                 SET name = CASE WHEN $2 THEN $3 ELSE name END,
                     photo_key = CASE WHEN $4 THEN $5 ELSE photo_key END,
                     modified_by = $6,
                     modified_at = now()
                 WHERE id = $1 AND deleted = false",
            )
            .bind(profile_id)
            .bind(changes.name.is_some())
            .bind(changes.name.clone().flatten())
            .bind(changes.photo_key.is_some())
            .bind(changes.photo_key.clone().flatten())
            .bind(&actor)
            .execute(pool)
            .await?;
        }
        Profile::Leader(_) => {
            sqlx::query(
                "UPDATE user_leaders
                 SET name = CASE WHEN $2 THEN $3 ELSE name END,
                     photo_key = CASE WHEN $4 THEN $5 ELSE photo_key END,
                     modified_by = $6,
                     modified_at = now()
                 WHERE id = $1 AND deleted = false",
            )
            .bind(profile_id)
            .bind(changes.name.is_some())
            .bind(changes.name.clone().flatten())
            .bind(changes.photo_key.is_some())
            .bind(changes.photo_key.clone().flatten())
            .bind(&actor)
            .execute(pool)
            .await?;
        }
        Profile::Collector(_) => {
            sqlx::query(
                "UPDATE user_collectors
                 SET name = CASE WHEN $2 THEN $3 ELSE name END,
                     photo_key = CASE WHEN $4 THEN $5 ELSE photo_key END,
                     modified_by = $6,
                     modified_at = now()
                 WHERE id = $1 AND deleted = false",
            )
            .bind(profile_id)
            .bind(changes.name.is_some())
            .bind(changes.name.clone().flatten())
            .bind(changes.photo_key.is_some())
            .bind(changes.photo_key.clone().flatten())
            .bind(&actor)
            .execute(pool)
            .await?;
        }
        Profile::Resident(_) => {
            sqlx::query(
                "UPDATE user_residents
                 SET name = CASE WHEN $2 THEN $3 ELSE name END,
                     address = CASE WHEN $4 THEN $5 ELSE address END,
                     family_count = CASE WHEN $6 THEN $7 ELSE family_count END,
                     photo_key = CASE WHEN $8 THEN $9 ELSE photo_key END,
                     modified_by = $10,
                     modified_at = now()
                 WHERE id = $1 AND deleted = false",
            )
            .bind(profile_id)
            .bind(changes.name.is_some())
            .bind(changes.name.clone().flatten())
            .bind(changes.address.is_some())
            .bind(changes.address.clone().flatten())
            .bind(changes.family_count.is_some())
            .bind(changes.family_count.unwrap_or(0))
            .bind(changes.photo_key.is_some())
            .bind(changes.photo_key.clone().flatten())
            .bind(&actor)
            .execute(pool)
            .await?;
        }
    }

    Ok(())
}

pub async fn find_role_id(
    conn: &mut PgConnection,
    code: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM roles WHERE code = $1 AND deleted = false")
        .bind(code)
        .fetch_optional(conn)
        .await
}

/// Creates the Leader user + profile for an Area in one statement.
pub async fn provision_leader(
    conn: &mut PgConnection,
    role_id: Uuid,
    area_id: Uuid,
    login_qr_id: Uuid,
    actor: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "WITH new_user AS (
            INSERT INTO users (role_id, created_by) VALUES ($1, $4) RETURNING id
         )
         INSERT INTO user_leaders (user_id, area_id, login_qr_id, created_by)
         SELECT id, $2, $3, $4 FROM new_user",
    )
    .bind(role_id)
    .bind(area_id)
    .bind(login_qr_id)
    .bind(actor)
    .execute(conn)
    .await?;

    Ok(())
}

/// Creates the Collector user + profile for an Area in one statement.
pub async fn provision_collector(
    conn: &mut PgConnection,
    role_id: Uuid,
    area_id: Uuid,
    login_qr_id: Uuid,
    actor: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "WITH new_user AS (
            INSERT INTO users (role_id, created_by) VALUES ($1, $4) RETURNING id
         )
         INSERT INTO user_collectors (user_id, area_id, login_qr_id, created_by)
         SELECT id, $2, $3, $4 FROM new_user",
    )
    .bind(role_id)
    .bind(area_id)
    .bind(login_qr_id)
    .bind(actor)
    .execute(conn)
    .await?;

    Ok(())
}
