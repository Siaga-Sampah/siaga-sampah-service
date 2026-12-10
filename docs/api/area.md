# API Contract — Area / RT (`/v1/areas`)

> Shared conventions: [README.md](README.md). Admin-only (`FR-ADMIN-002`, `FR-ADMIN-003`).  
> ERD fields: `area_qr_id`, `sub_district`, `district`, `active`.

## Endpoints

| Method | Path | Description | Roles |
| :--- | :--- | :--- | :--- |
| `GET` | `/v1/areas` | Searchable, paginated Area list | admin |
| `GET` | `/v1/areas/{id}` | Area detail | admin |
| `GET` | `/v1/areas/validate` | Validate an `AreaID` QR and resolve its Area | admin |
| `POST` | `/v1/areas` | Create Area + generate QRs | admin |
| `PATCH` | `/v1/areas/{id}` | Edit Area fields / `active` | admin |
| `DELETE` | `/v1/areas/{id}` | Soft-delete Area | admin |
| `POST` | `/v1/areas/{id}/qr/regenerate` | Regenerate Area QR | admin |

---

## Area object

```json
{
  "id": "a1000000-0000-4000-8000-000000000003",
  "area_qr_id": "b1000000-0000-4000-8000-000000000003",
  "rt_no": "03",
  "rw_no": "02",
  "sub_district": "Melati",
  "district": "Sukamaju",
  "city": "Kota Bekasi",
  "active": true,
  "created_at": "2026-12-01T07:00:00+07:00"
}
```

QR payloads are composed by the API: `area:<area_qr_id>`, `leader:<login_qr_id>`, `collector:<login_qr_id>`. The DB stores only the UUID part.

---

## 1. `GET /v1/areas`

```http
GET /v1/areas?page=1&per_page=20&search=Melati&active=true
Authorization: Bearer <access_token>
```

| Query param | Type | Default | Rule |
| :--- | :--- | :--- | :--- |
| `page` | integer | `1` | `>= 1`. |
| `per_page` | integer | `20` | `1..100`. |
| `search` | string | — | Case-insensitive on `rt_no`, `rw_no`, `sub_district`, `district`, `city`. |
| `active` | boolean | — | `true` / `false`. |

### Response `200 OK`

```json
{
  "data": [ { "id": "a1000000-0000-4000-8000-000000000003", "area_qr_id": "b1000000-0000-4000-8000-000000000003", "rt_no": "03", "rw_no": "02", "sub_district": "Melati", "district": "Sukamaju", "city": "Kota Bekasi", "active": true, "created_at": "2026-12-01T07:00:00+07:00" } ],
  "meta": { "page": 1, "per_page": 20, "total": 3, "total_pages": 1 }
}
```

---

## 2. `GET /v1/areas/{id}`

```http
GET /v1/areas/a1000000-0000-4000-8000-000000000003
Authorization: Bearer <access_token>
```

### Response `200 OK`

Area object as above.

| HTTP | Code | Condition |
| :--- | :--- | :--- |
| `404` | `not_found` | Area unknown or deleted. |

---

## 3. `GET /v1/areas/validate`

Validates a scanned QR string. A well-formed but unrecognized QR returns `200` with `valid: false`; only malformed input is an HTTP error.

```http
GET /v1/areas/validate?qr_code=area%3Ab1000000-0000-4000-8000-000000000003
Authorization: Bearer <access_token>
```

### Success — `200 OK`

```json
{
  "data": {
    "valid": true,
    "qr_type": "area",
    "area": {
      "id": "a1000000-0000-4000-8000-000000000003",
      "area_qr_id": "b1000000-0000-4000-8000-000000000003",
      "rt_no": "03",
      "rw_no": "02",
      "sub_district": "Melati",
      "district": "Sukamaju",
      "city": "Kota Bekasi",
      "active": true,
      "created_at": "2026-12-01T07:00:00+07:00"
    }
  }
}
```

### Failure — `200 OK`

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

`reason`: `unsupported_qr_type`, `qr_not_found`, `area_inactive`.

### Malformed — `400 Bad Request`

```json
{
  "error": {
    "code": "validation_error",
    "message": "Kode QR tidak valid.",
    "details": { "qr_code": ["Format QR harus <type>:<uuid>."] },
    "trace_id": "01JFH8Z3K9M2P4R7T5V6W8Y0AB"
  }
}
```

---

## 4. `POST /v1/areas`

Creates the Area, its `area_qr_id`, and the Leader/Collector profiles with their login QRs. Admin enters no names (`OQ-002`).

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

### Response `201 Created`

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

### Rules & validation

- All five address fields are required, trimmed, non-empty.
- `(rt_no, rw_no, sub_district, district, city)` must be unique among non-deleted Areas → `409 conflict`.
- `area_qr_id` and the two login QRs are server-generated; client values are ignored.
- Returns the generated login QRs here so Admin can share them with Leader and Collector.
- Admin does **not** enter Leader/Collector names; those are filled by the users via `PATCH /v1/auth/me`.

### Errors

| HTTP | Code | Condition |
| :--- | :--- | :--- |
| `400` | `validation_error` | Any required field empty, with `details` per field. |
| `409` | `conflict` | Duplicate RT address. |

---

## 5. `PATCH /v1/areas/{id}`

```json
{ "sub_district": "Melati Barat", "active": false }
```

### Response `200 OK`

Area object. `area_qr_id` is not editable here — use §7.

| HTTP | Code | Condition |
| :--- | :--- | :--- |
| `400` | `validation_error` | Empty string for a required field. |
| `404` | `not_found` | Area unknown. |
| `409` | `conflict` | Result duplicates another Area. |

---

## 6. `DELETE /v1/areas/{id}`

Soft-delete.

```http
DELETE /v1/areas/a1000000-0000-4000-8000-000000000004
Authorization: Bearer <access_token>
```

### Response `204 No Content`

| HTTP | Code | Condition |
| :--- | :--- | :--- |
| `404` | `not_found` | Area unknown/already deleted. |
| `409` | `conflict` | Area still has leaders, collectors, residents, or other referenced data. Deactivate via `PATCH` instead. |

---

## 7. `POST /v1/areas/{id}/qr/regenerate`

Regenerates `area_qr_id` only. Leader/Collector login QRs live on their profile rows and are not changed here.

```http
POST /v1/areas/a1000000-0000-4000-8000-000000000003/qr/regenerate
Authorization: Bearer <access_token>
```

### Response `200 OK`

```json
{
  "data": {
    "id": "a1000000-0000-4000-8000-000000000003",
    "area_qr_id": "b1000000-0000-4000-8000-000000000099",
    "rt_no": "03",
    "rw_no": "02",
    "sub_district": "Melati",
    "district": "Sukamaju",
    "city": "Kota Bekasi",
    "active": true,
    "created_at": "2026-12-01T07:00:00+07:00"
  }
}
```

Old `area:` QR stops resolving immediately; clients must rescan.
