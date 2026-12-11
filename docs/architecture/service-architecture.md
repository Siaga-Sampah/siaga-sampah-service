# Service Architecture & Overview

Backend structure, responsibilities, roles, and repository layout for `siaga-sampah-service`.

## Repositories

| Repository | Description | Link |
| :--- | :--- | :--- |
| **`siaga-sampah-service`** | Backend service & API (this repository) | [github.com/Siaga-Sampah/siaga-sampah-service](https://github.com/Siaga-Sampah/siaga-sampah-service) |
| **`siaga-sampah-mobile`** | Android & iOS apps (Flutter modular monorepo) | [github.com/Siaga-Sampah/siaga-sampah-mobile](https://github.com/Siaga-Sampah/siaga-sampah-mobile) |

The two repositories are versioned and released independently. The mobile apps consume this service over the `/v1` HTTP contract.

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

## User Roles

| Role (wire value) | Indonesian label | Primary actors & service usage |
| :--- | :--- | :--- |
| `admin` | Administrator | Signs in with email/phone + password. Creates Areas, issues Leader/Collector login QRs, reads cross-RT analytics and monitoring lists. |
| `leader` | Ketua RT | Signs in with a `leader:` QR. Onboards Residents, approves/rejects pickups, confirms dues by cash token, submits cash handovers, reads RT analytics. |
| `resident` | Warga | Signs in with a `resident:` QR. Completes own profile, submits pickup requests, submits cash dues, reads payment history/receipts. |
| `collector` | Petugas ("Kang Sampah") | Signs in with a `collector:` QR. Runs `01 Mulai` / `02 Selesai` scans, completes today's scheduled pickups, confirms cash handovers, reads RT analytics. |

Roles are seeded lookup rows (`roles.code` = `admin`, `leader`, `resident`, `collector`). Every user has exactly one role and exactly one matching `user_*` profile row.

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
