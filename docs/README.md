# Siaga Sampah Service Documentation

This directory carries the shared Siaga Sampah contract so `siaga-sampah-service` can be developed independently of `siaga-sampah-mobile`.

> **Provenance**: the contract files below were copied verbatim from `siaga-sampah-mobile` on 2026-12-11. They are intentionally unchanged so both repositories agree. When the contract changes upstream, sync deliberately and review the diff.

## Index

| Document | Use it for |
| :--- | :--- |
| [Service Architecture](architecture/service-architecture.md) | Backend responsibilities, roles, architecture, and repository layout. |
| [Requirements](requirements/requirements.md) | Product scope, roles, functional/non-functional requirements, workflows, screen inventory. |
| [Architecture](architecture/architecture.md) | System context, layering, domain entities, mock-to-API migration assumptions. |
| [Database ERD](database/erd.md) | **Authoritative** PostgreSQL schema: tables, keys, indexes, enums, soft delete and audit conventions. |
| [API Contract](api/README.md) | **Authoritative** HTTP contract: conventions, envelopes, errors, permission matrix, state machines. |
| [API Endpoint Index](api/endpoint-index.md) | Full endpoint surface and authentication summary. |
| [Media API](api/media.md) | Shared image upload/download and the URL ↔ key convention. |
| [API feature files](api/) | Per-resource request/response details (`auth`, `areas`, `residents`, `pickup-requests`, `collection-scans`, `dues-payments`, `cash-handovers`, `analytics`, `media`, role flows). |
| [Open Questions](open-questions.md) | Conflicts and **approved** stakeholder decisions (`OQ-001`–`OQ-023`). |
| [Implementation Plan](implementation-plan.md) | Rust service architecture and phased delivery plan for this repository. |
| [Testing](testing.md) | Test strategy, commands, and database test setup. |
| [Roadmap](roadmap.md) | Delivery roadmap and deferred items. |
| [Concept Report](concept/Laporan_Konsep.pdf) | Original product concept (Indonesian). |

## Reading order for a new contributor

1. `README.md` at the repository root.
2. `AGENTS.md` engineering rules.
3. `api/README.md` and `database/erd.md`.
4. The feature file for the module you are touching.
5. `open-questions.md` before questioning any behavior.

## Rules

- The ERD and API contract win over prose documents.
- Approved decisions in `open-questions.md` win over older requirement text.
- Do not edit the vendored contract to make code pass. Change the code, or get an approved contract change first.
