# AGENTS.md — Siaga Sampah Service Engineering Instructions

> **Project**: Siaga Sampah (SMPKL) — Backend Service & REST API
> **Scope**: Rules for every human or AI agent working in `siaga-sampah-service`.
> **Sibling repository (read-only)**: `siaga-sampah-mobile` consumes this API and is the upstream origin of the shared contract. Never edit that repository from work done here.

---

## 1. What This Repository Is

`siaga-sampah-service` is the backend for the four Siaga Sampah mobile apps (`admin`, `leader`, `resident`, `collector`). It owns:

- Authentication and authorization (admin password login, role QR login, Bearer tokens).
- The PostgreSQL system of record.
- QR identity issuance (`area:`, `leader:`, `collector:`, `resident:`).
- Server-side business rules for pickups, collection scans, dues, and cash handovers.
- Analytics snapshots.

It does **not** own mobile UI, camera capture, QR rendering, or offline caching. Those belong to `siaga-sampah-mobile`.

**Current state**: all MVP modules are implemented (`auth`, `identity`, `areas`, `residents`, `pickups`, `collections`, `payments`, `handovers`, `analytics`, `media`); remaining work is Phase 11 hardening and delivery.

---

## 2. Source of Truth

Read these before changing behavior. When documents disagree, use this order:

1. Approved stakeholder decisions in `docs/open-questions.md` (`OQ-015`–`OQ-022` revise earlier text).
2. The HTTP contract in `docs/api/` (overview + feature files).
3. The data model in `docs/database/erd.md`.
4. `docs/requirements/requirements.md` and `docs/architecture/architecture.md`.
5. This repository's `README.md` / `AGENTS.md`.

The contract is vendored locally under `docs/` and is authoritative for this repository:

```text
docs/open-questions.md
docs/api/
docs/database/erd.md
docs/requirements/requirements.md
docs/architecture/architecture.md
```

- **Never silently resolve an open question.** If a rule is missing or contradictory, stop and ask, or record the question; do not guess.
- **Do not diverge from the contract.** If an implementation must change it, update the vendored contract in `docs/` and the upstream owner together, with approval, before changing code.
- Keep the vendored copy byte-for-byte aligned with the upstream mobile contract. Change it only as part of a deliberate, approved sync.

---

## 3. Technology Baseline

The core stack is decided:

| Concern | Decision |
| :--- | :--- |
| Language | Rust, toolchain pinned via `rust-toolchain.toml`. |
| Web / runtime | Actix Web on Tokio. |
| Database | PostgreSQL via SQLx (`uuid` PKs, `pgcrypto` for `gen_random_uuid()`). |
| Serialization | Serde / Serde JSON. |
| Validation | `validator` derive + domain checks. |
| Errors | `thiserror` in modules; `anyhow` only in bootstrap. |
| Observability | `tracing` / `tracing-subscriber`. |
| Configuration | `config` + environment variables. |
| Auth | `jsonwebtoken` (Bearer JWT) + `argon2` password hashing. |
| API docs | `utoipa` (+ Swagger UI). |
| Object storage | `aws-sdk-s3` (path-style S3; Neon Object Storage / MinIO). |
| Multipart uploads | `actix-multipart` (image uploads, 2 MB cap). |
| Architecture | Modular monolith: one deployable, module-per-domain. |
| API style | REST / JSON over HTTPS, versioned in the path (`/v1`). |
| File storage | S3-compatible object storage (MinIO locally); DB stores storage keys. |
| Timezone | Business time in WIB (`Asia/Jakarta`, `+07:00`); store `TIMESTAMPTZ`. |
| Money | Whole Rupiah as `INTEGER`. |

**Decided**: Rust 1.100.1 (edition 2024, pinned), SQLx runtime queries against a real PostgreSQL connection, `*_photo_key` strings only (no upload endpoint), a single binary crate, GitHub Actions CI, and a 7-day JWT lifetime (`604800` seconds) for now. **Deferred**: logout token revocation (`OQ-023`). **Remaining open**: the dues amount/tariff rule (`amount > 0` unless a fixed tariff is approved). Do not mix multiple frameworks or runtimes in one service.

---

## 4. Layering & Module Boundaries

```
Transport (HTTP handler / controller)
        ↓
Application (use cases, authorization, transactions)
        ↓
Domain (entities, value objects, business rules)
        ↓
Persistence (repositories, SQL, object storage)
```

Rules:

1. **No business logic in transport.** Handlers validate/shape input, resolve the caller, call one use case, and map the result to the response envelope.
2. **No SQL in the domain.** Repositories are the only place that knows the database.
3. **Transactions at the use-case boundary.** Multi-row writes (Area + Leader/Collector profiles; Resident user + profile; dues token + status; handover + proof) run in one transaction.
4. **One module per resource** (`identity`, `auth`, `areas`, `residents`, `pickups`, `collections`, `payments`, `handovers`, `analytics`, `media`). The `payments` module implements the `/v1/dues-payments` contract; wire paths never change with internal module names. A module may depend on `shared`/`identity`, never on another module's internals; share through explicit interfaces.
5. **No cross-layer leakage.** Do not return database rows directly; map to explicit response objects.
6. **Configuration over hardcoding.** Secrets, bucket names, token TTL, and the monthly dues tariff come from configuration.

---

## 5. API Contract Rules

- Base path is `/v1`. Breaking changes require `/v2`; additive fields are non-breaking.
- JSON keys and enum values are **`snake_case`** on the wire.
- Every response uses the documented envelopes:
  - Single: `{ "data": { ... } }`
  - Collection: `{ "data": [ ... ], "meta": { "page", "per_page", "total", "total_pages" } }`
  - Action with no body: `204 No Content`
  - Error: `{ "error": { "code", "message", "details"?, "trace_id" } }`
- Error `code` values are a stable public contract (`validation_error`, `auth_error`, `unauthorized`, `permission_denied`, `not_found`, `conflict`, `quota_exceeded`, `rate_limited`, `unexpected_error`). Never rename or repurpose one.
- `message` is Indonesian UI copy. `details` is emitted only for `validation_error`, keyed by `snake_case` field name.
- Pagination: `page >= 1`, `per_page` default `20`, maximum `100`. Newest first unless a feature document says otherwise.
- UUIDs are v4. QR payloads are `"<type>:<uuid>"` with type `area`, `collector`, `leader`, or `resident`. Dues tokens are `TUN-YYMM-NNN`.
- Instants are ISO 8601 with offset (`+07:00` in MVP); date-only fields are `YYYY-MM-DD`; periods are `YYYY-MM`.
- Accept and ignore unknown request fields; on `PATCH`, omitted fields are unchanged and explicit `null` clears a value.
- Support optional `Idempotency-Key` on state-creating `POST`s. Repeating the same key must not create a second row.
- No `pickup_time` field. Do not reintroduce `reviewed`, `username`, `*_url` photo fields, or a `resident_qrs` table.
- **Media fields**: request bodies accept a full media URL (a bare legacy key is also tolerated) and the service stores only the key; response bodies return the full URL. Use `shared::media::MediaUrl`. Uploads go through `POST /v1/medias` (JPG/JPEG/PNG, max 2 MB).
- Keep the mobile `ExceptionCode` mapping in mind: `422` is `quota_exceeded`, not `validation_error`.

---

## 6. Authentication, Authorization & Tenancy

1. **Resolve identity from the token only.** Endpoints must use `/v1/auth/me` semantics for "current user". Never accept `user_id`, `role`, `area_id`, or `active` from a request body as the caller's identity.
2. **Enforce the permission matrix** from `docs/api/README.md` §6 on every route. Default deny; make role checks explicit and testable.
3. **Area scoping**: a Leader, Resident, or Collector may only touch rows in the `area_id` of their profile. Another Area returns `403 permission_denied` — never `404` (do not leak existence).
4. **Inactive accounts** (`users.active = false`) are rejected with `403 permission_denied`.
5. **Profile completion**: a Resident with `profile_complete = false` may only call `/v1/auth/me` (PATCH) until name and address are set.
6. **QR login** must validate both the QR type and the requested role. Admin cannot use QR login. Unknown QR → `404`; type mismatch → `401 auth_error`.
7. **Admin login** accepts exactly one identifier (`email` or `phone`) plus password. Both or neither → `400`.
8. **Logout** clears the token client-side in the MVP; no persistent revocation record is stored yet (`OQ-023`). The endpoint still returns `204` and repeated logout stays `204`. A DB-backed denylist is required before horizontal scaling.

---

## 7. Database Rules

- Follow `docs/database/erd.md` exactly: table and column names, types, defaults, checks, and relationship cardinalities.
- Conventions: `snake_case`, plural table names, UUID PKs with `DEFAULT gen_random_uuid()`, `ON UPDATE CASCADE`; required FKs `ON DELETE RESTRICT`; optional FKs `ON DELETE SET NULL`.
- **Every table ends with the audit block**: `deleted`, `created_by`, `created_at`, `modified_by`, `modified_at`, `deleted_by`, `deleted_at`. New business columns go before it.
- **Soft delete only.** Every read and uniqueness check filters `deleted = false`. Never hard-delete a referenced row.
- **Partial unique indexes** are `WHERE deleted = false` (plus `IS NOT NULL` for nullable columns such as `email`, `phone`, `token`, `login_qr_id`).
- Enum-like columns are `VARCHAR` + `CHECK` with `snake_case` values and defaults. Keep API and DB values identical.
- Money is `INTEGER` Rupiah. Photo columns store object-storage keys, never URLs or binary data.
- Media uploads: stream with a hard 2 MB cap, accept only JPG/JPEG/PNG, and validate both the declared content type and the filename extension. Store the object key in `medias`; never store the URL or bytes.
- Migrations are **forward-only**, ordered, and committed with the code that needs them. Never edit a migration that has been applied or shared. Seed the four `roles` rows in a migration.
- Pin timezone at the connection/session level; compare dates in `Asia/Jakarta`, not the server's local timezone.
- Pre-insert quota checks must be concurrency-safe (lock or serializable transaction). A composite index alone does not prevent two simultaneous 5th/6th inserts.

---

## 8. Domain Rules (Enforce Server-Side)

Clients may validate for UX, but the service is the authority. Never trust client-computed status, quota, amount, or token.

### Pickups
- `pickup_date >= today + 1` in WIB (H-1).
- Maximum **5 requests per Area per `pickup_date`**, counting all statuses.
- Leader: Today & Future only. Collector: Today + `scheduled` only.
- Transitions: `submitted → scheduled | rejected` (Leader), `scheduled → completed` (Collector, no QR). Collector cannot cancel or reject. Past tasks cannot be reviewed.
- Snapshot `user_name` and `user_address` at submit time.

### Payments (dues)
- Cash only in MVP; reject `bank_transfer` and `qris` until a later phase.
- One row per `(user_id, period_year, period_month)`; `unpaid → pending → paid | rejected`; re-submit after rejection with a **new** token.
- Generate `TUN-YYMM-NNN` uniquely and concurrency-safely; store `paid_at` on submit and `confirmed_at` on confirmation.
- Token lookup: unknown → `404`; not `pending` → `409`; another Area → `403`.
- `amount` must be `> 0`. The client cannot set `user_id`, `area_id`, `user_name`, `user_address`, `method`, `status`, `token`, `paid_at`, or `confirmed_at`; the service derives or generates them. `method` is forced to `cash` in MVP.

### Cash handovers
- Leader submits `amount` + `proof_photo_key` → `waiting_confirmation`; Collector confirms → `confirmed`.
- Only the assigned Collector of the Area may confirm; only the Area's Leader may submit.

### Collection scans
- `in_progress → completed`; both stages require a photo key (live-camera capture is a client rule, but the service must validate the key). `estimated_volume` is required; `volume_liters` is optional, defaults to 120/320/450/800 by category, and a custom value must be `> 0`.
- Only one in-progress scan per `(user_id, area_id)` → `409 conflict`.

### Areas & QR identities
- Creating an Area also provisions the Leader and Collector users/profiles with login QRs; Admin supplies no names.
- Area address tuple `(rt_no, rw_no, sub_district, district, city)` is unique among non-deleted rows.
- Regenerating `area_qr_id` invalidates the old QR immediately; login QRs live on profile rows and are not regenerated by that endpoint.
- A Resident account is created by the Leader; the Resident claims it by scanning `login_qr_id`.

---

## 9. Security & Privacy

- Hash passwords with a modern adaptive algorithm (Argon2id or bcrypt with a sane cost). Never store or log plaintext passwords.
- Never log tokens, password hashes, full NIK/KK, or raw QR secrets. Log `trace_id`, actor ID, route, and outcome.
- Sign JWTs with a secret from configuration; include subject, role, and `area_id` claims, but still re-check `active` and profile state from the database when revocation matters.
- Validate every upload key: allowed extension/content type and a sane size limit; generate server-side names where possible. Never store URLs or binary blobs in the database.
- Validate and bound every input (UUID format, page size, string length, enum membership, date range). Reject unknown enums.
- Avoid leaking existence across Areas: `403`, not `404`.
- Use parameterized queries only. No string-concatenated SQL.
- Do not commit secrets, real resident data, or production dumps. Use `.env.example` and synthetic seed data.

---

## 10. Coding Standards

- Code, identifiers, comments, commit messages, and technical documentation: **English**. End-user-facing `message` strings: **Indonesian** (per `OQ-014`).
- Keep functions small and named for intent. Prefer explicit types and immutable value objects.
- Validate at the boundary; keep domain rules in the domain layer.
- Handle every branch: success, empty collection, validation error, auth error, permission error, not found, conflict, quota exceeded, unexpected error.
- No dead code, no commented-out blocks, no magic numbers (name the volume mapping and tariff constants).
- Format and lint with `cargo fmt` and `cargo clippy -- -D warnings`; a change is not done until both are clean.
- Update `README.md`, `AGENTS.md`, and (once vendored) the contract docs whenever behavior, configuration, or structure changes.

---

## 11. Testing Requirements

| Level | Must cover |
| :--- | :--- |
| **Unit** | H-1 boundary (today/tomorrow), 5th vs 6th request, token format/uniqueness, each state transition, area scoping, volume mapping, validators. |
| **Integration** | Every endpoint against PostgreSQL: success + `400/401/403/404/409/422`; transactions roll back cleanly. |
| **Contract** | Response envelopes and field names against `docs/api/*.md`; error codes match the mobile `ExceptionCode`. |
| **Authorization matrix** | Each role × each endpoint: allowed and denied. |
| **End-to-end** | Admin → Leader/Collector QR → Resident onboarding → pickup → scan → dues token → handover. |

- Inject a fixed clock for date-based rules; never depend on the real date or test order.
- Seed deterministic UUIDs and data. Tests must not hit the network or a shared database.
- A bug fix starts with a failing test.

---

## 12. Workflow

1. Read the relevant contract documents and this file before coding.
2. Check `docs/open-questions.md` for approved decisions; do not reopen resolved items.
3. Make the smallest coherent change; keep the contract, code, tests, and docs in sync.
4. Add/adjust migrations (forward-only) and seed data.
5. Run `cargo fmt --check`, `cargo clippy -- -D warnings`, and `cargo test` (unit, integration, contract).
6. Update `README.md` / `AGENTS.md` if commands, configuration, or structure changed.
7. Commit in English, imperative mood, with a scoped summary (e.g. `feat(pickup): enforce H-1 and daily quota`). Do not commit generated secrets or build artifacts.

---

## 13. Restrictions

- Do **not** edit any file in `siaga-sampah-mobile`. Read it for the contract only.
- Do **not** invent endpoints, fields, statuses, roles, tables, or error codes that are absent from the contract.
- Do **not** resolve open questions without stakeholder approval.
- Do **not** expose database rows, internal enum names, or storage paths directly to clients.
- Do **not** trust client-supplied identity, role, area, status, amount, or token.
- Do **not** hard-delete data or bypass the audit columns.
- Do **not** implement bank transfer, QRIS, refresh tokens, or payment gateways in the MVP.
- Do **not** add a second framework/runtime or a monolithic "common" module that erases domain boundaries.
- Do **not** commit secrets, real personal data, or production configuration.

---

## 14. Definition of Done

- [ ] Behavior matches the API contract and ERD (or an approved revision).
- [ ] Role and Area authorization enforced and tested.
- [ ] Business rules enforced server-side, including boundaries.
- [ ] Migrations forward-only and applied from an empty database.
- [ ] Unit, integration, contract, and authorization tests pass.
- [ ] Formatting and static analysis are clean.
- [ ] Error envelopes and Indonesian messages match the documented codes.
- [ ] `README.md` / `AGENTS.md` updated when relevant.
- [ ] No secrets or real personal data in the diff.
