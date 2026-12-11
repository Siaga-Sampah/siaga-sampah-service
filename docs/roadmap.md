# Roadmap & Deferred Items

Delivery roadmap and items intentionally deferred from the MVP.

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

## Carried-Over Open Items

These are intentionally **not** in the MVP and must not be resolved silently:

1. Refresh-token rotation.
2. Bank transfer and QRIS (enum values exist; API rejects them).
3. Enforcing one active Leader per Area.
4. A photo upload endpoint (MVP carries `_key` strings only).
5. Concrete rate-limit values.
6. Adding the `leader` QR type to the mobile `QrPayloadType` enum.
7. Persistent logout revocation (`OQ-023`; the MVP clears the token client-side only).

See [`open-questions.md`](open-questions.md) for the approved decisions (`OQ-001` – `OQ-023`).
