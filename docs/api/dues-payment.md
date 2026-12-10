# API Contract — Sanitation Dues (`/v1/dues-payments`)

> Shared conventions: [README.md](README.md). Cash-only dues (`OQ-005`, `FR-LEADER-004`, `FR-RESIDENT-003`, `FR-RESIDENT-004`).  
> **Revision**: table `dues_payments`, status `pending`, cash `token` verified by QR scan, `paid_at` added, amount field named `amount`.

## Endpoints

| Method | Path | Description | Roles |
| :--- | :--- | :--- | :--- |
| `GET` | `/v1/dues-payments` | Area dues by period/status | admin, leader |
| `GET` | `/v1/dues-payments/mine` | Caller's payment history | resident |
| `GET` | `/v1/dues-payments/pending` | Awaiting Leader confirmation | leader |
| `GET` | `/v1/dues-payments/by-token` | Validate a cash token from scanned QR | leader |
| `POST` | `/v1/dues-payments` | Submit cash payment (upsert per period) | resident |
| `POST` | `/v1/dues-payments/{id}/confirm` | `pending` → `paid` | leader |
| `POST` | `/v1/dues-payments/{id}/reject` | `pending` → `rejected` | leader |
| `GET` | `/v1/dues-payments/{id}/receipt` | Receipt data | resident, leader |

---

## Dues payment object

```json
{
  "id": "40000000-0000-4000-8000-000000000001",
  "area_id": "a1000000-0000-4000-8000-000000000003",
  "user_id": "30000000-0000-4000-8000-000000000001",
  "user_name": "Budi Santoso",
  "user_address": "Blok A2 No. 05",
  "period": "2026-12",
  "amount": 25000,
  "method": "cash",
  "status": "pending",
  "token": "TUN-2612-001",
  "paid_at": "2026-12-10T09:00:00+07:00",
  "confirmed_by": null,
  "confirmed_at": null,
  "rejection_reason": null
}
```

- `period`: `YYYY-MM` → `period_month` + `period_year`. `amount` is whole Rupiah.
- `status`: `unpaid` | `pending` | `paid` | `rejected`.
- `method`: `cash` | `bank_transfer` | `qris` — **only `cash` active in MVP**.
- `token`: `TUN-YYMM-NNN`, unique per period, shown by the Resident as a QR.

---

## 1. `GET /v1/dues-payments`

```http
GET /v1/dues-payments?area_id=a1000000-0000-4000-8000-000000000003&period=2026-12&status=pending&page=1&per_page=20
Authorization: Bearer <access_token>
```

| Query param | Type | Rule |
| :--- | :--- | :--- |
| `area_id` | UUID | Required for leader; must match token Area. |
| `period` | `YYYY-MM` | Optional. |
| `status` | enum | Optional single status. |
| `page`, `per_page` | integer | Defaults `1` / `20`. |

### Response `200 OK`

```json
{
  "data": [ { "id": "40000000-0000-4000-8000-000000000001", "area_id": "a1000000-0000-4000-8000-000000000003", "user_id": "30000000-0000-4000-8000-000000000001", "user_name": "Budi Santoso", "user_address": "Blok A2 No. 05", "period": "2026-12", "amount": 25000, "method": "cash", "status": "pending", "token": "TUN-2612-001", "paid_at": "2026-12-10T09:00:00+07:00", "confirmed_by": null, "confirmed_at": null, "rejection_reason": null } ],
  "meta": { "page": 1, "per_page": 20, "total": 5, "total_pages": 1 }
}
```

Sorted by `user_name` ascending.

---

## 2. `GET /v1/dues-payments/mine`

Resident's `History Pembayaran`; caller comes from the token.

```http
GET /v1/dues-payments/mine?year=2026&period=2026-12&page=1&per_page=20
Authorization: Bearer <access_token>
```

Response: same object shape, sorted by period descending. `unpaid` rows are included so `Pembayaran` can show the current month's bill.

---

## 3. `GET /v1/dues-payments/pending`

Leader dashboard `Perlu konfirmasi` list.

```http
GET /v1/dues-payments/pending?area_id=a1000000-0000-4000-8000-000000000003
Authorization: Bearer <access_token>
```

### Response `200 OK`

```json
{
  "data": [ { "id": "40000000-0000-4000-8000-000000000002", "user_name": "Siti Aminah", "period": "2026-12", "amount": 25000, "method": "cash", "status": "pending", "token": "TUN-2612-002", "paid_at": "2026-12-10T09:20:00+07:00" } ],
  "meta": { "page": 1, "per_page": 20, "total": 1, "total_pages": 1 }
}
```

---

## 4. `GET /v1/dues-payments/by-token`

Validates the token carried in the Resident's QR. The raw QR payload is the token string `TUN-2612-002` (not a `type:uuid` payload). After validation the app shows the details and asks the Leader to tap `Konfirmasi Lunas` (§6).

```http
GET /v1/dues-payments/by-token?token=TUN-2612-002
Authorization: Bearer <access_token>
```

### Response `200 OK`

```json
{
  "data": {
    "id": "40000000-0000-4000-8000-000000000002",
    "area_id": "a1000000-0000-4000-8000-000000000003",
    "user_name": "Siti Aminah",
    "user_address": "Blok B1 No. 12",
    "period": "2026-12",
    "amount": 25000,
    "method": "cash",
    "status": "pending",
    "token": "TUN-2612-002",
    "paid_at": "2026-12-10T09:20:00+07:00"
  }
}
```

### Rules & errors

- Token must belong to the Leader's Area, else `404 not_found` (do not leak other Areas).
- `status` must be `pending`, else `409 conflict` (`Pembayaran tidak menunggu konfirmasi.`).
- Missing/blank token → `400 validation_error`.

---

## 5. `POST /v1/dues-payments`

Resident submits cash for a period. Upsert keyed by `(user_id, period_year, period_month)`; a new row is `unpaid`, re-submitting an `unpaid`/`rejected` row reuses it and assigns a **new** token.

```http
POST /v1/dues-payments
Authorization: Bearer <access_token>
Content-Type: application/json
Idempotency-Key: 7d3a9f10-2b5c-4e68-a091-c2d3e4f5a6b7
```

```json
{
  "period": "2026-12",
  "amount": 25000
}
```

### Response `201 Created` (new) / `200 OK` (reuse)

```json
{
  "data": {
    "id": "40000000-0000-4000-8000-000000000002",
    "area_id": "a1000000-0000-4000-8000-000000000003",
    "user_id": "30000000-0000-4000-8000-000000000001",
    "user_name": "Budi Santoso",
    "user_address": "Blok A2 No. 05",
    "period": "2026-12",
    "amount": 25000,
    "method": "cash",
    "status": "pending",
    "token": "TUN-2612-003",
    "paid_at": "2026-12-10T11:05:00+07:00",
    "confirmed_by": null,
    "confirmed_at": null,
    "rejection_reason": null
  }
}
```

### Rules & validation

| Field | Type | Required | Rule |
| :--- | :--- | :---: | :--- |
| `period` | `YYYY-MM` | yes | Valid month `01..12`. |
| `amount` | integer | yes | Must be `> 0` (`Nominal harus lebih dari 0.`). |

- `user_id`, `area_id`, `user_name`, `user_address` come from the token.
- `method` is forced to `cash`. `bank_transfer` / `qris` → `400 validation_error` in MVP (`OQ-005`).
- Existing `paid` or `pending` row → `409 conflict`.
- `token` generated as `TUN-YYMM-NNN`, unique per period; regenerated on re-submit.
- `paid_at` is set server-side to the claim time; `confirmed_at` stays `null`.

### Errors

| HTTP | Code | Condition |
| :--- | :--- | :--- |
| `400` | `validation_error` | Bad period, `amount <= 0`, non-cash method. |
| `403` | `permission_denied` | Resident not bound to an Area / incomplete profile. |
| `404` | `not_found` | Resident account missing. |
| `409` | `conflict` | Period already `paid` or `pending`. |

---

## 6. `POST /v1/dues-payments/{id}/confirm`

Leader `Konfirmasi Lunas` after scanning the token QR (§4). No body.

```http
POST /v1/dues-payments/40000000-0000-4000-8000-000000000002/confirm
Authorization: Bearer <access_token>
```

### Response `200 OK`

```json
{
  "data": {
    "id": "40000000-0000-4000-8000-000000000002",
    "user_name": "Siti Aminah",
    "period": "2026-12",
    "amount": 25000,
    "status": "paid",
    "token": "TUN-2612-002",
    "paid_at": "2026-12-10T09:20:00+07:00",
    "confirmed_by": "20000000-0000-4000-8000-000000000001",
    "confirmed_at": "2026-12-10T10:05:00+07:00"
  }
}
```

**Rules**: only `pending` → `paid` (`409 conflict` otherwise); must belong to Leader's Area (`403`); `confirmed_by =` Leader's `users.id`; `confirmed_at = now`. The token cannot be reused once paid.

---

## 7. `POST /v1/dues-payments/{id}/reject`

Leader `Tolak`.

```json
{ "reason": "Uang tidak sesuai nominal." }
```

`reason` optional; empty becomes `null`. Response: `status: "rejected"`, `rejection_reason` set. Only `pending` → `rejected` (`409 conflict` otherwise). The Resident may re-submit the period afterwards and gets a new token.

---

## 8. `GET /v1/dues-payments/{id}/receipt`

Data behind `Detail Pembayaran` / `Download Struk Pembayaran` (`RES-06`).

```http
GET /v1/dues-payments/40000000-0000-4000-8000-000000000001/receipt
Authorization: Bearer <access_token>
```

### Response `200 OK`

```json
{
  "data": {
    "transaction_id": "40000000-0000-4000-8000-000000000001",
    "user_name": "Budi Santoso",
    "period_label": "Desember 2026",
    "amount": 25000,
    "method": "cash",
    "paid_at": "2026-12-10T09:00:00+07:00"
  }
}
```

| HTTP | Code | Condition |
| :--- | :--- | :--- |
| `403` | `permission_denied` | Caller is neither the owning Resident nor a Leader of that Area. |
| `404` | `not_found` | Payment unknown. |
| `409` | `conflict` | Payment not yet `paid`. |

---

## 9. Token flow

```mermaid
sequenceDiagram
    participant R as Resident
    participant API as API
    participant L as Leader
    R->>API: POST /dues-payments {period, amount}
    API-->>R: 201 {status: pending, token: TUN-2612-002, paid_at}
    Note over R: App shows QR with raw token string
    R->>L: show QR + hand over cash
    L->>API: GET /dues-payments/by-token?token=TUN-2612-002
    API-->>L: 200 {user_name, period, amount, status: pending}
    L->>API: POST /dues-payments/{id}/confirm
    API-->>L: 200 {status: paid, confirmed_at}
```

## 10. State machine

```mermaid
stateDiagram-v2
    [*] --> unpaid: period starts
    unpaid --> pending: resident submit cash + token
    pending --> paid: leader scans token and confirms
    pending --> rejected: leader reject
    rejected --> pending: resident re-submit (new token)
    paid --> [*]
```
