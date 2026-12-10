# Down migrations (manual rollback)

SQLx migrations are **forward-only**: `sqlx::migrate!` and `sqlx-cli` apply the files in `../migrations/` and never roll them back automatically.

This directory mirrors every up migration with a manual down script:

```text
migrations/0001_enable_pgcrypto.sql
migrations_down/0001_enable_pgcrypto.down.sql
```

Rules:

- Name the down file with the same numeric version and description, suffixed `.down.sql`.
- Run down scripts **manually** (psql or sqlx-cli `migrate revert` is not available for this layout), in reverse version order, and only after backing up data.
- Keep the pair in sync: when an up migration changes, update its down script in the same commit.
- Never edit a migration that has already been applied and shared.
