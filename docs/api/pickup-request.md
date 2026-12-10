# API Contract — Pickup Requests (`/v1/pickup-requests`)

> Shared conventions: [README.md](README.md). Additional/event pickup workflow (`OQ-004`, `FR-LEADER-003`, `FR-RESIDENT-002`, `FR-COLLECTOR-001`).  
> **Revision**: statuses are only `submitted` / `scheduled` / `completed` / `rejected`. `pickup_time` is removed. Collector completes a task with `POST /{id}/complete` (no QR). Collector cancellation is removed.

## Endpoints

| Method | Path | Description | Roles |
| :--- | :--- | :--- | :--- |
| `GET` | `/v1/pickup-requests` | Filter Area requests by date/status | admin, leader |
| `GET` | `/v1/pickup-requests/mine` | Caller's own requests | resident |
| `GET` | `/v1/pickup-requests/today` | Today + `scheduled` tasks for Collector | collector |
| `GET` | `/v1/pickup-requests/count` | Request count for a date (quota feedback) | resident, leader |
| `POST` | `/v1/pickup-requests` | Submit new request (H-1 + quota) | resident |
| `POST` | `/v1/pickup-requests/{id}/approve` | `submitted` → `scheduled` | leader |
| `POST` | `/v1/pickup-requests/{id}/reject` | `submitted` → `rejected` | leader |
| `POST` | `/v1/pickup-requests/{id}/complete` | `scheduled` → `completed` | collector |

---

## Pickup request object

```json
{
  "id": "50000000-0000-4000-8000-000000000001",
  "area_id": "a1000000-0000-4000-8000-000000000003",
  "user_id": "30000000-0000-4000-8000-000000000001",
  "user_name": "Budi Santoso",
  "user_address": "Blok A2 No. 05",
  "event_type": "Pernikahan",
  "pickup_date": "2026-12-11",
  "status": "scheduled",
  "reviewed_by": "20000000-0000-4000-8000-000000000001",
  "reviewed_at": "2026-12-09T15:30:00+07:00",
  "rejection_reason": null,
  "completed_by": null,
  "completed_at": null,
  "notes": "Sampah sisa acara sekitar 5 kantong.",
  "created_at": "2026-12-09T10:12:00+07:00"
}
```

`status`: `submitted` | `scheduled` | `completed` | `rejected`. There is no `reviewed` status and no `pickup_time`.

---

## 1. `GET /v1/pickup-requests`

Leader's `Task` screen shows Today & Future by default; past requests are hidden unless `from` is explicitly set earlier.

```http
GET /v1/pickup-requests?area_id=a1000000-0000-4000-8000-000000000003&from=2026-12-10&status=submitted&page=1&per_page=20
Authorization: Bearer <access_token>
```

| Query param | Type | Rule |
| :--- | :--- | :--- |
| `area_id` | UUID | Required for leader; must match token Area. |
| `status` | enum | Optional: one of the four statuses. |
| `from`, `to` | `YYYY-MM-DD` | Inclusive range on `pickup_date`. Leader default `from = today`. |
| `page`, `per_page` | integer | Pagination, defaults `1` / `20`. |

### Response `200 OK`

```json
{
  "data": [
    {
      "id": "50000000-0000-4000-8000-000000000001",
      "area_id": "a1000000-0000-4000-8000-000000000003",
      "user_id": "30000000-0000-4000-8000-000000000001",
      "user_name": "Budi Santoso",
      "user_address": "Blok A2 No. 05",
      "event_type": "Pernikahan",
      "pickup_date": "2026-12-10",
      "status": "scheduled",
      "reviewed_by": "20000000-0000-4000-8000-000000000001",
      "reviewed_at": "2026-12-08T15:30:00+07:00",
      "rejection_reason": null,
      "completed_by": null,
      "completed_at": null,
      "notes": null,
      "created_at": "2026-12-08T10:12:00+07:00"
    }
  ],
  "meta": { "page": 1, "per_page": 20, "total": 4, "total_pages": 1 }
}
```

Sorted by `pickup_date` ascending (day-grouped UI).

---

## 2. `GET /v1/pickup-requests/mine`

Resident's `Pengajuan` / `Dashboard` history. Caller comes from the token.

```http
GET /v1/pickup-requests/mine?page=1&per_page=20
Authorization: Bearer <access_token>
```

### Response `200 OK`

```json
{
  "data": [
    {
      "id": "50000000-0000-4000-8000-000000000003",
      "area_id": "a1000000-0000-4000-8000-000000000003",
      "user_id": "30000000-0000-4000-8000-000000000001",
      "user_name": "Budi Santoso",
      "user_address": "Blok A2 No. 05",
      "event_type": "Pengajian",
      "pickup_date": "2026-12-12",
      "status": "submitted",
      "reviewed_by": null,
      "reviewed_at": null,
      "rejection_reason": null,
      "completed_by": null,
      "completed_at": null,
      "notes": "Mohon diambil pagi.",
      "created_at": "2026-12-09T11:00:00+07:00"
    }
  ],
  "meta": { "page": 1, "per_page": 20, "total": 1, "total_pages": 1 }
}
```

Dashboard progress stepper is derived from status: `submitted → scheduled → completed`; `rejected` shows the rejection banner. Sorted by `pickup_date` descending.

---

## 3. `GET /v1/pickup-requests/today`

Collector `Task` / `Dashboard`: `pickup_date == today` **and** `status == scheduled` only.

```http
GET /v1/pickup-requests/today?area_id=a1000000-0000-4000-8000-000000000003
Authorization: Bearer <access_token>
```

### Response `200 OK`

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

Sorted by `created_at` ascending (no `pickup_time` exists). Wrong Area → `403 permission_denied`.

---

## 4. `GET /v1/pickup-requests/count`

Quota feedback. Counts **all statuses, including rejected**.

```http
GET /v1/pickup-requests/count?area_id=a1000000-0000-4000-8000-000000000003&date=2026-12-11
Authorization: Bearer <access_token>
```

### Response `200 OK`

```json
{ "data": { "date": "2026-12-11", "count": 3, "limit": 5, "remaining": 2 } }
```

---

## 5. `POST /v1/pickup-requests`

Resident submits a request. `area_id`, `user_id`, `user_name`, `user_address` are derived from the token's profile; do not send them.

```http
POST /v1/pickup-requests
Authorization: Bearer <access_token>
Content-Type: application/json
Idempotency-Key: 9f1c7e2a-4b6d-4a09-8e11-2c3d4e5f6a7b
```

```json
{
  "event_type": "Pernikahan",
  "pickup_date": "2026-12-11",
  "notes": "Sampah sisa acara sekitar 5 kantong."
}
```

### Response `201 Created`

```json
{
  "data": {
    "id": "50000000-0000-4000-8000-000000000005",
    "area_id": "a1000000-0000-4000-8000-000000000003",
    "user_id": "30000000-0000-4000-8000-000000000001",
    "user_name": "Budi Santoso",
    "user_address": "Blok A2 No. 05",
    "event_type": "Pernikahan",
    "pickup_date": "2026-12-11",
    "status": "submitted",
    "reviewed_by": null,
    "reviewed_at": null,
    "rejection_reason": null,
    "completed_by": null,
    "completed_at": null,
    "notes": "Sampah sisa acara sekitar 5 kantong.",
    "created_at": "2026-12-10T09:41:00+07:00"
  }
}
```

### Rules & validation

| Field | Type | Required | Rule |
| :--- | :--- | :---: | :--- |
| `event_type` | string | yes | Trimmed, non-empty (`Jenis acara wajib diisi.`). |
| `pickup_date` | `YYYY-MM-DD` | yes | **Must be >= today + 1 day** (H-1). Today/past → `400 validation_error`. |
| `notes` | string \| null | no | Trimmed; empty becomes `null`. |

- Quota: `count(area_id, pickup_date) >= 5` → `422 quota_exceeded`.
- `status` is always `submitted`; clients cannot set it. `pickup_time` is not accepted — unknown fields are ignored, but apps must not send it.
- Resident profile must be complete, else `403 permission_denied`.

### Errors

| HTTP | Code | Condition |
| :--- | :--- | :--- |
| `400` | `validation_error` | Empty fields, bad date, H-1 violation (`details.pickup_date`). |
| `403` | `permission_denied` | Resident not bound to an Area / incomplete profile. |
| `404` | `not_found` | Resident account missing. |
| `422` | `quota_exceeded` | 5 requests already exist for that Area and date. |

---

## 6. `POST /v1/pickup-requests/{id}/approve`

Leader `Terima`. No body.

```http
POST /v1/pickup-requests/50000000-0000-4000-8000-000000000003/approve
Authorization: Bearer <access_token>
```

### Response `200 OK`

Object with `status: "scheduled"`, `reviewed_by =` Leader's `users.id`, `reviewed_at = now`.

**Rules**: only `submitted` can be approved; other statuses → `409 conflict`. Must belong to the Leader's Area, else `403`.

---

## 7. `POST /v1/pickup-requests/{id}/reject`

Leader `Tolak`.

```json
{ "reason": "Jadwal bentrok dengan pengangkutan rutin." }
```

`reason` optional; empty becomes `null`.

### Response `200 OK`

Object with `status: "rejected"`, `reviewed_by`, `reviewed_at`, `rejection_reason` set.

**Rules**: only `submitted` can be rejected; `completed` → `409 conflict`. Rejected requests still count toward the 5/day quota.

---

## 8. `POST /v1/pickup-requests/{id}/complete`

Collector finishes a scheduled task. No body, **no QR scan** — this is separate from routine collection scans.

```http
POST /v1/pickup-requests/50000000-0000-4000-8000-000000000001/complete
Authorization: Bearer <access_token>
```

### Response `200 OK`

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

**Rules**: only `scheduled` can be completed → `409 conflict` otherwise. `completed_by =` the Collector's `users.id`; `completed_at = now`. Must be a task in the Collector's Area, else `403`. **No collector cancel/reject action exists** in MVP.

---

## 9. Status transition map

| From | Action | To | Actor |
| :--- | :--- | :--- | :--- |
| `submitted` | `approve` | `scheduled` | leader |
| `submitted` | `reject` | `rejected` | leader |
| `scheduled` | `complete` | `completed` | collector |
