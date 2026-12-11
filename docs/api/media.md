# API Contract — Media (`/v1/medias`)

> Shared conventions: [README.md](README.md).
> Shared image upload/download API backed by object storage (Neon Object Storage or MinIO). Public endpoints.

## Endpoints

| Method | Path | Description | Auth |
| :--- | :--- | :--- | :--- |
| `POST` | `/v1/medias` | Upload an image (`multipart/form-data`) | Public |
| `GET` | `/v1/medias/{key}` | Download an uploaded object | Public |

---

## Media object

```json
{
  "id": "90000000-0000-4000-8000-000000000001",
  "key": "media/0e489b07-b747-4030-bdec-22749e8ed785.png",
  "url": "http://127.0.0.1:8080/v1/medias/media/0e489b07-b747-4030-bdec-22749e8ed785.png",
  "content_type": "image/png",
  "size_bytes": 68,
  "original_name": "photo.png"
}
```

The database stores only `key` (the object-storage key/filename with extension). `url` is composed from `PUBLIC_BASE_URL`.

---

## 1. `POST /v1/medias`

```http
POST /v1/medias
Content-Type: multipart/form-data; boundary=...
```

| Form field | Type | Required | Rule |
| :--- | :--- | :---: | :--- |
| `file` | file | yes | JPG, JPEG, or PNG only; maximum **2 MB**. |

### Response `201 Created`

```json
{
  "data": {
    "id": "90000000-0000-4000-8000-000000000001",
    "key": "media/0e489b07-b747-4030-bdec-22749e8ed785.png",
    "url": "http://127.0.0.1:8080/v1/medias/media/0e489b07-b747-4030-bdec-22749e8ed785.png",
    "content_type": "image/png",
    "size_bytes": 68,
    "original_name": "photo.png"
  }
}
```

### Errors

| HTTP | Code | Condition |
| :--- | :--- | :--- |
| `400` | `validation_error` | Missing `file`, unsupported type/extension, empty file, or larger than 2 MB. |
| `500` | `unexpected_error` | Object storage is not configured or unavailable. |

---

## 2. `GET /v1/medias/{key}`

Returns the object bytes with the stored `Content-Type`. `key` may contain slashes (`media/<uuid>.png`).

| HTTP | Code | Condition |
| :--- | :--- | :--- |
| `400` | `validation_error` | Invalid storage key. |
| `404` | `not_found` | Key is not registered in `medias`. |
| `500` | `unexpected_error` | Object storage unavailable. |

---

## URL ↔ key convention

- Wire format: **full URL** `PUBLIC_BASE_URL/v1/medias/<key>`.
- Database format: **key only** (for example `media/0e489b07-....png`).
- Request bodies carrying photo fields accept the full URL (legacy bare keys are still accepted); the service stores the extracted key.
- Response bodies always return the full URL.
- Utility: `shared::media::MediaUrl` (`public_url`, `storage_key`).
