# Implementation Plan — Siaga Sampah Service (Rust)

> **Scope**: MVP backend for the four Siaga Sampah mobile apps.
> **Architecture**: Modular monolith.
> **Contract**: [`../docs/api/README.md`](api/README.md) and [`../docs/database/erd.md`](database/erd.md) are authoritative.

---

## 1. Goals & Constraints

1. Deliver the MVP `/v1` API: 42 endpoints, 11 tables, 4 roles.
2. Enforce every business rule server-side (H-1, 5/day quota, state machines, Area scoping).
3. Stay fast, testable, and memory-safe:
   - Fast: async I/O, indexed queries, bounded pagination, one small deployable.
   - Testable: pure domain functions, injectable clock, `#[sqlx::test]` integration tests, contract tests.
   - Memory-safe: Rust, `#![forbid(unsafe_code)]`, bounded request bodies, no unbounded collections, Argon2 in `spawn_blocking`.
4. Keep module boundaries explicit so the monolith can be split later if needed.

---

## 2. Stack

| Concern | Choice |
| :--- | :--- |
| Language | Rust (toolchain pinned by `rust-toolchain.toml`) |
| Runtime / web | Tokio + Actix Web |
| Database | PostgreSQL + SQLx (runtime queries, migrations) |
| Serialization | Serde / Serde JSON |
| Validation | `validator` + domain checks |
| Errors | `thiserror` (modules), `anyhow` (bootstrap only) |
| Observability | `tracing` + `tracing-subscriber` |
| Configuration | `config` + environment variables |
| Auth | `jsonwebtoken` (Bearer JWT) + `argon2` |
| API docs | `utoipa` + Swagger UI |
| Supporting crates | `uuid`, `chrono`, `dotenvy`, `tracing-actix-web`, `utoipa-swagger-ui`, `sqlx-cli` (dev) |

---

## 3. Architecture

### 3.1 Modules

| Module | Owns | Contract resource |
| :--- | :--- | :--- |
| `identity` | `users`, `roles`, all `user_*` profiles, profile completion | shared |
| `auth` | Admin login, QR login, current profile, logout/revocation | `/v1/auth` |
| `areas` | Areas, QR issuance/regeneration, Leader/Collector provisioning | `/v1/areas` |
| `residents` | Resident onboarding and Leader-side management | `/v1/residents` |
| `pickups` | Pickup requests, approval, completion, quota | `/v1/pickup-requests` |
| `collections` | Routine `01 Mulai` / `02 Selesai` scans | `/v1/collection-scans` |
| `payments` | Monthly dues, cash token, confirmation, receipts | `/v1/dues-payments` |
| `handovers` | Leader → Collector cash deposits | `/v1/cash-handovers` |
| `analytics` | Read-only monthly snapshots | `/v1/analytics` |

> Internal module names never change wire paths. `payments` serves `/v1/dues-payments`.

### 3.2 Layering per module

```text
api.rs        Actix handlers, routes, utoipa annotations
dto.rs        Request/response structs (serde + validator + ToSchema)
service.rs    Use cases, authorization, transactions
domain.rs     Entities, enums, pure business rules
repository.rs SQLx queries only
error.rs      Module errors mapped to AppError
```

Dependency direction: `api → service → domain`, with `repository` implementing persistence ports used by `service`. Modules depend on `shared` and `identity` only; `analytics` may use read-only aggregate SQL across domains.

### 3.3 Shared kernel

`config`, `error`, `response` (envelopes), `db` (pool/transactions), `auth` (JWT, Argon2, role extractor), `pagination`, `clock`, `qr` parsing, `validation`, `openapi`.

---

## 4. Phases

| Phase | Focus | Depends on | Size |
| :--- | :--- | :--- | :---: |
| **0A** | Standalone documentation | — | M |
| **0B** | Rust scaffold & health check | 0A | M |
| **1** | Database schema & migrations | 0B | L |
| **2** | Shared kernel | 1 | M |
| **3** | Identity & authentication | 2 | L |
| **4** | Areas & QR provisioning | 3 | M |
| **5** | Residents | 3–4 | M |
| **6** | Pickup requests | 3–5 | L |
| **7** | Collection scans & storage | 3–4 | M |
| **8** | Dues payments & cash token | 3–5 | L |
| **9** | Cash handovers | 3–5 | S |
| **10** | Analytics | 6–9 | M |
| **11** | Contract, security & delivery hardening | 3–10 | M |

---

### Phase 0A — Standalone documentation (in progress)

- [x] Vendor the contract into `docs/` (requirements, architecture, ERD, API, open questions, concept PDF).
- [x] Make `README.md` and `AGENTS.md` point at the local contract.
- [x] Record the Rust stack and modular-monolith architecture.
- [x] Rename the internal dues module to `payments`.
- [x] Confirm the open decisions in §5 (remaining: JWT lifetime / dues tariff).

**Exit:** the repository can be read and worked on without opening `siaga-sampah-mobile`.

---

### Phase 0B — Rust scaffold

- [x] `rust-toolchain.toml`, `Cargo.toml`, `rustfmt.toml`, `.gitignore`, `.editorconfig`.
- [x] `src/{main.rs, lib.rs, app.rs, config.rs, shared/}` skeleton.
- [x] `tracing` subscriber, `config` settings, `AppError` placeholder.
- [x] `GET /health/live`, `GET /health/ready` (DB ping).
- [x] Swagger UI at `/docs/`, OpenAPI JSON endpoint.
- [x] `.env.example`, `docker-compose.yml` (PostgreSQL by default, MinIO under the `storage` profile).
- [x] CI: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`.

**Exit (met):** `cargo run` serves health and docs against local PostgreSQL; format, clippy, and tests pass.

---

### Phase 1 — Database schema & migrations

- [x] Forward-only migrations for all 11 ERD tables, audit block, `CHECK`s, partial unique indexes.
- [x] `CREATE EXTENSION pgcrypto`; seed the four roles.
- [ ] Optional deterministic development seed (not needed yet).
- [x] `#[sqlx::test]` harness with schema tests.

**Exit (met):** migrate from empty DB; schema tests pass; ERD indexes exist. The full up/down chain was also verified manually on a scratch database.

---

### Phase 2 — Shared kernel

- [x] Settings struct, DB pool, response envelopes, `AppError` → stable codes + Indonesian messages.
- [x] JWT encode/decode, Argon2id hash/verify, role extractor.
- [x] `trace_id` middleware, request logging, body-size limit.
- [x] Injectable clock; QR (`<type>:<uuid>`) and period (`YYYY-MM`) parsers.
- [x] Utoipa composition with Bearer security scheme.
- [x] Validated `PaginationQuery` and `validator` → error `details` mapping.

**Exit (met):** health endpoints return success envelopes, error responses use the documented envelope, and 18 unit tests cover JWT, password hashing, parsing, validation, clock, and error mapping.

---

### Phase 3 — Identity & authentication

- [x] Identity repository for users, roles, profiles; profile-completion derivation.
- [x] Admin login (exactly one of email/phone + password).
- [x] QR login for `leader`, `collector`, `resident` (type must match role).
- [x] `GET/PATCH /v1/auth/me` with read-only protected fields.
- [x] Logout endpoint (client-side/in-memory revocation for MVP, `OQ-023`).
- [x] JWT claims: `sub`, `role`, `area_id`, `jti`, `iat`, `exp`.

**Exit (met):** 6 auth integration tests cover the happy paths, `400/401/403/404`, profile completion, and the protected-endpoint authorization scaffold.

---

### Phase 4 — Areas & QR provisioning

- [x] Area CRUD, validation, QR regeneration.
- [x] Transaction creating Area + Leader/Collector users/profiles/login QRs.
- [x] Admin-only guards; unique RT address; `409` when referenced rows exist.

**Exit (met):** 5 Area integration tests cover the CRUD/QR/validation flow, duplicate address, blank fields, malformed/unsupported QR, admin-only access, and soft delete.

---

### Phase 5 — Residents

- [x] Leader creates Resident user + profile + `resident:` login QR.
- [x] List/detail/edit/soft-delete scoped to the Leader's Area.
- [x] Resident self-service only via `PATCH /v1/auth/me`; `family_count >= 1` when supplied.

**Exit (met):** 4 Resident integration tests cover onboarding/CRUD, first-login completion, cross-Area denial, Leader-only access, validation, and referenced deletes.

---

### Phase 6 — Pickup requests

- [x] Submit with H-1, quota, and name/address snapshot.
- [x] Admin/Leader list, Resident `mine`, Collector `today`, quota `count`.
- [x] Approve/reject (Leader), complete (Collector, no QR).
- [x] Concurrency test: quota cannot be exceeded under parallel submits.

**Exit (met):** 4 Pickup integration tests cover the lifecycle, H-1 boundaries, 5th/6th request, quota count, Area scoping, roles, `409` transitions, and concurrent submits.

---

### Phase 7 — Collection scans & storage

- [x] `start`, `active`, `complete`, filtered list.
- [x] One in-progress scan per `(user_id, area_id)`.
- [x] Volume enum → liters default; custom `volume_liters > 0`.
- [x] Storage-key validation (no upload endpoint; `_key` strings only).

**Exit (met):** 3 Collection integration tests cover the two-stage flow, `409` on a second active scan, validation/scope errors, and list role access.

---

### Phase 8 — Dues payments & cash token

- [x] Resident submit/upsert per period; unique `TUN-YYMM-NNN` and `paid_at`.
- [x] Leader pending list, `by-token`, confirm, reject; Resident/Leader receipt.
- [x] Concurrency-safe token generation.
- [x] Token errors: unknown `404`, wrong state `409`, wrong Area `403`.

**Exit (met):** 4 Payment integration tests cover the token lifecycle, receipt authorization, reject/re-submit with a new token, validation/scope, and parallel token generation.

---

### Phase 9 — Cash handovers

- [x] Leader submit `amount` + proof key → `waiting_confirmation`.
- [x] Collector pending list and one-tap confirm → `confirmed`.
- [x] Only a Collector of the Area may confirm.

**Exit (met):** 2 Handover integration tests cover the full flow and validation/scope.

---

### Phase 10 — Analytics

- [x] `GET /v1/analytics?period=YYYY-MM[&area_id=...]`.
- [x] Admin all RTs or one; Leader/Collector own Area only.
- [x] Aggregates for operational counts, volume, dues recap, per-RT breakdown.
- [ ] `EXPLAIN` review on representative data (moved to Phase 11 hardening).

**Exit (met):** 2 Analytics integration tests verify the response shape, WIB month scoping, empty-period behavior, and `403` scope violations.

---

### Phase 11 — Hardening & delivery

- Contract tests for documented examples; full role × endpoint matrix.
- One end-to-end journey: Admin → Leader/Collector QR → Resident → pickup → scan → dues token → handover.
- Error/status audit against the API docs.
- Pagination, body limits, logging hygiene, secret review.
- `Dockerfile`, Compose deployment, CI, `cargo audit` (optional).
- Final README/AGENTS update with real commands.

**Exit:** CI green; mobile app can integrate; MVP endpoints covered by tests.

---

## 5. Open Decisions

| # | Decision | Recommendation |
| :--- | :--- | :--- |
| 1 | Rust toolchain/edition | **Decided**: rustup stable pinned to 1.100.1 in `rust-toolchain.toml`; edition 2024. |
| 2 | Local PostgreSQL/MinIO/Docker | **Decided**: Docker Compose. PostgreSQL runs by default on host port 5433; MinIO is under the `storage` profile on 9100/9101 (registry access may be restricted). |
| 3 | Logout revocation storage | **Deferred**: MVP clears the token client-side only; tracked as `OQ-023`. Add a DB-backed session/denylist before scaling. |
| 4 | Photo upload scope | **Decided**: `*_photo_key` strings only in MVP; presigned uploads later. |
| 5 | SQLx query mode | **Decided**: real PostgreSQL connections with runtime queries + `sqlx::migrate!`. |
| 6 | Crate layout | **Decided**: single binary crate with strict modules. |
| 7 | JWT lifetime / dues tariff | JWT lifetime **decided**: 7 days (`604800s`) for now. Dues tariff **open**: `amount > 0` unless a fixed tariff is approved. |
| 8 | Extra crates | **Decided**: approved (`uuid`, `chrono`, `dotenvy`, `tracing-actix-web`, `utoipa-swagger-ui`, `sqlx-cli`). |

---

## 6. Risks

- **Contract drift**: the mobile repo owns the upstream contract. Mitigate with the vendored copy + deliberate sync review.
- **Quota and token races**: enforce with DB locks/unique indexes, not just pre-checks.
- **Photo storage ambiguity**: keys only until an upload endpoint is approved.
- **Toolchain mismatch**: two Rust installations on the machine; pin one.
- **Scope creep**: bank transfer, QRIS, refresh tokens, and payment gateways stay out of the MVP.
