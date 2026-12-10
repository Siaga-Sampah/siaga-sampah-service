# API Contract — Cash Handover (`/v1/cash-handovers`)

> Shared conventions: [README.md](README.md). Leader → Collector cash deposit (`OQ-005`, `FR-LEADER-005`, `FR-COLLECTOR-004`).  
> **Revision**: `amount` (not `nominal`), `giver_id` / `recipient_id` (role-neutral), `proof_photo_key`, nullable `confirmed_at`.

## Endpoints

| Method | Path | Description | Roles |
| :--- | :--- | :--- | :--- |
| `GET` | `/v1/cash-handovers` | Handover history for an Area | admin, leader, collector |
| `GET` | `/v1/cash-handovers/pending` | Awaiting Collector confirmation | collector |
| `POST` | `/v1/cash-handovers` | Submit deposit + photo proof | leader |
| `POST` | `/v1/cash-handovers/{id}/confirm` | One-tap confirm | collector |

---

## Cash handover object

```json
{
  "id": "70000000-0000-4000-8000-000000000001",
  "area_id": "a1000000-0000-4000-8000-000000000003",
  "giver_id": "20000000-0000-4000-8000-000000000001",
  "recipient_id": "20000000-0000-4000-8000-000000000002",
  "amount": 650000,
  "proof_photo_key": "proofs/2026-12/handover-01.jpg",
  "status": "waiting_confirmation",
  "submitted_at": "2026-12-09T16:00:00+07:00",
  "confirmed_at": null
}
```

`giver_id` and `recipient_id` both reference `users.id` (Leader and Collector respectively). `status`: `waiting_confirmation` | `confirmed`.

---

## 1. `GET /v1/cash-handovers`

```http
GET /v1/cash-handovers?area_id=a1000000-0000-4000-8000-000000000003&page=1&per_page=20
Authorization: Bearer <access_token>
```

| Query param | Type | Rule |
| :--- | :--- | :--- |
| `area_id` | UUID | Required; non-admin callers restricted to own Area. |
| `status` | enum | Optional: `waiting_confirmation` / `confirmed`. |
| `page`, `per_page` | integer | Defaults `1` / `20`. |

### Response `200 OK`

```json
{
  "data": [ { "id": "70000000-0000-4000-8000-000000000001", "area_id": "a1000000-0000-4000-8000-000000000003", "giver_id": "20000000-0000-4000-8000-000000000001", "recipient_id": "20000000-0000-4000-8000-000000000002", "amount": 650000, "proof_photo_key": "proofs/2026-12/handover-01.jpg", "status": "waiting_confirmation", "submitted_at": "2026-12-09T16:00:00+07:00", "confirmed_at": null } ],
  "meta": { "page": 1, "per_page": 20, "total": 2, "total_pages": 1 }
}
```

Sorted by `submitted_at` descending.

---

## 2. `GET /v1/cash-handovers/pending`

Drives the Collector's `Setoran Kas` banner. Absence is normal.

```http
GET /v1/cash-handovers/pending?area_id=a1000000-0000-4000-8000-000000000003
Authorization: Bearer <access_token>
```

### Response `200 OK` — none

```json
{ "data": null }
```

### Response `200 OK` — pending

```json
{
  "data": {
    "id": "70000000-0000-4000-8000-000000000001",
    "area_id": "a1000000-0000-4000-8000-000000000003",
    "giver_id": "20000000-0000-4000-8000-000000000001",
    "recipient_id": "20000000-0000-4000-8000-000000000002",
    "amount": 650000,
    "proof_photo_key": "proofs/2026-12/handover-01.jpg",
    "status": "waiting_confirmation",
    "submitted_at": "2026-12-09T16:00:00+07:00",
    "confirmed_at": null
  }
}
```

Returns the oldest `waiting_confirmation` row for the Area. Wrong Area → `403 permission_denied`.

---

## 3. `POST /v1/cash-handovers`

Leader submits `Serah Terima Kas`: amount + photo proof → `waiting_confirmation`. `giver_id` is derived from the Bearer token.

```http
POST /v1/cash-handovers
Authorization: Bearer <access_token>
Content-Type: application/json
Idempotency-Key: 4e9c2a71-8d3f-4b06-9a15-e2f3c4d5b6a7
```

```json
{
  "area_id": "a1000000-0000-4000-8000-000000000003",
  "recipient_id": "20000000-0000-4000-8000-000000000002",
  "amount": 650000,
  "proof_photo_key": "proofs/2026-12/handover-01.jpg"
}
```

### Response `201 Created`

```json
{
  "data": {
    "id": "70000000-0000-4000-8000-000000000002",
    "area_id": "a1000000-0000-4000-8000-000000000003",
    "giver_id": "20000000-0000-4000-8000-000000000001",
    "recipient_id": "20000000-0000-4000-8000-000000000002",
    "amount": 650000,
    "proof_photo_key": "proofs/2026-12/handover-01.jpg",
    "status": "waiting_confirmation",
    "submitted_at": "2026-12-10T12:30:00+07:00",
    "confirmed_at": null
  }
}
```

### Rules & validation

| Field | Type | Required | Rule |
| :--- | :--- | :---: | :--- |
| `area_id` | UUID | yes | Must be the Leader's own Area, else `403 permission_denied`. |
| `recipient_id` | UUID | yes | Must be a Collector assigned to that Area; wrong role → `404 not_found`. |
| `amount` | integer | yes | Must be `> 0` (`Nominal harus lebih dari 0.`). |
| `proof_photo_key` | string | yes | Non-empty live-camera photo filename (`Foto bukti wajib dilampirkan.`). |

- `giver_id` and `status`/`submitted_at` are server-set; clients cannot supply them.
- No requirement to attach individual dues receipts in MVP; the amount is entered manually by the Leader.

### Errors

| HTTP | Code | Condition |
| :--- | :--- | :--- |
| `400` | `validation_error` | `amount <= 0`, empty `proof_photo_key`, missing fields. |
| `403` | `permission_denied` | Area is not the Leader's. |
| `404` | `not_found` | Area, giver, or recipient unknown / wrong role. |

---

## 4. `POST /v1/cash-handovers/{id}/confirm`

Collector's one-tap `Konfirmasi Setoran`. No body; status locks to `confirmed`.

```http
POST /v1/cash-handovers/70000000-0000-4000-8000-000000000001/confirm
Authorization: Bearer <access_token>
```

### Response `200 OK`

```json
{
  "data": {
    "id": "70000000-0000-4000-8000-000000000001",
    "area_id": "a1000000-0000-4000-8000-000000000003",
    "giver_id": "20000000-0000-4000-8000-000000000001",
    "recipient_id": "20000000-0000-4000-8000-000000000002",
    "amount": 650000,
    "proof_photo_key": "proofs/2026-12/handover-01.jpg",
    "status": "confirmed",
    "submitted_at": "2026-12-09T16:00:00+07:00",
    "confirmed_at": "2026-12-10T13:05:00+07:00"
  }
}
```

**Rules**: only `waiting_confirmation` → `confirmed` (`409 conflict` otherwise, `Setoran sudah dikonfirmasi.`); must belong to the Collector's Area (`403`); unknown ID → `404`; `confirmed_at` is server-set. No reject/undo endpoint in MVP. Confirmed handovers feed `deposit_total` in analytics.

---

## 5. State machine

```mermaid
stateDiagram-v2
    [*] --> waiting_confirmation: leader submit (amount + photo)
    waiting_confirmation --> confirmed: collector one-tap confirm
    confirmed --> [*]
```
