# Siaga Sampah API Contract — Overview & Conventions

> **Audience**: Mobile app team and backend app team. Shared source of truth for the HTTP REST JSON API that replaces the MVP mock repositories.  
> **Primary sources of truth**: `AGENTS.md`, `docs/requirements/requirements.md`, `docs/architecture/architecture.md`, `docs/database/erd.md`, `docs/open-questions.md`, and `packages/shared/lib/src/repositories/`.  
> **Revision (2026-12-11)**: aligns with the revised ERD — users as identity hub, login QRs on role profiles, `pending` dues status with cash token, four pickup statuses, no `pickup_time`, `_key` photo storage, and role documents.
> **Service extension (2026-12-11)**: media/photo fields are **full URLs on the wire** (`PUBLIC_BASE_URL/v1/medias/<key>`); the database stores only the object key. Upload with `POST /v1/medias` ([media.md](media.md)).

## Feature contracts

| Feature | Document | Main resource |
| :--- | :--- | :--- |
| Authentication & profile | [auth.md](auth.md) | `/v1/auth` |
| Area (RT) management | [area.md](area.md) | `/v1/areas` |
| Resident onboarding | [resident.md](resident.md) | `/v1/residents` |
| Pickup requests | [pickup-request.md](pickup-request.md) | `/v1/pickup-requests` |
| Collection scans | [collection-scan.md](collection-scan.md) | `/v1/collection-scans` |
| Sanitation dues | [dues-payment.md](dues-payment.md) | `/v1/dues-payments` |
| Media upload/download | [media.md](media.md) | `/v1/medias` |
| Cash handover | [cash-handover.md](cash-handover.md) | `/v1/cash-handovers` |
| Analytics | [analytics.md](analytics.md) | `/v1/analytics` |
| Role: Admin | [admin.md](admin.md) | Admin-only flows |
| Role: Leader | [leader.md](leader.md) | Leader-only flows |
| Role: Collector | [collector.md](collector.md) | Collector-only flows |

---

## 1. Base URL & versioning

```text
https://api.siaga-sampah.example/v1
```

- Version is in the path (`/v1`). Breaking changes require `/v2`; additive fields are non-breaking.
- `https` only. Base URL comes from `ApiConfig.baseUrl`; never hardcode it in app code.

## 2. Authentication — Bearer token

All endpoints except the two login endpoints require:

```http
Authorization: Bearer <access_token>
Content-Type: application/json
Accept: application/json
```

- Tokens are returned by `POST /v1/auth/admin/login` and `POST /v1/auth/qr/login` as `access_token` with `token_type: "Bearer"` and `expires_in` (seconds).
- The backend resolves user, `role`, `active`, and profile (including `area_id`) from the token. **Never trust a user ID sent in a body for the current user** — use `/v1/auth/me`.
- Missing/malformed/expired token → `401 Unauthorized`, code `unauthorized`. Valid token but wrong role or outside the user's Area → `403 Forbidden`, code `permission_denied`. Inactive account (`users.active = false`) → `403 permission_denied`.
- `POST /v1/auth/logout` revokes the presented token. Refresh-token rotation is reserved for a later phase.

## 3. Conventions

| Concern | Rule |
| :--- | :--- |
| JSON keys | **snake_case** in both request and response bodies (`rt_no`, `area_id`, `resident_name`, `photo_key`, `is` → `active`). |
| Dart mapping | The shared Dart models now use the same semantic names (`rtNo`, `areaId`, `address`, `userId`, `giverId`, `startPhotoKey`, `totalVolume`, etc.); the future DTO layer only converts snake_case JSON keys to camelCase (`rt_no` → `rtNo`, `area_qr_id` → `areaQrId`). |
| Enum values | **snake_case** (`in_progress`, `pending`, `extra_large`, `waiting_confirmation`). Dart `wireValue`s are converted at the boundary. |
| DB columns | snake_case and internal (see `docs/database/erd.md`); never exposed directly. |
| Identifiers | UUID v4 strings. QR payloads are `<type>:<uuid>` with type `area`, `collector`, `leader`, or `resident`. Dues token QRs carry the raw token string `TUN-YYMM-NNN`. |
| Money | `integer` whole Rupiah (`25000` = `Rp25.000`). |
| Instants | ISO 8601 with offset, e.g. `2026-12-10T09:20:00+07:00`. MVP uses `+07:00` (WIB). |
| Date only | `YYYY-MM-DD` (`pickup_date`). **There is no `pickup_time`** — collection may happen any time that day. |
| Period | `YYYY-MM` (`2026-12`), maps to `MonthYear`. |
| Lists | Paginated: `?page=1&per_page=20` (`per_page` max `100`, default `20`). Newest-first unless documented otherwise. |
| Filtering | Query params named after JSON fields (`status`, `area_id`, `from`, `to`). |
| Soft delete | `DELETE` → `204`; row is marked `deleted = true` and never returned. Referenced rows may return `409`. |
| Idempotency | `POST` endpoints creating state accept optional `Idempotency-Key`. Recommended for pickup submit, dues submit, handover submit. |
| Unknown fields | Ignored (forward compatible). |
| Null | Explicit `null` clears a value on `PATCH`; omitted fields are unchanged. |
| Photo fields | Wire: **full media URL**. Database: **object key only** (`*_photo_key` / `photo_key`). Upload via `POST /v1/medias`; bucket/prefix/CDN are app config. |

## 4. Success response envelope

Single resource:

```json
{ "data": { "id": "3f8e2c1a-9b4d-4e7f-8a21-6c5d0e9f1a11" } }
```

Collection:

```json
{
  "data": [ { "id": "3f8e2c1a-9b4d-4e7f-8a21-6c5d0e9f1a11" } ],
  "meta": { "page": 1, "per_page": 20, "total": 1, "total_pages": 1 }
}
```

Actions returning no body use `204 No Content`.

## 5. Error response envelope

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

`code` is stable and maps to `ExceptionCode` in `packages/core`. `message` is Indonesian UI copy (`OQ-014`). `details` appears only for `validation_error`, keyed by snake_case field name. `trace_id` correlates logs.

| HTTP | `error.code` | When |
| :--- | :--- | :--- |
| `400` | `validation_error` | Malformed JSON, missing/invalid fields, H-1 date violation. |
| `401` | `auth_error` | Wrong email/phone/password or invalid QR credentials. |
| `401` | `unauthorized` | Missing, malformed, or expired Bearer token. |
| `403` | `permission_denied` | Wrong role, inactive account, or resource outside the user's Area. |
| `404` | `not_found` | Resource or QR/token not found. |
| `409` | `conflict` | Invalid state transition, duplicate period, referenced row on delete. |
| `422` | `quota_exceeded` | More than 5 pickup requests for one Area on one date. |
| `429` | `rate_limited` | Rate limit exceeded (reserved). |
| `500` | `unexpected_error` | Unhandled server error. |

Network failures (`network_error`, `network_timeout`) are client-side.

## 6. Roles & permissions summary

| Endpoint group | admin | leader | resident | collector |
| :--- | :---: | :---: | :---: | :---: |
| `POST /auth/admin/login` | ✔ | — | — | — |
| `POST /auth/qr/login` | — | ✔ | ✔ | ✔ |
| `GET/PATCH /auth/me`, `POST /auth/logout` | ✔ | ✔ | ✔ | ✔ |
| `/areas` (all) | ✔ | — | — | — |
| `/residents` | — | ✔ (own Area) | own profile via `/auth/me` | — |
| `GET /pickup-requests` | ✔ | ✔ (own Area) | — | — |
| `GET /pickup-requests/mine` | — | — | ✔ | — |
| `GET /pickup-requests/today`, `/{id}/complete` | — | — | — | ✔ (own Area) |
| `POST /pickup-requests`, `/count` | — | — | ✔ | — |
| `POST /pickup-requests/{id}/approve\|/reject` | — | ✔ (own Area) | — | — |
| `/collection-scans` (read) | ✔ | ✔ (own Area) | — | ✔ (own Area) |
| `/collection-scans/start\|/{id}/complete` | — | — | — | ✔ |
| `/dues-payments` (read) | ✔ | ✔ (own Area) | own via `/mine` | — |
| `POST /dues-payments` | — | — | ✔ | — |
| `/dues-payments/by-token`, `/{id}/confirm\|/reject` | — | ✔ (own Area) | — | — |
| `/cash-handovers` (read, submit) | ✔ | ✔ (own Area) | — | ✔ (read own Area) |
| `/cash-handovers/pending`, `/{id}/confirm` | — | — | — | ✔ |
| `GET /analytics` | ✔ (all RTs) | ✔ (own Area) | — | ✔ (own Area) |
| `/medias` (upload/download) | public | public | public | public |

"Own Area" means the `area_id` in the caller's profile. Other Areas → `403 permission_denied` (not `404`, to avoid leaking existence).

## 7. Enum reference

| Enum | Wire values |
| :--- | :--- |
| role | `admin`, `leader`, `resident`, `collector` |
| pickup status | `submitted`, `scheduled`, `completed`, `rejected` |
| dues status | `unpaid`, `pending`, `paid`, `rejected` |
| payment method | `cash`, `bank_transfer`, `qris` (only `cash` active in MVP) |
| handover status | `waiting_confirmation`, `confirmed` |
| collection status | `in_progress`, `completed` |
| waste category | `organic`, `inorganic`, `mixed` |
| estimated volume | `small`, `medium`, `large`, `extra_large` (120 / 320 / 450 / 800 L) |
| QR type | `area`, `collector`, `leader`, `resident` |

## 8. Business rules

- **QR onboarding** (`OQ-002`): Admin creates Areas and issues `AreaID`, Leader/Collector login QRs; Leader issues Resident login QRs. Leader scans `leader:` QR, Collector `collector:`, Resident `resident:`, Admin uses email/phone + password.
- **Pickup** (`OQ-004`): `pickup_date >= today + 1`; max **5 per Area per date** counting all statuses. Leader sees Today & Future, approves → `scheduled` or rejects → `rejected`. Collector sees Today + `scheduled`, marks `completed` (no QR). **No `pickup_time`** and **no collector cancel/reject**.
- **Dues** (`OQ-005`): cash only. `unpaid → pending → paid | rejected`. Resident's payment QR contains `TUN-YYMM-NNN`; Leader scans → `GET /by-token` → `POST /{id}/confirm`.
- **Handover** (`OQ-005`): `waiting_confirmation → confirmed` by Collector.
- **Routine scans** (`OQ-003`): `in_progress → completed`, both stages require live-camera photo keys; independent of pickup requests.
- **Leader count**: multiple Leader rows per Area are technically possible; operationally one. Only `users.active` exists in MVP.

## 9. State machines

```mermaid
stateDiagram-v2
    direction LR
    state "Pickup request" as P {
        submitted --> scheduled: leader approve
        submitted --> rejected: leader reject
        scheduled --> completed: collector complete
    }
    state "Dues payment" as D {
        unpaid --> pending: resident submit cash + token
        pending --> paid: leader confirm by token
        pending --> rejected: leader reject
        rejected --> pending: resident re-submit (new token)
    }
    state "Cash handover" as H {
        waiting_confirmation --> confirmed: collector confirm
    }
    state "Collection scan" as C {
        in_progress --> completed: 02 Selesai + photo + volume
    }
```

## 10. Open items — not in MVP

1. Refresh token / rotation — reserved.
2. Bank transfer and QRIS — shown but disabled (`OQ-005`); API rejects them.
3. Active-leader-per-Area uniqueness — reserved for a later phase.
4. Photo upload endpoint — now provided by the service at `POST /v1/medias` ([media.md](media.md)); mobile DTO field names still use `*_photo_key`.
5. Rate-limit values — reserved.
6. `leader` QR type must be added to `QrPayloadType` in Dart (`area`, `collector`, `resident`, `operation` today).
