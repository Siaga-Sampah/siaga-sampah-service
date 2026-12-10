# API Contract — Collection Scans (`/v1/collection-scans`)

> Shared conventions: [README.md](README.md). Routine collection (`OQ-003`, `FR-COLLECTOR-002`, `FR-COLLECTOR-003`).  
> **Revision**: `started_at` / `completed_at`, `*_photo_key` storage, nullable completion fields, `dominant_category` retained. Routine scans are **independent** of pickup requests.

## Endpoints

| Method | Path | Description | Roles |
| :--- | :--- | :--- | :--- |
| `GET` | `/v1/collection-scans` | Scan proof list with date filter | admin, leader, collector |
| `GET` | `/v1/collection-scans/active` | In-progress scan (if any) | collector |
| `POST` | `/v1/collection-scans/start` | `01 Mulai` + arrival photo | collector |
| `POST` | `/v1/collection-scans/{id}/complete` | `02 Selesai` + photo + volume | collector |

---

## Collection scan object

```json
{
  "id": "60000000-0000-4000-8000-000000000001",
  "area_id": "a1000000-0000-4000-8000-000000000003",
  "user_id": "20000000-0000-4000-8000-000000000002",
  "started_at": "2026-12-10T07:00:00+07:00",
  "start_photo_key": "proofs/2026-12/arrival-01.jpg",
  "completed_at": "2026-12-10T08:05:00+07:00",
  "completion_photo_key": "proofs/2026-12/completion-01.jpg",
  "estimated_volume": "large",
  "volume_liters": 450,
  "dominant_category": "organic",
  "status": "completed"
}
```

- `status`: `in_progress` | `completed`.
- `estimated_volume`: `small` (120 L) | `medium` (320 L) | `large` (450 L) | `extra_large` (800 L); `null` until `02 Selesai`.
- `dominant_category`: `organic` | `inorganic` | `mixed` | `null`.
- `*_photo_key` values are object-storage filenames with extension; bucket/prefix are app config.

---

## 1. `GET /v1/collection-scans`

```http
GET /v1/collection-scans?area_id=a1000000-0000-4000-8000-000000000003&date=2026-12-10&status=completed&page=1&per_page=20
Authorization: Bearer <access_token>
```

| Query param | Type | Rule |
| :--- | :--- | :--- |
| `area_id` | UUID | Required; non-admin callers restricted to own Area. |
| `date` | `YYYY-MM-DD` | Optional; filters on `completed_at` when present, else `started_at`. |
| `status` | enum | Optional: `in_progress` / `completed`. |
| `page`, `per_page` | integer | Defaults `1` / `20`. |

### Response `200 OK`

```json
{
  "data": [ { "id": "60000000-0000-4000-8000-000000000001", "area_id": "a1000000-0000-4000-8000-000000000003", "user_id": "20000000-0000-4000-8000-000000000002", "started_at": "2026-12-10T07:00:00+07:00", "start_photo_key": "proofs/2026-12/arrival-01.jpg", "completed_at": "2026-12-10T08:05:00+07:00", "completion_photo_key": "proofs/2026-12/completion-01.jpg", "estimated_volume": "large", "volume_liters": 450, "dominant_category": "organic", "status": "completed" } ],
  "meta": { "page": 1, "per_page": 20, "total": 2, "total_pages": 1 }
}
```

Sorted by `started_at` descending.

---

## 2. `GET /v1/collection-scans/active`

No active scan is a normal state, not an error.

```http
GET /v1/collection-scans/active?area_id=a1000000-0000-4000-8000-000000000003
Authorization: Bearer <access_token>
```

### Response `200 OK` — none

```json
{ "data": null }
```

### Response `200 OK` — active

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

`user_id` comes from the token; wrong `area_id` → `403 permission_denied`.

---

## 3. `POST /v1/collection-scans/start`

`01 Mulai`: scan `AreaID` + arrive with `Foto Gerobak Awal`. `user_id` is derived from the Bearer token.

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

### Response `201 Created`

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

### Rules & validation

| Field | Type | Required | Rule |
| :--- | :--- | :---: | :--- |
| `area_id` | UUID | yes | Area where collection starts. |
| `area_qr_code` | string | no | Raw `area:<uuid>`; when present must resolve to `area_id` → `400 validation_error` on mismatch. |
| `start_photo_key` | string | yes | Non-empty live-camera photo filename (gallery disabled, `NFR-SEC-001`). |

- Only one in-progress scan per `(user_id, area_id)` → `409 conflict`.
- Unknown Area → `404`; wrong Area → `403`.
- `status` always starts `in_progress`; clients cannot set it.

### Errors

| HTTP | Code | Condition |
| :--- | :--- | :--- |
| `400` | `validation_error` | Missing `start_photo_key`, malformed QR, QR/Area mismatch. |
| `403` | `permission_denied` | Area outside Collector scope. |
| `404` | `not_found` | Area unknown. |
| `409` | `conflict` | An in-progress scan already exists. |

---

## 4. `POST /v1/collection-scans/{id}/complete`

`02 Selesai`: clean-site photo + volume category.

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

### Response `200 OK`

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

### Rules & validation

| Field | Type | Required | Rule |
| :--- | :--- | :---: | :--- |
| `completion_photo_key` | string | yes | Non-empty live-camera photo filename. |
| `estimated_volume` | enum | yes | `small` / `medium` / `large` / `extra_large`. |
| `volume_liters` | integer | no | Defaults to 120 / 320 / 450 / 800 by category. |
| `dominant_category` | enum | no | `organic` / `inorganic` / `mixed`. |

- Only `in_progress` → `completed`; else `409 conflict`. Unknown ID → `404`; outside scope → `403`.
- `completed_at` is server-set; clients cannot send timestamps or `status`.
- `area_qr_code` may also be sent here (stage `02 Selesai` also scans `AreaID`) and is validated as above.

### Errors

| HTTP | Code | Condition |
| :--- | :--- | :--- |
| `400` | `validation_error` | Missing photo, unknown enum, `volume_liters <= 0`. |
| `403` | `permission_denied` | Scan belongs to another Area/Collector. |
| `404` | `not_found` | Scan unknown. |
| `409` | `conflict` | Scan already completed. |

---

## 5. Two-stage sequence

```mermaid
sequenceDiagram
    participant C as Collector app
    participant API as API
    C->>API: POST /collection-scans/start {area_id, area_qr_code, start_photo_key}
    API-->>C: 201 {id, status:"in_progress"}
    Note over C: 01 Mulai — live camera only
    C->>API: POST /collection-scans/{id}/complete {completion_photo_key, estimated_volume, volume_liters?, dominant_category?}
    API-->>C: 200 {status:"completed"}
    Note over C: 02 Selesai — live camera photo + volume
```
