# API Contract — Authentication & Profile (`/v1/auth`)

> Shared conventions: [README.md](README.md). Domain source: `AuthRepository`, `UserProfile`, `Role`, `QrPayload`.  
> **Revision**: Admin logs in with `email`+`password` or `phone`+`password` (no `username`). Roles have separate profile rows; QR login payloads are `<type>:<uuid>` with type `leader` / `collector` / `resident`.

## Endpoints

| Method | Path | Description | Auth | Roles |
| :--- | :--- | :--- | :--- | :--- |
| `POST` | `/v1/auth/admin/login` | Email or phone + password | Public | — |
| `POST` | `/v1/auth/qr/login` | QR sign-in for Leader, Collector, Resident | Public | — |
| `GET` | `/v1/auth/me` | Current signed-in user + profile | Bearer | all |
| `PATCH` | `/v1/auth/me` | Update own profile | Bearer | all |
| `POST` | `/v1/auth/logout` | Revoke current token | Bearer | all |

---

## User object (canonical shape)

```json
{
  "id": "20000000-0000-4000-8000-000000000001",
  "role": "leader",
  "email": null,
  "phone": null,
  "active": true,
  "profile": {
    "id": "a2000000-0000-4000-8000-000000000001",
    "user_id": "20000000-0000-4000-8000-000000000001",
    "area_id": "a1000000-0000-4000-8000-000000000003",
    "login_qr_id": "b2000000-0000-4000-8000-000000000001",
    "name": "Hendra Wijaya",
    "photo_key": null
  },
  "profile_complete": true
}
```

`profile` fields by role:

| Role | Fields |
| :--- | :--- |
| `admin` | `id`, `user_id`, `name`, `photo_key` |
| `leader` | `id`, `user_id`, `area_id`, `login_qr_id`, `name`, `photo_key` |
| `collector` | `id`, `user_id`, `area_id`, `login_qr_id`, `name`, `photo_key` |
| `resident` | `id`, `user_id`, `area_id`, `login_qr_id`, `name`, `photo_key`, `address`, `family_count` |

`profile_complete` is derived: `name` non-empty, plus `address` non-empty for Resident. Admin is always complete.

---

## 1. `POST /v1/auth/admin/login`

Admin may authenticate with **either** `email`+`password` **or** `phone`+`password`. Exactly one identifier must be supplied.

### Request A — email

```http
POST /v1/auth/admin/login
Content-Type: application/json
```

```json
{
  "email": "admin@siaga-sampah.id",
  "password": "admin"
}
```

### Request B — phone

```json
{
  "phone": "081234567890",
  "password": "admin"
}
```

### Response `200 OK`

```json
{
  "data": {
    "user": {
      "id": "20000000-0000-4000-8000-000000000000",
      "role": "admin",
      "email": "admin@siaga-sampah.id",
      "phone": null,
      "active": true,
      "profile": {
        "id": "a2000000-0000-4000-8000-000000000000",
        "user_id": "20000000-0000-4000-8000-000000000000",
        "name": "Super Admin",
        "photo_key": null
      },
      "profile_complete": true
    },
    "access_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
    "token_type": "Bearer",
    "expires_in": 86400
  }
}
```

### Rules & validation

| Field | Type | Required | Rule |
| :--- | :--- | :---: | :--- |
| `email` | string | conditional | Supply alone or with `password`; must be a valid email; trimmed. |
| `phone` | string | conditional | Supply alone or with `password`; trimmed. |
| `password` | string | yes | Must not be empty; compared against the stored hash; never returned in JSON. |

- Supplying both `email` and `phone`, or neither → `400 validation_error`.
- `users.active = false` → `403 permission_denied`.
- Admin cannot use QR login (`401 auth_error`).

### Errors

| HTTP | Code | Condition |
| :--- | :--- | :--- |
| `400` | `validation_error` | Missing identifier/password, both identifiers, bad email format. |
| `401` | `auth_error` | Wrong credentials: `Username atau password salah.` (UI copy kept for MVP). |
| `403` | `permission_denied` | Account inactive. |
| `404` | `not_found` | Admin account missing. |

---

## 2. `POST /v1/auth/qr/login`

Scans a role login QR. QR format is `<type>:<uuid>`; the QR type must match `role`.

### Request — Leader

```json
{
  "qr_code": "leader:b2000000-0000-4000-8000-000000000001",
  "role": "leader"
}
```

### Request — Collector

```json
{
  "qr_code": "collector:c2000000-0000-4000-8000-000000000003",
  "role": "collector"
}
```

### Request — Resident (first login)

```json
{
  "qr_code": "resident:d1000000-0000-4000-8000-000000000009",
  "role": "resident"
}
```

### Response `200 OK`

```json
{
  "data": {
    "user": {
      "id": "30000000-0000-4000-8000-000000000009",
      "role": "resident",
      "email": null,
      "phone": null,
      "active": true,
      "profile": {
        "id": "a3000000-0000-4000-8000-000000000009",
        "user_id": "30000000-0000-4000-8000-000000000009",
        "area_id": "a1000000-0000-4000-8000-000000000003",
        "login_qr_id": "d1000000-0000-4000-8000-000000000009",
        "name": null,
        "photo_key": null,
        "address": null,
        "family_count": 0
      },
      "profile_complete": false
    },
    "is_new_user": true,
    "access_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
    "token_type": "Bearer",
    "expires_in": 86400
  }
}
```

### Rules & validation

| `role` | Required QR type | Behavior |
| :--- | :--- | :--- |
| `leader` | `leader` | Resolves `user_leaders.login_qr_id`; QR was issued by Admin. |
| `collector` | `collector` | Resolves `user_collectors.login_qr_id`; QR was issued by Admin. |
| `resident` | `resident` | Resolves `user_residents.login_qr_id`; QR was issued by Leader. Name/address are still `null` on first login. |
| `admin` | — | Rejected with `401 auth_error`. |

- `qr_code` must match `^(leader|collector|resident|area):[0-9a-f-]{36}$`.
- Type mismatch → `401 auth_error` (e.g. `QR bukan ResidentID Warga.`).
- A login QR is single-use per account but remains bound to that account; subsequent logins with the same QR succeed.
- First-time Resident has `profile_complete: false` and must call `PATCH /v1/auth/me` before other endpoints (`403 permission_denied` otherwise).
- `leader` type must exist in `QrPayloadType` (`area`, `collector`, `resident`, `operation` today).

### Errors

| HTTP | Code | Condition |
| :--- | :--- | :--- |
| `400` | `validation_error` | Malformed QR payload. |
| `401` | `auth_error` | Wrong QR type or `role: "admin"`. |
| `403` | `permission_denied` | Account/profile incomplete or inactive. |
| `404` | `not_found` | QR not assigned to an account. |

---

## 3. `GET /v1/auth/me`

Returns the user resolved from the Bearer token; no ID accepted.

```http
GET /v1/auth/me
Authorization: Bearer <access_token>
```

Response: canonical user object (§ User object).

---

## 4. `PATCH /v1/auth/me`

Updates the caller's **own profile**. Omitted fields are unchanged; `null` clears a value.

### Request

```http
PATCH /v1/auth/me
Authorization: Bearer <access_token>
Content-Type: application/json
```

```json
{
  "name": "Budi Santoso",
  "address": "Blok A2 No. 05",
  "family_count": 4,
  "photo_key": "avatar-budi.png"
}
```

### Response `200 OK`

Canonical user object with updated values.

### Rules & validation

| Field | Type | Rule |
| :--- | :--- | :--- |
| `name` | string \| null | Trimmed. Required for profile completion. |
| `address` | string \| null | Resident only. Required for resident profile completion. |
| `family_count` | integer \| null | Resident only. If provided, must be `>= 1`. |
| `photo_key` | string \| null | Object-storage filename with extension. |

- `role`, `area_id`, `id`, `email`, `phone`, `active` are read-only and ignored.
- Leader/Collector name is set here after QR sign-in (`OQ-007`).
- `family_count = 0` means "not set" (DB default); validation only applies when provided.

### Errors

| HTTP | Code | Condition |
| :--- | :--- | :--- |
| `400` | `validation_error` | `family_count < 1` or empty body. |
| `401` | `unauthorized` | Missing/expired token. |
| `403` | `permission_denied` | Account inactive. |

---

## 5. `POST /v1/auth/logout`

Revokes the presented token. Client clears local storage.

```http
POST /v1/auth/logout
Authorization: Bearer <access_token>
```

### Response `204 No Content`

Repeating logout with a revoked token is idempotent (`204`).
