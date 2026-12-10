# API Contract — Analytics (`/v1/analytics`)

> Shared conventions: [README.md](README.md). Operational & financial analytics (`FR-ADMIN-004`, `FR-LEADER-006`, `FR-COLLECTOR-005`, `OQ-013`).  
> **Revision**: volume fields named `*_volume` (unit documented as cubic meters), no `_m3` suffix; derived from `collection_scans.dominant_category` and `dues_payments.status = paid`.

## Endpoint

| Method | Path | Description | Roles |
| :--- | :--- | :--- | :--- |
| `GET` | `/v1/analytics` | Unified monthly snapshot, scoped by token | admin, leader, collector |

One endpoint serves all three analytic screens; authorization determines scope instead of separate role paths.

---

## `GET /v1/analytics`

### Request — Admin (cross-RT)

```http
GET /v1/analytics?period=2026-12
Authorization: Bearer <access_token>
```

### Request — Leader / Collector (own Area)

```http
GET /v1/analytics?period=2026-12&area_id=a1000000-0000-4000-8000-000000000003
Authorization: Bearer <access_token>
```

| Query param | Type | Required | Rule |
| :--- | :--- | :---: | :--- |
| `period` | `YYYY-MM` | yes | Month `01..12`; invalid → `400 validation_error`. |
| `area_id` | UUID | for leader/collector | Must equal token profile `area_id`; else `403 permission_denied`. Admin may omit (all RTs) or pass one to drill down. |

### Response `200 OK`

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
    "predicted_volume": 4.6,
    "trend": [
      { "period": "2026-10", "pickup_count": 16, "volume": 3.8, "dues_collected": 110000 },
      { "period": "2026-11", "pickup_count": 20, "volume": 4.1, "dues_collected": 125000 }
    ],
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

All volume values are **cubic meters (m³)**, numbers with up to 3 decimals; the suffix `_m3` is intentionally omitted.

### Field meaning & derivation

| Field | Type | Derivation (MVP) |
| :--- | :--- | :--- |
| `period` | `YYYY-MM` | Mirrors the request. |
| `resident_count` | integer | Non-deleted `user_residents` in scope. |
| `paid_households` | integer | `dues_payments` with `status = paid` for the period. |
| `unpaid_households` | integer | Residents without a `paid` payment for the period. |
| `dues_collected` | integer | Sum of `amount` for `paid` payments. |
| `dues_target` | integer | `resident_count × 25000` (MVP monthly dues). |
| `routine_pickups` | integer | Completed `collection_scans` in the period. |
| `extra_pickups` | integer | `pickup_requests` with `status = completed` in the period. |
| `total_volume` | number | Sum of `volume_liters / 1000` over completed scans. |
| `organic_volume`, `inorganic_volume`, `mixed_volume` | number | `total_volume` grouped by `dominant_category`. |
| `deposit_total` | integer | Sum of `amount` for `confirmed` `cash_handovers`. |
| `predicted_volume` | number \| null | Optional next-month estimate; **mock in MVP** (`OQ-013`). |
| `trend[]` | array | Up to 12 monthly points: `period`, `pickup_count`, `volume`, `dues_collected`. |
| `area_breakdown[]` | array | Cross-RT rows; **empty for leader/collector**. |

### Rules & validation

- Read-only; no client-supplied aggregates accepted.
- `area_breakdown` is populated only for Admin. Leader/Collector always get `[]`.
- Empty period → all counters `0`, `trend` / `area_breakdown` `[]`, `predicted_volume: null`; **not** an error.
- Aggregates filter `deleted = false` everywhere.
- Month boundary uses `+07:00` (WIB).

### Errors

| HTTP | Code | Condition |
| :--- | :--- | :--- |
| `400` | `validation_error` | Missing/invalid `period`. |
| `401` | `unauthorized` | Missing/expired token. |
| `403` | `permission_denied` | Leader/collector requested another Area, or resident role used the endpoint. |
