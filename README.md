# Siaga Sampah Service (SMPKL)

**Backend service & REST API** for Siaga Sampah (*Sistem Manajemen & Pelaporan Kebersihan Lingkungan*) — a micro-scale public-service digitalization platform for neighborhood-level (*Rukun Tetangga* / RT) waste collection and monthly sanitation dues (*iuran*) transparency.

This service is the system of record for the four Siaga Sampah mobile applications. It owns authentication, the PostgreSQL data model, QR identity issuance, the business rules behind pickups, collection scans, dues and cash handovers, and the analytics snapshots consumed by the apps.

> **Status: MVP feature-complete.** The scaffold, database schema, shared kernel, and all business modules (authentication, areas, residents, pickup requests, collection scans, dues payments, cash handovers, analytics) are in place. Remaining work is Phase 11 hardening and delivery.

---

## Documentation Index

| Document | Purpose |
| :--- | :--- |
| [README.md](README.md) | This file — service overview, API surface, domain model, conventions, and local setup. |
| [AGENTS.md](AGENTS.md) | Engineering rules for humans and AI agents working in this repository. |

The shared product/API contract is vendored in [`docs/`](docs/README.md) so this repository can be developed independently of `siaga-sampah-mobile`:

| Contract | Location |
| :--- | :--- |
| Requirements | [`docs/requirements/requirements.md`](docs/requirements/requirements.md) |
| Architecture | [`docs/architecture/architecture.md`](docs/architecture/architecture.md) |
| Database ERD | [`docs/database/erd.md`](docs/database/erd.md) |
| API contract | [`docs/api/README.md`](docs/api/README.md) and per-feature files |
| Approved decisions | [`docs/open-questions.md`](docs/open-questions.md) |
| Implementation plan | [`docs/implementation-plan.md`](docs/implementation-plan.md) |
| Concept report (PDF) | [`docs/concept/Laporan_Konsep.pdf`](docs/concept/Laporan_Konsep.pdf) |

> The contract is copied verbatim from the mobile repository. The API contract and ERD are authoritative for service behavior; sync deliberately when the upstream contract changes.

---

## Table of Contents

- [Repositories](#repositories)
- [Service Responsibilities](#service-responsibilities)
- [User Roles](#user-roles)
- [Architecture](#architecture)
- [API Surface](#api-surface)
- [Authentication & Authorization](#authentication--authorization)
- [Domain Model](#domain-model)
- [Business Rules & State Machines](#business-rules--state-machines)
- [API Conventions](#api-conventions)
- [Getting Started](#getting-started)
- [Planned Repository Layout](#planned-repository-layout)
- [Testing Strategy](#testing-strategy)
- [Roadmap](#roadmap)
- [Carried-Over Open Items](#carried-over-open-items)

---

## Repositories

| Repository | Description | Link |
| :--- | :--- | :--- |
| **`siaga-sampah-service`** | Backend service & API (this repository) | [github.com/Siaga-Sampah/siaga-sampah-service](https://github.com/Siaga-Sampah/siaga-sampah-service) |
| **`siaga-sampah-mobile`** | Android & iOS apps (Flutter modular monorepo) | [github.com/Siaga-Sampah/siaga-sampah-mobile](https://github.com/Siaga-Sampah/siaga-sampah-mobile) |

The two repositories are versioned and released independently. The mobile apps consume this service over the `/v1` HTTP contract.

---

## Service Responsibilities

**In scope**

- Authenticate the four roles and issue/revoke Bearer access tokens.
- Manage RT Areas and issue QR identities (`area:`, `leader:`, `collector:`, `resident:`).
- Own the relational data model: users, role profiles, areas, pickup requests, collection scans, dues payments, and cash handovers.
- Enforce every business rule server-side: H-1 pickup dates, the 5-requests/day quota, state transitions, Area scoping, and role permissions.
- Store photo-proof references (`*_photo_key`) backed by S3-compatible object storage.
- Produce per-RT and cross-RT analytics snapshots.
- Serve as the integration point that replaces the mobile apps' seeded mock repositories.

**Out of scope (MVP)**

- Mobile UI, camera capture, QR rendering, and offline-first behavior (owned by `siaga-sampah-mobile`).
- Bank transfer / QRIS payment processing (`bank_transfer` and `qris` exist as enum values only; the API rejects them).
- Payment gateways, hardware IoT sensors, and multi-collector assignment UI.
- Refresh-token rotation and fine-grained rate limiting (reserved for a later phase).

---

## User Roles

| Role (wire value) | Indonesian label | Primary actors & service usage |
| :--- | :--- | :--- |
| `admin` | Administrator | Signs in with email/phone + password. Creates Areas, issues Leader/Collector login QRs, reads cross-RT analytics and monitoring lists. |
| `leader` | Ketua RT | Signs in with a `leader:` QR. Onboards Residents, approves/rejects pickups, confirms dues by cash token, submits cash handovers, reads RT analytics. |
| `resident` | Warga | Signs in with a `resident:` QR. Completes own profile, submits pickup requests, submits cash dues, reads payment history/receipts. |
| `collector` | Petugas ("Kang Sampah") | Signs in with a `collector:` QR. Runs `01 Mulai` / `02 Selesai` scans, completes today's scheduled pickups, confirms cash handovers, reads RT analytics. |

Roles are seeded lookup rows (`roles.code` = `admin`, `leader`, `resident`, `collector`). Every user has exactly one role and exactly one matching `user_*` profile row.

---

## Architecture

```mermaid
flowchart LR
    subgraph Clients["Siaga Sampah mobile apps"]
        ADM[Admin app]
        LDR[Leader app]
        RES[Resident app]
        COL[Collector app]
    end

    ADM -->|HTTPS · REST /v1 · Bearer JWT| API
    LDR -->|HTTPS · REST /v1 · Bearer JWT| API
    RES -->|HTTPS · REST /v1 · Bearer JWT| API
    COL -->|HTTPS · REST /v1 · Bearer JWT| API

    API[Siaga Sampah Service]
    API --> DB[(PostgreSQL)]
    API --> OBJ[(S3-compatible object storage)]
```

- **REST / JSON over HTTPS**, versioned in the path (`/v1`). Breaking changes require `/v2`; additive fields are non-breaking.
- **PostgreSQL** is the system of record. UUID primary keys, `snake_case` schema, soft delete, and a shared audit-column block.
- **Object storage** (MinIO locally, S3-compatible in deployment) holds photo files. The database stores an object-storage key in `*_photo_key` columns (never a URL or binary payload); bucket, prefix, and CDN base URL are application configuration.
- **Stateless API** so instances can scale horizontally; access tokens are Bearer JWTs, and token revocation (logout) must be handled server-side.

---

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

---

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

---

## Domain Model

The authoritative schema is [`docs/database/erd.md`](docs/database/erd.md). Summary:

| Table | Purpose |
| :--- | :--- |
| `roles` | Lookup of the four roles (`admin`, `leader`, `resident`, `collector`). |
| `users` | Identity hub: `role_id`, nullable `email` / `phone`, password hash, `active`. |
| `user_admins` | Admin profile (`name`, `photo_key`). |
| `user_leaders` | Leader profile: `area_id`, `login_qr_id`, `name`, `photo_key`. |
| `user_residents` | Resident profile: `area_id`, `login_qr_id`, `name`, `address`, `family_count`. |
| `user_collectors` | Collector profile: `area_id`, `login_qr_id`, `name`, `photo_key`. |
| `areas` | RT address (`rt_no`, `rw_no`, `sub_district`, `district`, `city`), `area_qr_id`, `active`. |
| `pickup_requests` | Additional/event pickups (H-1, max 5/day per RT) and their review/completion trail. |
| `collection_scans` | Routine `01 Mulai` / `02 Selesai` scans with photo keys and estimated volume. |
| `dues_payments` | Monthly dues per resident per period with cash token `TUN-YYMM-NNN`. |
| `cash_handovers` | Leader → Collector cash deposit with photo proof. |

**Model invariants**

- Every table has its own UUID `id`; role profiles additionally have `UNIQUE user_id` → `users.id`.
- All business-table user references point to `users.id` — never to a `user_*` profile ID.
- Enum-like columns are `VARCHAR` + `CHECK` with `snake_case` values.
- Every table ends with the audit block: `deleted`, `created_by`, `created_at`, `modified_by`, `modified_at`, `deleted_by`, `deleted_at`.
- Soft delete only: queries always filter `deleted = false`; referenced rows return `409` instead of being hard-deleted.
- Money is `INTEGER` whole Rupiah (`25000` = `Rp25.000`); timestamps are `TIMESTAMPTZ`; `pickup_date` is `DATE`.
- Photo columns store object-storage keys, never URLs or binary data.

---

## Business Rules & State Machines

### Pickup requests

- `pickup_date >= today + 1` (H-1 rule).
- Maximum **5 requests per Area per date**, counting every status.
- Leader sees Today & Future; Collector sees Today and `scheduled` only.
- No `pickup_time`; no Collector cancel/reject.

```mermaid
stateDiagram-v2
    [*] --> submitted: resident submits
    submitted --> scheduled: leader approves
    submitted --> rejected: leader rejects
    scheduled --> completed: collector completes (no QR)
    completed --> [*]
    rejected --> [*]
```

### Dues payments

- Cash only in MVP. `unpaid → pending → paid | rejected`; a rejected payment may be re-submitted with a new token.
- On submit, the service stores a unique `TUN-YYMM-NNN` token and `paid_at`.
- The Resident shows the token as a QR; the Leader scans it, calls `GET /by-token`, verifies the physical cash, then confirms.
- One payment row per `(user_id, period_year, period_month)`.

```mermaid
stateDiagram-v2
    [*] --> unpaid
    unpaid --> pending: resident submits cash claim + token
    pending --> paid: leader confirms by token
    pending --> rejected: leader rejects
    rejected --> pending: resident re-submits (new token)
    paid --> [*]
```

### Cash handovers

```mermaid
stateDiagram-v2
    [*] --> waiting_confirmation: leader submits amount + proof
    waiting_confirmation --> confirmed: collector confirms
    confirmed --> [*]
```

### Collection scans

```mermaid
stateDiagram-v2
    [*] --> in_progress: 01 Mulai (arrival photo)
    in_progress --> completed: 02 Selesai (photo + volume)
    completed --> [*]
```

Estimated volume enum:

| Wire value | UI label | Capacity | Cubic meters |
| :--- | :--- | :--- | :--- |
| `small` | Tong | 120 L | 0.12 m³ |
| `medium` | Gerobak Sedang | 320 L | 0.32 m³ |
| `large` | Gerobak Besar | 450 L | 0.45 m³ |
| `extra_large` | Mobil Bak | 800 L | 0.80 m³ |

Routine collection scans are independent of pickup requests; there is no foreign key between them.

---

## API Conventions

| Concern | Rule |
| :--- | :--- |
| JSON keys | `snake_case` in requests and responses. |
| Enum values | `snake_case` (`in_progress`, `pending`, `extra_large`, `waiting_confirmation`). |
| Identifiers | UUID v4. QR payloads are `<type>:<uuid>`; dues tokens are `TUN-YYMM-NNN`. |
| Money | Integer whole Rupiah. |
| Instants | ISO 8601 with offset, e.g. `2026-12-10T09:20:00+07:00` (WIB). |
| Dates | `YYYY-MM-DD`; periods `YYYY-MM`. |
| Lists | `?page=1&per_page=20` (`per_page` max 100, default 20), newest first unless documented otherwise. |
| Filtering | Query params named after JSON fields (`status`, `area_id`, `from`, `to`). |
| Soft delete | `DELETE` → `204`; the row is marked deleted and never returned again. |
| Idempotency | State-creating `POST`s accept an optional `Idempotency-Key` (recommended for pickup submit, dues submit, handover submit). |
| Unknown fields | Ignored (forward compatible). |
| Null semantics | Explicit `null` clears a value on `PATCH`; omitted fields stay unchanged. |
| Photo fields | Object-storage key (`*_photo_key`); never a URL or binary payload. |

### Success envelope

```json
{ "data": { "id": "3f8e2c1a-9b4d-4e7f-8a21-6c5d0e9f1a11" } }
```

```json
{
  "data": [ { "id": "3f8e2c1a-9b4d-4e7f-8a21-6c5d0e9f1a11" } ],
  "meta": { "page": 1, "per_page": 20, "total": 1, "total_pages": 1 }
}
```

Actions with no body return `204 No Content`.

### Error envelope

```json
{
  "error": {
    "code": "validation_error",
    "message": "Lengkapi data area.",
    "details": { "rt_no": ["RT wajib diisi."] },
    "trace_id": "01JFH8Z3K9M2P4R7T5V6W8Y0AB"
  }
}
```

| HTTP | `error.code` | When |
| :--- | :--- | :--- |
| `400` | `validation_error` | Malformed JSON, missing/invalid fields, H-1 violation. |
| `401` | `auth_error` | Wrong email/phone/password or invalid QR credentials. |
| `401` | `unauthorized` | Missing, malformed, or expired Bearer token. |
| `403` | `permission_denied` | Wrong role, inactive account, or resource outside the caller's Area. |
| `404` | `not_found` | Resource, QR, or token not found. |
| `409` | `conflict` | Invalid state transition, duplicate period, referenced row on delete. |
| `422` | `quota_exceeded` | More than 5 pickup requests for one Area on one date. |
| `429` | `rate_limited` | Rate limit exceeded (reserved). |
| `500` | `unexpected_error` | Unhandled server error. |

`message` is Indonesian UI copy; `details` appears only for `validation_error`, keyed by `snake_case` field name. `code` must stay stable because the mobile `ExceptionCode` maps to it.

### Enum reference

| Enum | Wire values |
| :--- | :--- |
| role | `admin`, `leader`, `resident`, `collector` |
| pickup status | `submitted`, `scheduled`, `completed`, `rejected` |
| dues status | `unpaid`, `pending`, `paid`, `rejected` |
| payment method | `cash`, `bank_transfer`, `qris` (only `cash` active) |
| handover status | `waiting_confirmation`, `confirmed` |
| collection status | `in_progress`, `completed` |
| waste category | `organic`, `inorganic`, `mixed` |
| estimated volume | `small`, `medium`, `large`, `extra_large` |
| QR type | `area`, `collector`, `leader`, `resident` |

---

## Getting Started

The service scaffold is in place: Actix Web server, `config`-based settings, tracing, SQLx pool, health probes, OpenAPI/Swagger UI, and the first migration.

### Prerequisites

- **Rust 1.100.1** via `rustup` (pinned in `rust-toolchain.toml`) with `cargo`, `rustfmt`, and `clippy`.
- **Docker** for the local PostgreSQL (Compose). MinIO is optional in this phase.

### 1. Start local infrastructure

```bash
# PostgreSQL only (default profile)
docker compose up -d

# PostgreSQL + MinIO (requires access to the minio images)
docker compose --profile storage up -d
```

- PostgreSQL: `localhost:5433` (`siaga` / `siaga`, database `siaga_sampah`). Port 5433 avoids a local PostgreSQL on 5432.
- MinIO: API `localhost:9100`, console `localhost:9101`. Create the `siaga-sampah` bucket in the console before using photo storage.

### 2. Configure

```bash
cp .env.example .env
```

`.env` is git-ignored and already matches the Compose ports.

| Variable | Purpose |
| :--- | :--- |
| `APP_HOST` / `APP_PORT` | HTTP bind address (default `127.0.0.1:8080`). |
| `APP_ENV` / `APP_LOG_LEVEL` | Environment label and `tracing` filter. |
| `APP_TIMEZONE` | Business timezone (default `Asia/Jakarta`). |
| `DATABASE_URL` | PostgreSQL connection string. |
| `DATABASE_MAX_CONNECTIONS` | SQLx pool size. |
| `DATABASE_RUN_MIGRATIONS` | Apply `migrations/` on startup. |
| `JWT_SECRET` / `JWT_TTL_SECONDS` | Access-token signing key and lifetime (currently 7 days / `604800`). |
| `STORAGE_BUCKET` | Object-storage bucket (`uploads`). |
| `STORAGE_ENDPOINT` / `STORAGE_ACCESS_KEY` / `STORAGE_SECRET_KEY` | Local MinIO fallback. |
| `AWS_ACCESS_KEY_ID` / `AWS_SECRET_ACCESS_KEY` | Neon Object Storage credentials (take precedence over `STORAGE_*`). |
| `AWS_ENDPOINT_URL_S3` / `AWS_REGION` | Neon S3 endpoint and region. |
| `STORAGE_PUBLIC_BASE_URL` | Optional CDN/prefix base for photo keys. |

Never commit real secrets.

### Environments

| Environment | Env file | Database | Status |
| :--- | :--- | :--- | :--- |
| `local` | `.env` | PostgreSQL from `docker compose` (port 5433) | Active |
| `staging` | `.env.staging` | Neon project `square-rice-65543452`, branch `staging` | Active |
| `production` | `.env.production` | Neon production branch | Not configured yet |

The environment is selected with `APP_ENV` (default `local`):

```bash
cargo run                    # local: loads .env
APP_ENV=staging cargo run     # staging: loads .env.staging
```

Every `.env*` file except `.env.example` is git-ignored. Never commit connection strings, passwords, or API keys.

### Object storage

The `uploads` bucket lives on the Neon staging branch. The service uses the AWS-standard environment variables (`AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_ENDPOINT_URL_S3`, `AWS_REGION`) and falls back to the `STORAGE_*` variables for local MinIO. Path-style addressing is always enabled, as Neon requires.

- `GET /health/storage` reports `ok`, `not_configured`, or `unavailable`.
- Rust smoke test: `APP_ENV=staging cargo run --example storage_smoke` (uploads, lists, downloads, and health-checks a text object).
- Public photo upload/download endpoints are still deferred; the API contract currently carries `*_photo_key` strings.

### 3. Run

```bash
cargo run
```

Migrations run on startup when `DATABASE_RUN_MIGRATIONS=true`.

### 4. Verify

| URL | Purpose |
| :--- | :--- |
| `http://127.0.0.1:8080/health/live` | Liveness probe |
| `http://127.0.0.1:8080/health/ready` | Database readiness probe |
| `http://127.0.0.1:8080/docs/` | Swagger UI |
| `http://127.0.0.1:8080/api-docs/openapi.json` | OpenAPI document |

### Quality gates

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
```

### Database migrations

- **Up migrations**: `migrations/`, applied by `sqlx::migrate!` (or `sqlx-cli`).
- **Manual down scripts**: `migrations_down/`, one per up migration. SQLx is forward-only, so rollback is run manually (see `migrations_down/README.md`).
- **Current set**: `0001` pgcrypto → `0002` roles/users → `0003` areas → `0004` role profiles → `0005` operations → `0006` finance → `0007` role seed.

### Technology baseline

| Concern | Decision |
| :--- | :--- |
| Language | Rust (edition and version pinned by `rust-toolchain.toml`). |
| Web framework | Actix Web on Tokio. |
| Database | PostgreSQL via SQLx (runtime queries + migrations); UUID + `pgcrypto`, `snake_case`, soft delete. |
| Serialization | Serde / Serde JSON. |
| Validation | `validator` derive + domain checks. |
| Errors | `thiserror` in modules; `anyhow` only at startup. |
| Observability | `tracing` + `tracing-subscriber`. |
| Configuration | `config` + environment variables. |
| Auth | `jsonwebtoken` Bearer access tokens; `argon2` password hashing. |
| API docs | `utoipa` (OpenAPI) + Swagger UI. |
| Architecture | Modular monolith: one deployable, module-per-domain. |
| File storage | S3-compatible object storage; DB stores storage keys. |
| Test runner / CI | `cargo test` (+ `sqlx::test`); GitHub Actions (`.github/workflows/ci.yml`). |

---

## Planned Repository Layout

The layout below expresses the intended module boundaries for the Rust modular monolith:

```text
siaga-sampah-service/
├── AGENTS.md
├── README.md
├── Cargo.toml
├── rust-toolchain.toml
├── .env.example
├── docker-compose.yml        # PostgreSQL + MinIO (local)
├── docs/                     # Vendored contract (requirements, ERD, API, decisions)
├── migrations/               # Forward-only SQL migrations, seeded roles
├── seeds/                    # Reference & demo data
├── src/
│   ├── main.rs               # Bootstrap only
│   ├── lib.rs                # #![forbid(unsafe_code)]
│   ├── app.rs                # HttpServer, AppState, route composition
│   ├── config.rs
│   ├── shared/               # Errors, response, DB, auth, pagination, clock, OpenAPI
│   ├── modules/
│   │   ├── identity/         # users, roles, role profiles
│   │   ├── auth/
│   │   ├── areas/
│   │   ├── residents/
│   │   ├── pickups/
│   │   ├── collections/
│   │   ├── payments/         # implements the /v1/dues-payments contract
│   │   ├── handovers/
│   │   └── analytics/
│   └── storage/              # Object-storage adapter
└── tests/
    ├── api/                  # Endpoint + authorization matrix
    └── flows/                # End-to-end role journeys
```

Module names are internal. Wire paths stay exactly as documented: the `payments` module serves `/v1/dues-payments`, the `pickups` module serves `/v1/pickup-requests`, and so on.

Each module owns transport (request/response), application/service logic, and repository/persistence access; shared concerns live in `common`.

---

## Testing Strategy

| Level | Scope | Expectation |
| :--- | :--- | :--- |
| **Unit** | H-1 and quota rules, token generation, state transitions, area scoping, validators, mappers. | Deterministic, no network or database. |
| **Integration** | Each endpoint against a real PostgreSQL instance (migrations + seed roles). | Covers happy paths plus `400/401/403/404/409/422`. |
| **Contract** | Request/response shapes against `docs/api/*.md` examples. | Protects the mobile apps from silent wire-format drift. |
| **End-to-end role flows** | Admin creates Area → Leader/Collector QR login → Resident onboarding → pickup approval → scan → dues token → handover confirm. | One deterministic scenario per critical journey. |

Tests must never depend on execution order or wall-clock time; inject the clock for date-based rules.

---

## Roadmap

1. **Bootstrap** — choose and record the stack, service skeleton, lint/format, CI, `.env.example`.
2. **Database** — migrations for the ERD, seeded roles, audit-column helpers.
3. **Auth** — admin login, QR login, JWT issuance, role guards, logout/revocation, `me` endpoints.
4. **Areas & QR identities** — Area CRUD, QR generation/regeneration, Leader/Collector profile provisioning.
5. **Residents** — Leader onboarding, login QR generation, profile completion.
6. **Pickup requests** — H-1 and quota enforcement, Leader review, Collector completion.
7. **Collection scans** — two-stage flow with photo keys and volume mapping.
8. **Dues & cash token** — submit/upsert, token lookup, confirm/reject, receipts.
9. **Cash handovers** — Leader submit with proof, Collector confirmation.
10. **Analytics** — per-RT and cross-RT monthly snapshots.
11. **Hardening** — contract tests, authorization matrix tests, rate limiting, deployment.

---

## Carried-Over Open Items

These are intentionally **not** in the MVP and must not be resolved silently:

1. Refresh-token rotation.
2. Bank transfer and QRIS (enum values exist; API rejects them).
3. Enforcing one active Leader per Area.
4. A photo upload endpoint (MVP carries `_key` strings only).
5. Concrete rate-limit values.
6. Adding the `leader` QR type to the mobile `QrPayloadType` enum.
7. Persistent logout revocation (`OQ-023`; the MVP clears the token client-side only).

See [`docs/open-questions.md`](docs/open-questions.md) for the approved decisions (`OQ-001` – `OQ-023`).
