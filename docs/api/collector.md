# API Contract — Role: Collector / Petugas (`apps/collector`)

> Shared conventions: [README.md](README.md). Feature details: [auth.md](auth.md), [pickup-request.md](pickup-request.md), [collection-scan.md](collection-scan.md), [cash-handover.md](cash-handover.md), [analytics.md](analytics.md).  
> Collector is bound to an Area via the `collector:` login QR issued by Admin.

## 1. Endpoint index

| Step | Method | Path | Purpose | Feature doc |
| :--- | :--- | :--- | :--- | :--- |
| 1 | `POST` | `/v1/auth/qr/login` | Scan `collector:` QR | [auth.md](auth.md) |
| 2 | `GET` / `PATCH` | `/v1/auth/me` | Read / edit own profile | [auth.md](auth.md) |
| 3 | `GET` | `/v1/pickup-requests/today` | Today's `scheduled` tasks | [pickup-request.md](pickup-request.md) |
| 4 | `POST` | `/v1/pickup-requests/{id}/complete` | Mark resident pickup `completed` (no QR) | [pickup-request.md](pickup-request.md) |
| 5 | `GET` | `/v1/collection-scans/active` | Resume unfinished routine scan | [collection-scan.md](collection-scan.md) |
| 6 | `POST` | `/v1/collection-scans/start` | `01 Mulai` + arrival photo | [collection-scan.md](collection-scan.md) |
| 7 | `POST` | `/v1/collection-scans/{id}/complete` | `02 Selesai` + photo + volume | [collection-scan.md](collection-scan.md) |
| 8 | `GET` | `/v1/collection-scans` | Proof list with filters | [collection-scan.md](collection-scan.md) |
| 9 | `GET` | `/v1/cash-handovers/pending` | Pending deposit banner | [cash-handover.md](cash-handover.md) |
| 10 | `POST` | `/v1/cash-handovers/{id}/confirm` | One-tap confirm | [cash-handover.md](cash-handover.md) |
| 11 | `GET` | `/v1/analytics?period=YYYY-MM&area_id=...` | Collector analytics | [analytics.md](analytics.md) |

All requests require `Authorization: Bearer <access_token>` except step 1.

---

## 2. Sign in by `collector:` QR

### Request body

```http
POST /v1/auth/qr/login
Content-Type: application/json
```

```json
{
  "qr_code": "collector:c2000000-0000-4000-8000-000000000003",
  "role": "collector"
}
```

### Response body — `200 OK`

```json
{
  "data": {
    "user": {
      "id": "20000000-0000-4000-8000-000000000002",
      "role": "collector",
      "email": null,
      "phone": null,
      "active": true,
      "profile": {
        "id": "a2000000-0000-4000-8000-000000000002",
        "user_id": "20000000-0000-4000-8000-000000000002",
        "area_id": "a1000000-0000-4000-8000-000000000003",
        "login_qr_id": "c2000000-0000-4000-8000-000000000003",
        "name": "Andi Pratama",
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

**Rules**: QR type must be `collector` (issued by Admin); wrong type → `401 auth_error`; unknown → `404 not_found`.

---

## 3. Today's approved tasks

### Request

```http
GET /v1/pickup-requests/today?area_id=a1000000-0000-4000-8000-000000000003
Authorization: Bearer <access_token>
```

### Response body — `200 OK`

```json
{
  "data": [
    {
      "id": "50000000-0000-4000-8000-000000000001",
      "user_name": "Budi Santoso",
      "user_address": "Blok A2 No. 05",
      "event_type": "Pernikahan",
      "pickup_date": "2026-12-10",
      "status": "scheduled"
    }
  ],
  "meta": { "page": 1, "per_page": 20, "total": 1, "total_pages": 1 }
}
```

Only `pickup_date == today` and `status == scheduled`. No `pickup_time` field exists. Wrong Area → `403`.

### Complete a resident pickup

```http
POST /v1/pickup-requests/50000000-0000-4000-8000-000000000001/complete
Authorization: Bearer <access_token>
```

### Response body — `200 OK`

```json
{
  "data": {
    "id": "50000000-0000-4000-8000-000000000001",
    "area_id": "a1000000-0000-4000-8000-000000000003",
    "user_name": "Budi Santoso",
    "event_type": "Pernikahan",
    "pickup_date": "2026-12-10",
    "status": "completed",
    "completed_by": "20000000-0000-4000-8000-000000000002",
    "completed_at": "2026-12-10T11:20:00+07:00"
  }
}
```

No body and **no QR scan** — resident event pickup completion is separate from routine collection. Only `scheduled` → `completed` (`409` otherwise); `completed_by =` Collector's `users.id`. No cancel/reject action exists.

---

## 4. `01 Mulai` — routine scan

### Request body

```http
POST /v1/collection-scans/start
Authorization: Bearer <access_token>
Content-Type: application/json
Idempotency-Key: 2c8b1d0e-7a3f-4c91-b5d2-6e7f8a9b0c1d
```

```json
{
  "area_id": "a1000000-0000-4000-8000-000000000003",
  "area_qr_code": "area:b1000000-0000-4000-8000-000000000003",
  "start_photo_key": "proofs/2026-12/arrival-02.jpg"
}
```

### Response body — `201 Created`

```json
{
  "data": {
    "id": "60000000-0000-4000-8000-000000000002",
    "area_id": "a1000000-0000-4000-8000-000000000003",
    "user_id": "20000000-0000-4000-8000-000000000002",
    "started_at": "2026-12-10T09:00:00+07:00",
    "start_photo_key": "proofs/2026-12/arrival-02.jpg",
    "completed_at": null,
    "completion_photo_key": null,
    "estimated_volume": null,
    "volume_liters": null,
    "dominant_category": null,
    "status": "in_progress"
  }
}
```

`start_photo_key` must be a live-camera photo (gallery disabled); one in-progress scan per Collector/Area (`409 conflict`).

---

## 5. `02 Selesai` — routine scan

### Request body

```http
POST /v1/collection-scans/60000000-0000-4000-8000-000000000002/complete
Authorization: Bearer <access_token>
Content-Type: application/json
```

```json
{
  "completion_photo_key": "proofs/2026-12/completion-02.jpg",
  "estimated_volume": "extra_large",
  "volume_liters": 780,
  "dominant_category": "mixed"
}
```

### Response body — `200 OK`

```json
{
  "data": {
    "id": "60000000-0000-4000-8000-000000000002",
    "area_id": "a1000000-0000-4000-8000-000000000003",
    "user_id": "20000000-0000-4000-8000-000000000002",
    "started_at": "2026-12-10T09:00:00+07:00",
    "start_photo_key": "proofs/2026-12/arrival-02.jpg",
    "completed_at": "2026-12-10T10:12:00+07:00",
    "completion_photo_key": "proofs/2026-12/completion-02.jpg",
    "estimated_volume": "extra_large",
    "volume_liters": 780,
    "dominant_category": "mixed",
    "status": "completed"
  }
}
```

`estimated_volume` is snake_case (`small` / `medium` / `large` / `extra_large`), `volume_liters` defaults to 120/320/450/800, `dominant_category` is `organic` / `inorganic` / `mixed`. Only `in_progress` → `completed` (`409` otherwise).

---

## 6. Confirm a cash deposit

### Request

```http
GET /v1/cash-handovers/pending?area_id=a1000000-0000-4000-8000-000000000003
Authorization: Bearer <access_token>
```

```http
POST /v1/cash-handovers/70000000-0000-4000-8000-000000000001/confirm
Authorization: Bearer <access_token>
```

### Response body — `200 OK`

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

No pending handover → `200 { "data": null }`. One-tap confirm with no body; only `waiting_confirmation` → `confirmed` (`409` otherwise); no undo.

---

## 7. Collector analytics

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
    "organic_volume": 1.92,
    "inorganic_volume": 0.45,
    "mixed_volume": 1.91,
    "deposit_total": 1150000,
    "predicted_volume": null,
    "trend": [],
    "area_breakdown": []
  }
}
```

---

## 8. Two task types + flow

```mermaid
flowchart TD
    A["Scan collector: QR"] --> B["GET /pickup-requests/today"]
    B --> C["POST /{id}/complete<br/>resident pickup no QR"]
    A --> D["POST /collection-scans/start<br/>01 Mulai + arrival photo"]
    D --> E["POST /collection-scans/{id}/complete<br/>02 Selesai + clean photo + volume"]
    C --> F["GET /cash-handovers/pending"]
    E --> F
    F -->|pending| G["POST /{id}/confirm"]
    F -->|null| H["No deposit yet"]
    G --> I["GET /analytics"]
    H --> I
```

## 9. Collector-specific rules

| Rule | Detail |
| :--- | :--- |
| Today only | No past/future pickup requests in Collector views (`OQ-004`). |
| Two separate tasks | Resident pickups: complete directly. Routine collection: `01 Mulai` / `02 Selesai` with QR + photos + volume. No FK between them. |
| Live camera only | `start_photo_key` / `completion_photo_key` must be camera filenames; gallery rejected (`400 validation_error`). |
| One active scan | Second `start` while `in_progress` exists → `409 conflict`. |
| No cancel/reject | Collector cannot reject or cancel requests; only Leader rejects. |
| Amount naming | Handover uses `amount`, giver/recipient use `giver_id` / `recipient_id`. |
| Area scope | Every `area_id` must match the token; mismatch → `403 permission_denied`. |
