# API Endpoint Index

Complete endpoint surface and authentication summary. Shared conventions, errors, and state machines are in [README.md](README.md); the data model is in [../database/erd.md](../database/erd.md).

## API Surface

Base path: `/v1`. All endpoints except the two login endpoints require `Authorization: Bearer <access_token>`.

### Authentication & profile

| Method | Path | Description | Roles |
| :--- | :--- | :--- | :--- |
| `POST` | `/v1/auth/admin/login` | Email **or** phone + password | public |
| `POST` | `/v1/auth/qr/login` | QR sign-in (`leader:`, `collector:`, `resident:`) | public |
| `GET` | `/v1/auth/me` | Current user + role profile | all |
| `PATCH` | `/v1/auth/me` | Update own profile | all |
| `POST` | `/v1/auth/logout` | Revoke the presented token | all |

### Areas (RT)

| Method | Path | Description | Roles |
| :--- | :--- | :--- | :--- |
| `GET` | `/v1/areas` | Searchable, paginated Area list | admin |
| `GET` | `/v1/areas/{id}` | Area detail | admin |
| `GET` | `/v1/areas/validate` | Validate an `area:` QR and resolve its Area | admin |
| `POST` | `/v1/areas` | Create Area + Leader/Collector profiles + login QRs | admin |
| `PATCH` | `/v1/areas/{id}` | Edit Area fields / `active` | admin |
| `DELETE` | `/v1/areas/{id}` | Soft-delete Area | admin |
| `POST` | `/v1/areas/{id}/qr/regenerate` | Regenerate the Area QR | admin |

### Residents

| Method | Path | Description | Roles |
| :--- | :--- | :--- | :--- |
| `GET` | `/v1/residents` | Registered residents of an Area | leader |
| `GET` | `/v1/residents/{user_id}` | Resident detail by `users.id` | leader |
| `POST` | `/v1/residents` | Create account + profile + login QR | leader |
| `PATCH` | `/v1/residents/{user_id}` | Edit `name`, `family_count`, `address` | leader |
| `DELETE` | `/v1/residents/{user_id}` | Soft-delete resident | leader |

### Pickup requests

| Method | Path | Description | Roles |
| :--- | :--- | :--- | :--- |
| `GET` | `/v1/pickup-requests` | Filter Area requests by date/status | admin, leader |
| `GET` | `/v1/pickup-requests/mine` | Caller's own requests | resident |
| `GET` | `/v1/pickup-requests/today` | Today's `scheduled` tasks | collector |
| `GET` | `/v1/pickup-requests/count` | Request count for a date (quota feedback) | resident, leader |
| `POST` | `/v1/pickup-requests` | Submit a request (H-1 + quota) | resident |
| `POST` | `/v1/pickup-requests/{id}/approve` | `submitted` → `scheduled` | leader |
| `POST` | `/v1/pickup-requests/{id}/reject` | `submitted` → `rejected` | leader |
| `POST` | `/v1/pickup-requests/{id}/complete` | `scheduled` → `completed` (no QR) | collector |

### Collection scans

| Method | Path | Description | Roles |
| :--- | :--- | :--- | :--- |
| `GET` | `/v1/collection-scans` | Scan proof list with date/status filters | admin, leader, collector |
| `GET` | `/v1/collection-scans/active` | In-progress scan (resume flow) | collector |
| `POST` | `/v1/collection-scans/start` | `01 Mulai` + arrival photo key | collector |
| `POST` | `/v1/collection-scans/{id}/complete` | `02 Selesai` + photo key + volume | collector |

### Dues payments

| Method | Path | Description | Roles |
| :--- | :--- | :--- | :--- |
| `GET` | `/v1/dues-payments` | Area dues by period/status | admin, leader |
| `GET` | `/v1/dues-payments/mine` | Caller's payment history | resident |
| `GET` | `/v1/dues-payments/pending` | Awaiting Leader confirmation | leader |
| `GET` | `/v1/dues-payments/by-token` | Validate a scanned cash token | leader |
| `POST` | `/v1/dues-payments` | Submit cash payment (upsert per period) | resident |
| `POST` | `/v1/dues-payments/{id}/confirm` | `pending` → `paid` | leader |
| `POST` | `/v1/dues-payments/{id}/reject` | `pending` → `rejected` | leader |
| `GET` | `/v1/dues-payments/{id}/receipt` | Receipt data | resident, leader |

### Cash handovers

| Method | Path | Description | Roles |
| :--- | :--- | :--- | :--- |
| `GET` | `/v1/cash-handovers` | Handover history for an Area | admin, leader, collector |
| `GET` | `/v1/cash-handovers/pending` | Awaiting Collector confirmation | collector |
| `POST` | `/v1/cash-handovers` | Submit deposit + photo proof | leader |
| `POST` | `/v1/cash-handovers/{id}/confirm` | One-tap confirmation | collector |

### Analytics

| Method | Path | Description | Roles |
| :--- | :--- | :--- | :--- |
| `GET` | `/v1/analytics?period=YYYY-MM[&area_id=...]` | Unified monthly snapshot | admin (all RTs or one), leader & collector (own Area) |

## Authentication & Authorization

### Admin login

- `POST /v1/auth/admin/login` with **exactly one** identifier: `email` + `password` **or** `phone` + `password`.
- Supplying both identifiers, or neither → `400 validation_error`.
- Wrong credentials → `401 auth_error`; inactive account → `403 permission_denied`.

### QR login

- `POST /v1/auth/qr/login` with `{ "qr_code": "<type>:<uuid>", "role": "<role>" }`.
- The QR type must match the requested role:

| Role | QR type | Issued by |
| :--- | :--- | :--- |
| `leader` | `leader` | Admin (`POST /v1/areas`) |
| `collector` | `collector` | Admin (`POST /v1/areas`) |
| `resident` | `resident` | Leader (`POST /v1/residents`) |

- The database stores only the UUID; the API composes the `"<type>:<uuid>"` wire string.
- A Resident's first login returns `profile_complete: false`; the Resident must call `PATCH /v1/auth/me` (name, address) before other endpoints, otherwise `403 permission_denied`.
- `admin` cannot use QR login.

### Token handling

- Successful login returns `access_token`, `token_type: "Bearer"`, and `expires_in` (seconds). The contract sample uses `86400`; this service currently defaults to 7 days (`604800`, configurable via `JWT_TTL_SECONDS`).
- The backend resolves the user, role, active flag, and profile (including `area_id`) from the token. Never trust a user ID, role, or area ID sent by the client.
- Missing/malformed/expired token → `401 unauthorized`; valid token with the wrong role or outside the caller's Area → `403 permission_denied`.
- `POST /v1/auth/logout` revokes the presented token and is idempotent (`204`).

### Area scoping

"Own Area" means the `area_id` on the caller's profile. Accessing another Area returns **`403 permission_denied`**, never `404`, to avoid leaking resource existence. Admin is the only role that may operate across Areas.
