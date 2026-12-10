# API Contract — Role: Admin (`apps/admin`)

> Shared conventions: [README.md](README.md). Feature details: [auth.md](auth.md), [area.md](area.md), [analytics.md](analytics.md).  
> Admin is **not bound to an Area** and has cross-RT scope. Login is email+password or phone+password (no username).

## 1. Endpoint index

| Step | Method | Path | Purpose | Feature doc |
| :--- | :--- | :--- | :--- | :--- |
| 1 | `POST` | `/v1/auth/admin/login` | Email/phone + password sign-in | [auth.md](auth.md) |
| 2 | `GET` / `PATCH` | `/v1/auth/me` | Read / edit own profile | [auth.md](auth.md) |
| 3 | `GET` | `/v1/areas` | Searchable RT list | [area.md](area.md) |
| 4 | `POST` | `/v1/areas` | Create RT + issue Area/Leader/Collector QRs | [area.md](area.md) |
| 5 | `PATCH` / `DELETE` | `/v1/areas/{id}` | Edit / deactivate / soft-delete RT | [area.md](area.md) |
| 6 | `GET` | `/v1/areas/validate` | Validate a scanned QR | [area.md](area.md) |
| 7 | `POST` | `/v1/areas/{id}/qr/regenerate` | Regenerate Area QR | [area.md](area.md) |
| 8 | `GET` | `/v1/analytics?period=YYYY-MM` | Cross-RT snapshot | [analytics.md](analytics.md) |
| 9 | `GET` | `/v1/pickup-requests`, `/v1/dues-payments`, `/v1/cash-handovers`, `/v1/collection-scans` | Read-only monitoring | feature docs |

All requests require `Authorization: Bearer <access_token>` except step 1.

---

## 2. Sign in

### Request body — email

```http
POST /v1/auth/admin/login
Content-Type: application/json
```

```json
{
  "email": "admin@siaga-sampah.id",
  "password": "admin"
}
```

### Request body — phone

```json
{ "phone": "081234567890", "password": "admin" }
```

### Response body — `200 OK`

```json
{
  "data": {
    "user": {
      "id": "20000000-0000-4000-8000-000000000000",
      "role": "admin",
      "email": "admin@siaga-sampah.id",
      "phone": null,
      "active": true,
      "profile": {
        "id": "a2000000-0000-4000-8000-000000000000",
        "user_id": "20000000-0000-4000-8000-000000000000",
        "name": "Super Admin",
        "photo_key": null
      },
      "profile_complete": true
    },
    "access_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
    "token_type": "Bearer",
    "expires_in": 86400
  }
}
```

**Rules**: exactly one of `email` / `phone` plus `password`. Wrong credentials → `401 auth_error`; `active = false` → `403 permission_denied`.

---

## 3. Create an Area and issue QRs

### Request body

```http
POST /v1/areas
Authorization: Bearer <access_token>
Content-Type: application/json
```

```json
{
  "rt_no": "04",
  "rw_no": "02",
  "sub_district": "Melati",
  "district": "Sukamaju",
  "city": "Kota Bekasi"
}
```

### Response body — `201 Created`

```json
{
  "data": {
    "id": "a1000000-0000-4000-8000-000000000004",
    "area_qr_id": "b1000000-0000-4000-8000-000000000004",
    "rt_no": "04",
    "rw_no": "02",
    "sub_district": "Melati",
    "district": "Sukamaju",
    "city": "Kota Bekasi",
    "active": true,
    "leader_login_qr": "leader:b2000000-0000-4000-8000-000000000004",
    "collector_login_qr": "collector:c2000000-0000-4000-8000-000000000004",
    "created_at": "2026-12-10T08:15:00+07:00"
  }
}
```

**Rules**: all five address fields required; unique among non-deleted Areas → `409 conflict`. QRs are server-generated. Admin does not enter Leader/Collector names (`OQ-002`).

---

## 4. Validate QR

### Request

```http
GET /v1/areas/validate?qr_code=leader%3Ab2000000-0000-4000-8000-000000000004
Authorization: Bearer <access_token>
```

### Response body — valid

```json
{
  "data": {
    "valid": true,
    "qr_type": "leader",
    "area": {
      "id": "a1000000-0000-4000-8000-000000000004",
      "area_qr_id": "b1000000-0000-4000-8000-000000000004",
      "rt_no": "04",
      "rw_no": "02",
      "sub_district": "Melati",
      "district": "Sukamaju",
      "city": "Kota Bekasi",
      "active": true,
      "created_at": "2026-12-10T08:15:00+07:00"
    }
  }
}
```

### Response body — invalid (not an HTTP error)

```json
{
  "data": {
    "valid": false,
    "qr_type": "resident",
    "area": null,
    "reason": "unsupported_qr_type",
    "message": "QR bukan AreaID yang dikenali."
  }
}
```

---

## 5. Cross-RT analytics

### Request

```http
GET /v1/analytics?period=2026-12
Authorization: Bearer <access_token>
```

### Response body — `200 OK` (abbreviated)

```json
{
  "data": {
    "period": "2026-12",
    "resident_count": 15,
    "paid_households": 9,
    "unpaid_households": 6,
    "dues_collected": 225000,
    "dues_target": 375000,
    "routine_pickups": 54,
    "extra_pickups": 12,
    "total_volume": 12.84,
    "deposit_total": 3450000,
    "predicted_volume": 13.2,
    "trend": [],
    "area_breakdown": [
      {
        "area_id": "a1000000-0000-4000-8000-000000000003",
        "rt_label": "RT 03",
        "resident_count": 5,
        "paid_households": 3,
        "dues_collected": 75000,
        "dues_target": 125000,
        "pickup_count": 22,
        "volume": 4.28
      }
    ]
  }
}
```

---

## 6. Read-only monitoring

```http
GET /v1/pickup-requests?page=1&per_page=20
GET /v1/dues-payments?period=2026-12&status=pending
GET /v1/cash-handovers?page=1&per_page=20
GET /v1/collection-scans?page=1&per_page=20
Authorization: Bearer <access_token>
```

Admin has no write access to pickup requests, dues confirmations, handovers, or residents → `403 permission_denied`.

---

## 7. Flow

```mermaid
sequenceDiagram
    participant A as Admin app
    participant API as API
    participant L as Leader
    participant C as Collector
    A->>API: POST /auth/admin/login {email, password}
    API-->>A: 200 {access_token}
    A->>API: POST /areas {rt_no, rw_no, sub_district, district, city}
    API-->>A: 201 {area_qr_id, leader_login_qr, collector_login_qr}
    A->>API: GET /areas/validate?qr_code=...
    API-->>A: 200 {valid: true}
    A-->>L: share AreaID + leader: QR
    A-->>C: share collector: QR
    A->>API: GET /analytics?period=2026-12
    API-->>A: 200 {area_breakdown: [...]}
```

---

## 8. Admin-specific rules

| Rule | Detail |
| :--- | :--- |
| No Area binding | Admin profile has no `area_id`; never send one. |
| QR issuance | Area QR + Leader QR + Collector QR generated on create (`OQ-002`). |
| No resident management | Residents are generated by the Leader (`OQ-006`). |
| Soft delete | Deleting an Area with referenced data → `409`; deactivate via `PATCH` instead. |
| Login identifier | `email` or `phone` + `password`; `username` no longer exists. |
