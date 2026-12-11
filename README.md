# Siaga Sampah Service (SMPKL)

**Backend service & REST API** for Siaga Sampah (*Sistem Manajemen & Pelaporan Kebersihan Lingkungan*) — neighborhood-level (*RT*) waste collection and sanitation dues transparency for the four Siaga Sampah mobile apps.

> **Status: MVP feature-complete** (Phase 11 hardening paused).
> **Stack**: Rust 1.100.1 · Actix Web + Tokio · SQLx/PostgreSQL · Serde · validator · thiserror/anyhow · tracing · config · jsonwebtoken · argon2 · utoipa · aws-sdk-s3.

---

## Documentation

| Document | Purpose |
| :--- | :--- |
| [docs/README.md](docs/README.md) | Documentation index and reading order. |
| [docs/architecture/service-architecture.md](docs/architecture/service-architecture.md) | Service responsibilities, roles, architecture, and repository layout. |
| [docs/api/README.md](docs/api/README.md) | HTTP conventions, error envelopes, permissions, and state machines. |
| [docs/api/endpoint-index.md](docs/api/endpoint-index.md) | Complete endpoint index and authentication summary. |
| [docs/api/media.md](docs/api/media.md) | Shared media upload/download API. |
| [docs/database/erd.md](docs/database/erd.md) | Data model, including the `medias` service extension. |
| [docs/requirements/requirements.md](docs/requirements/requirements.md) | Product requirements. |
| [docs/testing.md](docs/testing.md) | Test strategy and commands. |
| [docs/roadmap.md](docs/roadmap.md) | Roadmap and deferred items. |
| [docs/open-questions.md](docs/open-questions.md) | Approved decisions and open questions. |
| [implementation_plan.md](implementation_plan.md) | Phase status tracker. |
| [AGENTS.md](AGENTS.md) | Engineering rules for humans and AI agents. |

---

## Quick start

### Prerequisites

- **Rust 1.100.1** via `rustup` (pinned in `rust-toolchain.toml`) with `cargo`, `rustfmt`, and `clippy`.
- **Docker** for local PostgreSQL (MinIO optional).

### 1. Start infrastructure

```bash
# PostgreSQL only (default profile)
docker compose up -d

# PostgreSQL + MinIO (requires access to the minio images)
docker compose --profile storage up -d
```

PostgreSQL listens on `localhost:5433` (`siaga` / `siaga`, database `siaga_sampah`). MinIO uses `9100` (API) and `9101` (console).

### 2. Configure

```bash
cp .env.example .env.local
```

`.env.local` is git-ignored and already matches the Compose ports.

### 3. Run

```bash
cargo run
```

Migrations run on startup when `DATABASE_RUN_MIGRATIONS=true`.

### 4. Verify

| URL | Purpose |
| :--- | :--- |
| `http://127.0.0.1:8080/health/live` | Liveness |
| `http://127.0.0.1:8080/health/ready` | Database readiness |
| `http://127.0.0.1:8080/health/storage` | Object-storage health |
| `http://127.0.0.1:8080/docs/` | Swagger UI |
| `http://127.0.0.1:8080/api-docs/openapi.json` | OpenAPI document |

### Quality gates

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
```

---

## Environments

| Environment | Env file | Database | Status |
| :--- | :--- | :--- | :--- |
| `local` | `.env.local` | PostgreSQL from `docker compose` (port 5433) | Active |
| `staging` | `.env.staging` | Neon project `square-rice-65543452`, branch `staging` | Active |
| `production` | `.env.production` | Neon production branch | Not configured yet |

`APP_ENV` selects the env file (default `local`):

```bash
cargo run                    # local: loads .env.local
APP_ENV=staging cargo run     # staging: loads .env.staging
```

Every `.env*` file except `.env.example` is git-ignored. There is no shared `.env`: `APP_ENV` decides which file is read. Never commit connection strings, passwords, or API keys.

## Object storage

The `uploads` bucket lives on the Neon staging branch. The service reads the AWS-standard variables (`AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_ENDPOINT_URL_S3`, `AWS_REGION`) and falls back to `STORAGE_*` for local MinIO; `STORAGE_BUCKET` selects the bucket. Path-style addressing is always enabled.

`POST /v1/medias` accepts a JPG/JPEG/PNG file up to 2 MB and returns its full URL. The database stores only the object key; responses compose the URL from `PUBLIC_BASE_URL`. See [docs/api/media.md](docs/api/media.md).

## Database migrations

- **Up migrations**: `migrations/`, applied by `sqlx::migrate!` (or `sqlx-cli`).
- **Manual down scripts**: `migrations_down/`, one per up migration (SQLx is forward-only; see its README).
