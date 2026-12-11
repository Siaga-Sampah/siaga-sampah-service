use validator::Validate;

use crate::modules::identity::domain::{Identity, ProfileUpdate};
use crate::modules::identity::extractor::ActiveUser;
use crate::modules::identity::service as identity_service;
use crate::shared::auth::jwt::{Claims, encode_token};
use crate::shared::auth::password;
use crate::shared::error::AppError;
use crate::shared::qr::{QrError, QrPayload, QrType};
use crate::shared::role::Role;
use crate::state::AppState;

use super::dto::{
    AdminLoginData, AdminLoginRequest, QrLoginData, QrLoginRequest, UpdateProfileRequest,
    UserResponse,
};

pub async fn admin_login(
    state: &AppState,
    request: AdminLoginRequest,
) -> Result<AdminLoginData, AppError> {
    request.validate()?;

    let identifier = match (request.email.as_deref(), request.phone.as_deref()) {
        (Some(email), None) => email.trim(),
        (None, Some(phone)) => phone.trim(),
        _ => {
            return Err(AppError::Validation {
                message: "Data yang dikirim tidak valid.".to_owned(),
                details: Some(serde_json::json!({
                    "identifier": ["Isi salah satu: email atau nomor telepon."]
                })),
            });
        }
    };

    if identifier.is_empty() {
        return Err(AppError::Validation {
            message: "Data yang dikirim tidak valid.".to_owned(),
            details: Some(serde_json::json!({
                "identifier": ["Email atau nomor telepon wajib diisi."]
            })),
        });
    }

    let identity = identity_service::find_by_identifier(&state.pool, identifier)
        .await?
        .ok_or(AppError::NotFound)?;

    if identity.user.role != Role::Admin {
        return Err(invalid_credentials());
    }

    let password_hash = identity
        .user
        .password_hash
        .as_deref()
        .ok_or_else(invalid_credentials)?;

    if !password::verify_password(&request.password, password_hash)? {
        return Err(invalid_credentials());
    }

    if !identity.user.active {
        return Err(AppError::Forbidden);
    }

    let (access_token, expires_in) = issue_token(state, &identity)?;

    Ok(AdminLoginData {
        user: UserResponse::from_identity(&identity, &state.media),
        access_token,
        token_type: "Bearer".to_owned(),
        expires_in,
    })
}

pub async fn qr_login(state: &AppState, request: QrLoginRequest) -> Result<QrLoginData, AppError> {
    request.validate()?;

    if request.role == Role::Admin {
        return Err(AppError::AuthError {
            message: "Administrator harus login dengan email atau nomor telepon.".to_owned(),
        });
    }

    let payload: QrPayload =
        request
            .qr_code
            .parse()
            .map_err(|error: QrError| AppError::Validation {
                message: "Kode QR tidak valid.".to_owned(),
                details: Some(serde_json::json!({ "qr_code": [error.to_string()] })),
            })?;

    if payload.kind != expected_qr_type(request.role) {
        return Err(AppError::AuthError {
            message: qr_type_mismatch_message(request.role).to_owned(),
        });
    }

    let identity = identity_service::find_by_login_qr(&state.pool, payload.kind, payload.id)
        .await?
        .ok_or(AppError::NotFound)?;

    if !identity.user.active {
        return Err(AppError::Forbidden);
    }

    let is_new_user = identity.is_new_user();
    let (access_token, expires_in) = issue_token(state, &identity)?;

    Ok(QrLoginData {
        user: UserResponse::from_identity(&identity, &state.media),
        is_new_user,
        access_token,
        token_type: "Bearer".to_owned(),
        expires_in,
    })
}

pub fn get_me(active: &ActiveUser, media: &crate::shared::media::MediaUrl) -> UserResponse {
    UserResponse::from_identity(&active.identity, media)
}

pub async fn update_me(
    state: &AppState,
    active: &ActiveUser,
    request: UpdateProfileRequest,
) -> Result<UserResponse, AppError> {
    let photo_key = request
        .photo_key
        .map(|value| {
            value
                .map(|url| state.media.storage_key("photo_key", &url))
                .transpose()
        })
        .transpose()?;

    let identity = identity_service::update_profile(
        &state.pool,
        &active.identity,
        ProfileUpdate {
            name: request.name,
            address: request.address,
            family_count: request.family_count,
            photo_key,
        },
        active.user_id(),
    )
    .await?;

    Ok(UserResponse::from_identity(&identity, &state.media))
}

fn issue_token(state: &AppState, identity: &Identity) -> Result<(String, i64), AppError> {
    let claims = Claims::new(
        identity.user.id,
        identity.user.role,
        identity.area_id(),
        state.clock.now(),
        state.settings.jwt_ttl_seconds,
    );
    let token = encode_token(&claims, &state.settings.jwt_secret)?;

    Ok((token, state.settings.jwt_ttl_seconds))
}

fn expected_qr_type(role: Role) -> QrType {
    match role {
        Role::Leader => QrType::Leader,
        Role::Collector => QrType::Collector,
        Role::Resident => QrType::Resident,
        // Rejected before this point.
        Role::Admin => QrType::Area,
    }
}

fn qr_type_mismatch_message(role: Role) -> &'static str {
    match role {
        Role::Leader => "QR bukan LeaderID Ketua RT.",
        Role::Collector => "QR bukan CollectorID Petugas.",
        Role::Resident => "QR bukan ResidentID Warga.",
        Role::Admin => "Administrator tidak menggunakan QR login.",
    }
}

fn invalid_credentials() -> AppError {
    AppError::AuthError {
        message: "Username atau password salah.".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::{expected_qr_type, qr_type_mismatch_message};
    use crate::shared::qr::QrType;
    use crate::shared::role::Role;

    #[test]
    fn each_role_maps_to_its_login_qr_type() {
        assert_eq!(expected_qr_type(Role::Leader), QrType::Leader);
        assert_eq!(expected_qr_type(Role::Collector), QrType::Collector);
        assert_eq!(expected_qr_type(Role::Resident), QrType::Resident);
    }

    #[test]
    fn mismatch_messages_name_the_expected_qr() {
        assert!(qr_type_mismatch_message(Role::Leader).contains("LeaderID"));
        assert!(qr_type_mismatch_message(Role::Collector).contains("CollectorID"));
        assert!(qr_type_mismatch_message(Role::Resident).contains("ResidentID"));
    }
}
