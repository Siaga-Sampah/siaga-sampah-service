# API Contract — Role: Leader / Ketua RT (`apps/leader`)

> Shared conventions: [README.md](README.md). Feature details: [auth.md](auth.md), [resident.md](resident.md), [pickup-request.md](pickup-request.md), [dues-payment.md](dues-payment.md), [cash-handover.md](cash-handover.md), [analytics.md](analytics.md).  
> Leader is bound to an Area via the `leader:` login QR issued by Admin. Multiple Leader rows per Area are technically possible in MVP; operationally one.

## 1. Endpoint index

| Step | Method | Path | Purpose | Feature doc |
| :--- | :--- | :--- | :--- | :--- |
| 1 | `POST` | `/v1/auth/qr/login` | Scan `leader:` QR to sign in | [auth.md](auth.md) |
| 2 | `GET` / `PATCH` | `/v1/auth/me` | Read / edit own profile | [auth.md](auth.md) |
| 3 | `POST` | `/v1/residents` | Generate Resident account + `resident:` QR | [resident.md](resident.md) |
| 4 | `GET` / `PATCH` / `DELETE` | `/v1/residents` | `Data Warga` list / edit / delete | [resident.md](resident.md) |
| 5 | `GET` | `/v1/pickup-requests` | Day-grouped Task list (Today & Future) | [pickup-request.md](pickup-request.md) |
| 6 | `POST` | `/v1/pickup-requests/{id}/approve` | `Terima` → `scheduled` | [pickup-request.md](pickup-request.md) |
| 7 | `POST` | `/v1/pickup-requests/{id}/reject` | `Tolak` → `rejected` | [pickup-request.md](pickup-request.md) |
| 8 | `GET` | `/v1/dues-payments/pending` | `Perlu konfirmasi` list | [dues-payment.md](dues-payment.md) |
| 9 | `GET` | `/v1/dues-payments/by-token` | Validate token from Resident QR | [dues-payment.md](dues-payment.md) |
| 10 | `POST` | `/v1/dues-payments/{id}/confirm` | `Konfirmasi Lunas` | [dues-payment.md](dues-payment.md) |
| 11 | `POST` | `/v1/dues-payments/{id}/reject` | `Tolak` cash payment | [dues-payment.md](dues-payment.md) |
| 12 | `GET` / `POST` | `/v1/cash-handovers` | Deposit history / `Serah Terima Kas` | [cash-handover.md](cash-handover.md) |
| 13 | `GET` | `/v1/analytics?period=YYYY-MM&area_id=...` | RT analytics | [analytics.md](analytics.md) |

All requests require `Authorization: Bearer <access_token>` except step 1.

---

## 2. Sign in by `leader:` QR

### Request body

```http
POST /v1/auth/qr/login
Content-Type: application/json
```

```json
{
  "qr_code": "leader:b2000000-0000-4000-8000-000000000001",
  "role": "leader"
}
```

### Response body — `200 OK`

```json
{
  "data": {
    "user": {
      "id": "20000000-0000-4000-8000-000000000001",
      "role": "leader",
      "email": null,
      "phone": null,
      "active": true,
      "profile": {
        "id": "a2000000-0000-4000-8000-000000000001",
        "user_id": "20000000-0000-4000-8000-000000000001",
        "area_id": "a1000000-0000-4000-8000-000000000003",
        "login_qr_id": "b2000000-0000-4000-8000-000000000001",
        "name": "Hendra Wijaya",
        "photo_key": null
      },
      "profile_complete": true
    },
    "is_new_user": false,
    "access_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
    "token_type": "Bearer",
    "expires_in": 86400
  }
}
```

**Rules**: QR type must be `leader` (issued by Admin via `POST /v1/areas`); wrong type → `401 auth_error`; unknown QR → `404 not_found`. Set own name via `PATCH /v1/auth/me`.

---

## 3. Generate a Resident

### Request body

```http
POST /v1/residents
Authorization: Bearer <access_token>
Content-Type: application/json
```

```json
{ "area_id": "a1000000-0000-4000-8000-000000000003" }
```

### Response body — `201 Created`

```json
{
  "data": {
    "id": "a3000000-0000-4000-8000-000000000009",
    "user_id": "30000000-0000-4000-8000-000000000009",
    "area_id": "a1000000-0000-4000-8000-000000000003",
    "login_qr": "resident:d1000000-0000-4000-8000-000000000009",
    "name": null,
    "photo_key": null,
    "address": null,
    "family_count": 0,
    "created_at": "2026-12-10T09:05:00+07:00"
  }
}
```

**Rules**: `area_id` must be the Leader's own Area (`403` otherwise). Leader shares the `resident:` QR offline; Resident completes name/address after scanning.

---

## 4. Edit resident (`Data Warga`)

### Request body

```http
PATCH /v1/residents/30000000-0000-4000-8000-000000000001
Authorization: Bearer <access_token>
Content-Type: application/json
```

```json
{
  "name": "Budi Santoso",
  "family_count": 5,
  "address": "Blok A2 No. 05"
}
```

### Response body — `200 OK`

```json
{
  "data": {
    "id": "a3000000-0000-4000-8000-000000000001",
    "user_id": "30000000-0000-4000-8000-000000000001",
    "area_id": "a1000000-0000-4000-8000-000000000003",
    "login_qr": "resident:d1000000-0000-4000-8000-000000000001",
    "name": "Budi Santoso",
    "photo_key": null,
    "address": "Blok A2 No. 05",
    "family_count": 5,
    "created_at": "2026-12-01T07:00:00+07:00"
  }
}
```

**Rules**: only `name`, `family_count`, `address`, `photo_key` editable (`OQ-012`); `family_count >= 1` when provided. No `nik_kk` / `phone` in MVP.

---

## 5. Approve / reject a pickup request

### Request

```http
GET /v1/pickup-requests?area_id=a1000000-0000-4000-8000-000000000003&from=2026-12-10&status=submitted
Authorization: Bearer <access_token>
```

```http
POST /v1/pickup-requests/50000000-0000-4000-8000-000000000003/approve
Authorization: Bearer <access_token>
```

### Response body — `200 OK`

```json
{
  "data": {
    "id": "50000000-0000-4000-8000-000000000003",
    "area_id": "a1000000-0000-4000-8000-000000000003",
    "user_id": "30000000-0000-4000-8000-000000000001",
    "user_name": "Budi Santoso",
    "user_address": "Blok A2 No. 05",
    "event_type": "Pengajian",
    "pickup_date": "2026-12-12",
    "status": "scheduled",
    "reviewed_by": "20000000-0000-4000-8000-000000000001",
    "reviewed_at": "2026-12-10T07:30:00+07:00",
    "rejection_reason": null,
    "completed_by": null,
    "completed_at": null,
    "notes": "Mohon diambil pagi.",
    "created_at": "2026-12-09T11:00:00+07:00"
  }
}
```

Reject: body `{ "reason": "Jadwal bentrok dengan pengangkutan rutin." }` → `status: "rejected"`. **Rules**: only `submitted` may be approved/rejected; `409 conflict` otherwise. No `pickup_time`. Rejected requests still count toward 5/day.

---

## 6. Confirm dues by scanned token

### Request

```http
GET /v1/dues-payments/pending?area_id=a1000000-0000-4000-8000-000000000003
Authorization: Bearer <access_token>
```

```http
GET /v1/dues-payments/by-token?token=TUN-2612-002
Authorization: Bearer <access_token>
```

```http
POST /v1/dues-payments/40000000-0000-4000-8000-000000000002/confirm
Authorization: Bearer <access_token>
```

### Response body — `200 OK`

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
    "status": "paid",
    "token": "TUN-2612-002",
    "paid_at": "2026-12-10T09:20:00+07:00",
    "confirmed_by": "20000000-0000-4000-8000-000000000001",
    "confirmed_at": "2026-12-10T10:05:00+07:00",
    "rejection_reason": null
  }
}
```

**Rules**: scan shows details → explicit `Konfirmasi Lunas` tap. Only `pending` → `paid` (`409` otherwise); wrong Area → `403`; unknown token → `404`. Reject alternative: `POST /{id}/reject` with optional `reason`.

---

## 7. Submit cash handover

### Request body

```http
POST /v1/cash-handovers
Authorization: Bearer <access_token>
Content-Type: application/json
```

```json
{
  "area_id": "a1000000-0000-4000-8000-000000000003",
  "recipient_id": "20000000-0000-4000-8000-000000000002",
  "amount": 650000,
  "proof_photo_key": "proofs/2026-12/handover-01.jpg"
}
```

### Response body — `201 Created`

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
    "submitted_at": "2026-12-10T12:30:00+07:00",
    "confirmed_at": null
  }
}
```

`giver_id` comes from the token; `amount > 0`, photo required, recipient must be a Collector in the Area.

---

## 8. RT analytics

### Request

```http
GET /v1/analytics?period=2026-12&area_id=a1000000-0000-4000-8000-000000000003
Authorization: Bearer <access_token>
```

### Response body — `200 OK` (abbreviated)

```json
{
  "data": {
    "period": "2026-12",
    "resident_count": 5,
    "paid_households": 3,
    "unpaid_households": 2,
    "dues_collected": 75000,
    "dues_target": 125000,
    "routine_pickups": 18,
    "extra_pickups": 4,
    "total_volume": 4.28,
    "deposit_total": 1150000,
    "predicted_volume": 4.6,
    "trend": [],
    "area_breakdown": []
  }
}
```

---

## 9. Daily flow

```mermaid
flowchart TD
    A["Scan leader: QR"] --> B["GET /auth/me"]
    B --> C["POST /residents<br/>issue resident: QR"]
    C --> D["GET /pickup-requests<br/>Today and Future"]
    D --> E{"Decision"}
    E -->|Terima| F["POST /{id}/approve"]
    E -->|Tolak| G["POST /{id}/reject"]
    F --> H["GET /dues-payments/pending"]
    G --> H
    H --> I["Scan token QR then POST /{id}/confirm or /reject"]
    I --> J["POST /cash-handovers<br/>Serah Terima Kas"]
    J --> K["GET /analytics"]
```

## 10. Leader-specific rules

| Rule | Detail |
| :--- | :--- |
| Area scope | Every `area_id` must equal the token profile's; mismatch → `403 permission_denied`. |
| Login QR | `leader:` QR issued by Admin (`POST /v1/areas`); requires `leader` QR type in Dart. |
| Past requests hidden | Leader default `from = today`; no past approval. |
| Cash only | `method` always `cash`; dues confirmed by token QR + explicit tap. |
| No collector actions | Confirming handovers or completing scans → `403 permission_denied`. |
| Leader count | Multiple Leader rows per Area possible in DB; operationally one (MVP limitation). |
