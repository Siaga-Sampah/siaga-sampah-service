# API Contract — Resident Onboarding (`/v1/residents`)

> Shared conventions: [README.md](README.md). Leader-managed within its own Area (`FR-LEADER-002`, `OQ-012`).  
> **Revision**: the Leader creates both the `users` account and the `user_residents` profile in one transaction, then shares the `resident:` login QR. The Resident completes name/address/family count after scanning. No separate QR-pool table or endpoint.

## Endpoints

| Method | Path | Description | Roles |
| :--- | :--- | :--- | :--- |
| `GET` | `/v1/residents` | Registered residents of an Area | leader |
| `GET` | `/v1/residents/{user_id}` | Resident detail by `users.id` | leader |
| `POST` | `/v1/residents` | Generate account + profile + login QR | leader |
| `PATCH` | `/v1/residents/{user_id}` | Edit `name`, `family_count`, `address` | leader |
| `DELETE` | `/v1/residents/{user_id}` | Soft-delete resident | leader |

> A Resident reads/updates **their own** profile via `GET/PATCH /v1/auth/me` ([auth.md](auth.md)).

---

## Resident profile object

```json
{
  "id": "a3000000-0000-4000-8000-000000000009",
  "user_id": "30000000-0000-4000-8000-000000000009",
  "area_id": "a1000000-0000-4000-8000-000000000003",
  "login_qr": "resident:d1000000-0000-4000-8000-000000000009",
  "name": null,
  "photo_key": null,
  "address": null,
  "family_count": 0,
  "created_at": "2026-12-10T09:05:00+07:00"
}
```

`login_qr` is a convenience composition of `resident:<login_qr_id>`. The DB stores only `login_qr_id`.

---

## 1. `GET /v1/residents`

```http
GET /v1/residents?area_id=a1000000-0000-4000-8000-000000000003&page=1&per_page=20&search=Siti
Authorization: Bearer <access_token>
```

| Query param | Type | Required | Rule |
| :--- | :--- | :---: | :--- |
| `area_id` | UUID | yes | Must equal the Leader's profile `area_id`; else `403 permission_denied`. |
| `page`, `per_page` | integer | no | Defaults `1` / `20`. |
| `search` | string | no | Case-insensitive on `name` / `address`. |

### Response `200 OK`

```json
{
  "data": [
    {
      "id": "a3000000-0000-4000-8000-000000000001",
      "user_id": "30000000-0000-4000-8000-000000000001",
      "area_id": "a1000000-0000-4000-8000-000000000003",
      "login_qr": "resident:d1000000-0000-4000-8000-000000000001",
      "name": "Budi Santoso",
      "photo_key": null,
      "address": "Blok A2 No. 05",
      "family_count": 4,
      "created_at": "2026-12-01T07:00:00+07:00"
    }
  ],
  "meta": { "page": 1, "per_page": 20, "total": 5, "total_pages": 1 }
}
```

Sorted by `name` ascending. Residents whose profile is incomplete still appear (with `name: null`).

---

## 2. `GET /v1/residents/{user_id}`

```http
GET /v1/residents/30000000-0000-4000-8000-000000000001
Authorization: Bearer <access_token>
```

### Response `200 OK`

Resident profile object as above.

| HTTP | Code | Condition |
| :--- | :--- | :--- |
| `403` | `permission_denied` | Resident belongs to another Area. |
| `404` | `not_found` | Unknown, deleted, or not a resident. |

---

## 3. `POST /v1/residents`

Creates the `users` account (role `resident`, `active = true`) and its `user_residents` profile with an unassigned `login_qr_id`. No name or address is entered by the Leader here (`OQ-002`).

```http
POST /v1/residents
Authorization: Bearer <access_token>
Content-Type: application/json
```

```json
{
  "area_id": "a1000000-0000-4000-8000-000000000003"
}
```

### Response `201 Created`

```json
{
  "data": {
    "id": "a3000000-0000-4000-8000-000000000009",
    "user_id": "30000000-0000-4000-8000-000000000009",
    "area_id": "a1000000-0000-4000-8000-000000000003",
    "login_qr": "resident:d1000000-0000-4000-8000-000000000009",
    "name": null,
    "photo_key": null,
    "address": null,
    "family_count": 0,
    "created_at": "2026-12-10T09:05:00+07:00"
  }
}
```

### Rules & validation

- `area_id` is required and must be the Leader's own Area, else `403 permission_denied`; unknown → `404 not_found`.
- Both `users.id` and `user_residents.id` are generated server-side; `user_id` is never null.
- `login_qr_id` is a fresh UUID; `login_qr` is shown to the Leader to share offline.
- The same QR remains bound to this account for all later logins; no QR-pool endpoint is needed.
- Repeating this call creates a **new** resident; use `Idempotency-Key` for retrying clients.

### Errors

| HTTP | Code | Condition |
| :--- | :--- | :--- |
| `400` | `validation_error` | Missing/invalid `area_id`. |
| `403` | `permission_denied` | Area outside Leader scope. |
| `404` | `not_found` | Area unknown. |

---

## 4. `PATCH /v1/residents/{user_id}`

Edits only `name`, `family_count`, `address`, and `photo_key` (`OQ-012`). No `nik_kk`, `phone`, or role fields in MVP.

```http
PATCH /v1/residents/30000000-0000-4000-8000-000000000001
Authorization: Bearer <access_token>
Content-Type: application/json
```

```json
{
  "name": "Budi Santoso",
  "family_count": 5,
  "address": "Blok A2 No. 05"
}
```

### Response `200 OK`

Updated resident profile object.

### Rules & validation

| Field | Type | Rule |
| :--- | :--- | :--- |
| `name` | string \| null | Trimmed. |
| `address` | string \| null | Trimmed. |
| `family_count` | integer \| null | If provided, must be `>= 1`. `0` means "not set". |
| `photo_key` | string \| null | Object-storage filename with extension. |

- Omitted fields unchanged; explicit `null` clears.
- `id`, `user_id`, `area_id`, `login_qr` are read-only.
- The Resident can edit the same fields on their own profile via `PATCH /v1/auth/me`.

### Errors

| HTTP | Code | Condition |
| :--- | :--- | :--- |
| `400` | `validation_error` | `family_count < 1`. |
| `403` | `permission_denied` | Resident outside Leader's Area. |
| `404` | `not_found` | Unknown resident. |

---

## 5. `DELETE /v1/residents/{user_id}`

Soft-deletes the user and profile.

```http
DELETE /v1/residents/30000000-0000-4000-8000-000000000001
Authorization: Bearer <access_token>
```

### Response `204 No Content`

| HTTP | Code | Condition |
| :--- | :--- | :--- |
| `403` | `permission_denied` | Resident outside Leader's Area. |
| `404` | `not_found` | Unknown resident. |
| `409` | `conflict` | Resident still referenced by pickup requests, dues, or handovers. |

---

## 6. Onboarding sequence

```mermaid
sequenceDiagram
    participant L as Leader
    participant API as API
    participant R as Resident
    L->>API: POST /v1/residents {area_id}
    API-->>L: 201 {user_id, login_qr: "resident:<uuid>"}
    L->>R: share QR offline
    R->>API: POST /v1/auth/qr/login {qr_code, role:"resident"}
    API-->>R: 200 {user.profile_complete:false, access_token}
    R->>API: PATCH /v1/auth/me {name, address, family_count}
    API-->>R: 200 {profile_complete:true}
    L->>API: GET /v1/residents?area_id=...
    API-->>L: 200 resident now listed with complete data
```
