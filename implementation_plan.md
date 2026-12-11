# Implementation Plan — Siaga Sampah Service

> High-level status tracker for the Rust backend.
> Detailed phase notes: [`docs/implementation-plan.md`](docs/implementation-plan.md).
> Contract: [`docs/api/README.md`](docs/api/README.md) and [`docs/database/erd.md`](docs/database/erd.md).
> Last updated: 2026-12-11.

**Stack**: Rust 1.100.1 · Actix Web + Tokio · SQLx/PostgreSQL · Serde · validator · thiserror/anyhow · tracing · config · jsonwebtoken · argon2 · utoipa
**Architecture**: Modular monolith (one deployable, module-per-domain)
**Naming**: the internal `payments` module implements the `/v1/dues-payments` contract resource.

---

## Phase Status

| Phase | Description | Status |
| :--- | :--- | :--- |
| **0A** | Standalone documentation: vendor the contract into `docs/`, make README/AGENTS self-contained, record the stack. | **Completed** |
| **0B** | Rust scaffold: toolchain pin, Cargo project, config, tracing, SQLx pool, health probes, OpenAPI/Swagger, Compose, CI. | **Completed** |
| **1** | Database schema: 11 ERD tables, audit block, checks, indexes, role seed, up/down migrations, schema tests. | **Completed** |
| **2** | Shared kernel: JWT, Argon2id, role extractor, trace IDs, clock, QR/period parsers, pagination, error mapping, OpenAPI security. | **Completed** |
| **3** | Identity & authentication: admin login, QR login for 3 roles, `me` read/update, logout, profile completion. | **Completed** |
| **4** | Areas & QR provisioning: Area CRUD, QR validate/regenerate, Leader/Collector profile provisioning. | **Completed** |
| **5** | Residents: Leader-side onboarding, `resident:` login QR, list/detail/edit/soft-delete. | **Completed** |
| **6** | Pickup requests: H-1, 5/day quota, approve/reject, Collector completion. | **Completed** |
| **7** | Collection scans & storage: `01 Mulai` / `02 Selesai`, photo keys, volume mapping, active scan. | **Completed** |
| **8** | Dues payments & cash token: submit/upsert, `TUN-YYMM-NNN`, by-token, confirm/reject, receipt. | **Completed** |
| **9** | Cash handovers: Leader deposit + proof, Collector pending list and confirmation. | **Completed** |
| **10** | Analytics: monthly snapshot, per-RT and cross-RT scopes. | **Completed** |
| **11** | Hardening & delivery: contract tests, authorization matrix, end-to-end flow, Dockerfile, deployment. | **Planned** |

---

## Completed Work

### Phase 0A — Documentation
- Contract vendored under `docs/` (requirements, architecture, ERD, API, open questions, concept PDF).
- `README.md` and `AGENTS.md` are standalone and define the Rust stack, layers, and rules.

### Phase 0B — Rust scaffold
- `rust-toolchain.toml` pins rustup stable `1.100.1`; edition 2024.
- Actix Web server with `config`, `tracing`, SQLx pool, JSON body limit, and trace middleware.
- `GET /health/live`, `GET /health/ready`, Swagger UI at `/docs/`, OpenAPI at `/api-docs/openapi.json`.
- `docker-compose.yml` (PostgreSQL on 5433; MinIO under the optional `storage` profile), `.env.example`, `.gitignore`.
- GitHub Actions CI (`fmt`, `clippy -D warnings`, `test`).

### Phase 1 — Database
- Migrations `0001`–`0007` for all 11 ERD tables plus the four role seeds.
- Paired manual down scripts in `migrations_down/`; full up → down chain verified on a scratch database.
- `#[sqlx::test]` schema tests for role seeds, partial unique email reuse, unique Area address, and one active scan.

### Phase 2 — Shared kernel
- `AppError` → documented error envelope with stable codes and Indonesian messages; `validator` errors mapped to `details`.
- `ApiResponse`, `PageMeta`, `PaginatedResponse`.
- `Claims` (7-day default TTL), JWT encode/decode with issuer validation, Argon2id hash/verify.
- `CurrentUser` Bearer extractor with role/Area guards; `Role` enum.
- Request-scoped trace id middleware (`x-trace-id`) wired into error responses.
- Injectable `Clock` (WIB date rules), `QrPayload` and `Period` parsers, validated `PaginationQuery`.
- OpenAPI Bearer security scheme; 18 kernel unit tests.

### Phase 3 — Identity & authentication
- `identity` module: users + role profiles loaded in one query, profile-completion rules, `ActiveUser` extractor (rejects inactive accounts).
- `POST /v1/auth/admin/login` (email or phone + password), `POST /v1/auth/qr/login` (`leader:`/`collector:`/`resident:`), `GET/PATCH /v1/auth/me`, `POST /v1/auth/logout`.
- JWT claims `sub`, `role`, `area_id`, `jti`, `iat`, `exp`, `iss`.
- Logout is client-side/in-memory only (`OQ-023`).
- 6 auth integration tests plus an authorization-matrix scaffold for protected endpoints.

### Phase 4 — Areas & QR provisioning
- `areas` module: paginated/searchable list, detail, QR validation, create, update, soft delete, QR regeneration.
- Creating an Area provisions the Leader and Collector users/profiles/login QRs in one transaction.
- Admin-only guards, unique RT address (`409`), and `409` on delete when referenced rows exist.
- WIB-formatted timestamps in responses; 5 Area integration tests.

### Phase 5 — Residents
- `residents` module: Leader-side list (sorted by name), detail, create account + profile + `resident:` login QR, edit (name/address/family count/photo key), soft delete.
- Area-scoped access (`403` outside the Leader's Area, `404` unknown), Leader-only role guard, and profile-completion guard.
- `409` on delete when pickup/dues/handover rows still reference the resident.
- 4 Resident integration tests.

### Phase 6 — Pickup requests
- `pickups` module: submit (H-1 + quota + snapshots), Admin/Leader list, Resident `mine`, Collector `today`, quota `count`, approve/reject, complete.
- Quota serialized per `(area, date)` with a PostgreSQL advisory lock inside a transaction.
- State machine `submitted → scheduled | rejected`, `scheduled → completed`; Collector has no cancel/reject.
- Migration `0008` widens the `user_address` snapshots to `TEXT`.
- 4 Pickup integration tests, including two concurrent submits that cannot exceed the quota.

### Phase 7 — Collection scans & storage
- `collections` module: `01 Mulai` start, active-scan resume, `02 Selesai` completion, filtered proof list.
- Area-QR/Area cross-check, storage-key validation, volume enum → liters defaults with custom `volume_liters`.
- One in-progress scan per `(user_id, area_id)` enforced by a partial unique index (`409`).
- 3 Collection integration tests covering the two-stage flow, validation/scope, and list roles.

### Phase 8 — Dues payments & cash token
- `payments` module (contract `/v1/dues-payments`): Resident submit/upsert, token QR lookup, Leader confirm/reject, receipts, Area/Personal lists.
- Concurrency-safe `TUN-YYMM-NNN` generation under a per-period advisory lock.
- State machine `unpaid → pending → paid | rejected`, with re-submit after rejection using a new token.
- 4 Payment integration tests, including parallel token generation.

### Phase 9 — Cash handovers
- `handovers` module: Leader deposit submission (amount + proof key), Area history, Collector pending banner, one-tap confirmation.
- Recipient must be an active Collector in the Leader's Area; Collector confirmation is Area-scoped.
- State machine `waiting_confirmation → confirmed`; no reject/undo in MVP.
- 2 Handover integration tests covering the flow and validation/scope.

### Phase 10 — Analytics
- `analytics` module: `GET /v1/analytics?period=YYYY-MM[&area_id=...]`.
- Admin sees all RTs or one; Leader/Collector only their own Area.
- Monthly aggregates for residents, paid/unpaid households, dues collected/target, routine/extra pickups, volume by category, confirmed deposits, a 12-month trend, and an Admin per-RT breakdown.
- `predicted_volume` is a documented mock (last trend month) per `OQ-013`.
- 2 Analytics integration tests plus unit tests for volume/category aggregation.

---

## Next Up

**Phase 11 — Hardening & delivery**: contract tests, full authorization matrix, end-to-end journey, `EXPLAIN` review, Dockerfile, and CI/deployment polish.

## Platform Integration (Neon)

- Neon project `square-rice-65543452` linked; the long-lived `staging` branch has PostgreSQL plus the `uploads` object-storage bucket.
- Environments: `local` (`.env.local`, local PostgreSQL), `staging` (`.env.staging`, Neon), `production` (not configured).
- Rust storage client (`aws-sdk-s3`, path-style), `GET /health/storage`, and `examples/storage_smoke.rs`.
- Media API: `POST /v1/medias` (JPG/JPEG/PNG, max 2 MB) and `GET /v1/medias/{key}`; the database stores keys, while API responses return full URLs.

## Known Deferred Items

- Logout token revocation is client-side/in-memory for the MVP (`OQ-023`); a DB-backed denylist is required before scaling.
- Photo upload endpoints are out of scope; the API carries `*_photo_key` strings only.
- The dues tariff rule (`amount > 0` vs a fixed monthly rate) is still open.
