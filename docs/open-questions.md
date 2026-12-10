# Open Questions, Conflicts & Approved Decisions

> This document tracks all conflicts identified between `Laporan_Konsep.pdf` and the Figma exports in `docs/reference/`, along with their **stakeholder-approved resolutions** for MVP.

---

## 0. Data & API Contract Revision (2026-12-11) — **APPROVED**

Stakeholder-approved revisions to the data model and HTTP contract, now captured in [docs/database/erd.md](database/erd.md) and [docs/api/README.md](api/README.md):

- **`OQ-015` — Admin login**: `username` removed; Admin logs in with **email + password or phone + password**. This supersedes the `admin`/`admin` username wording in `FR-AUTH-001`.
- **`OQ-016` — Role login QRs**: the Leader logs in with a `leader:` QR issued by Admin (`user_leaders.login_qr_id`), not the `area:` QR. Collector uses `collector:`, Resident uses `resident:`. Requires a `leader` value in Dart `QrPayloadType`.
- **`OQ-017` — Single identity table**: all user references in business tables point to `users.id`; role profiles have their own `id` plus `UNIQUE user_id`. No FK points at `user_leaders` / `user_residents` / `user_collectors`.
- **`OQ-018` — Pickup simplification**: `pickup_time` removed; statuses limited to `submitted` / `scheduled` / `completed` / `rejected` (`reviewed` dropped). Collector marks a `scheduled` task `completed` with `POST /v1/pickup-requests/{id}/complete`, no QR. Collector cancellation/rejection removed — only Leader rejects.
- **`OQ-019` — Dues status & token**: status `pendingConfirmation` → `pending`. A `TUN-YYMM-NNN` token + `paid_at` are stored on submit; Resident shows the token as a QR, Leader scans → `GET /by-token` → `POST /{id}/confirm`.
- **`OQ-020` — Active leader**: ignored for MVP. Only `users.active` / `areas.active` exist; multiple Leader rows per Area are possible in the DB but operationally one. No `user_leaders.active` and no related partial unique index.
- **`OQ-021` — Storage naming**: `*_url` → `*_key`; columns store object-storage filenames with extension only (MinIO/S3 prefix is app config). Photo fields are nullable where completion is optional.
- **`OQ-022` — Endpoint naming**: `/v1/areas/lookup` → `/v1/areas/validate` with success/failure bodies; dues table `dues_payments`; handover fields `amount`, `giver_id`, `recipient_id`; area fields `area_qr_id`, `sub_district`, `district`.

---

## 1. Resolved Decisions (Approved for MVP)

### `OQ-001` — Single App vs Four Independent Applications — **RESOLVED**
- **Decision**: Build **4 independent Flutter applications** (`apps/collector`, `apps/leader`, `apps/resident`, `apps/admin`) sharing packages via Melos.

### `OQ-002` — Onboarding, Area Creation & QR Hierarchy — **RESOLVED**
- **Decision**:
  - **Admin** logs in with hardcoded `admin` / `admin` (MVP), creates **Area** (`RT No`, `RW No`, `Kelurahan`, `Kecamatan`, `City`) without entering Leader/Collector names, and generates **`AreaID`** (UUID QR) and **`CollectorID`** (UUID QR; 1 for MVP, schema ready for multiple).
  - **Leader** scans `AreaID` to sign in (auto-bound to Area), sets own Name in Profile, places `AreaID` physically in the RT, and generates unassigned **`ResidentID`** (UUID QR) for offline resident onboarding.
  - **Collector** scans `CollectorID` to sign in (auto-bound to Area) and sets own Name in Profile.
  - **Resident** scans `ResidentID` to sign in (auto-bound to Area), then inputs their own **Name & Block/Address**, which automatically adds them to Leader's Resident List.
  - **Figma deviation**: the `Role_Administrator` design shows Ketua RT fields (`Jenis Role`, `NIK KTP`, `Nama`) inside `Tambah Data RT`. This is intentionally **ignored**: `FR-ADMIN-002` remains the source of truth and Area creation only captures `RT No`, `RW No`, `Kelurahan`, `Kecamatan`, and `City`.

### `OQ-003` — Collector Photo Proof & Volume Categorization — **RESOLVED**
- **Decision**:
  - `01 Mulai`: Scan `AreaID` QR + **Live Camera Photo** (`Foto Gerobak Awal`, gallery disabled).
  - `02 Selesai`: Scan `AreaID` QR + **Live Camera Photo** (`Foto Hasil Angkut`, gallery disabled) + **Estimated Volume Enum** based on vehicle/load category, replacing raw `kg` weight input:
    - `small` = Tong 120 L (`0,12 m³`)
    - `medium` = Gerobak Sedang 320 L (`0,32 m³`)
    - `large` = Gerobak Besar 450 L (`0,45 m³`)
    - `extraLarge` = Mobil Bak 800 L (`0,80 m³`)

### `OQ-004` — Pickup Task & H-1 / 5-per-Day Quota — **RESOLVED**
- **Decision**:
  - **Resident**: Enforce **H-1 minimum date** and max **5 requests/day** per RT on `Pengajuan`.
  - **Leader**: Owns standalone **Pickup Task** menu (`Task`), displaying requests grouped by day (**Today & Future** only; past hidden), tap to view detail -> **Approve / Reject**.
  - **Collector**: Displays **Today's approved** pickup requests only (past & future hidden).

### `OQ-005` — Dues Payment & Cash Deposit Handover — **RESOLVED**
- **Decision**:
  - **Cash (`Tunai`) only** for MVP. `Transfer Bank` is **shown but disabled** on Resident `Pembayaran` with a “belum aktif pada prototipe” note (matching the Figma design); it becomes active in a later feature.
  - **Resident -> Leader**: Leader confirms resident cash payments (`Konfirmasi Lunas` / `Tolak`).
  - **Leader -> Collector**: Include simple **Cash Deposit Handover** (`Serah Terima Kas`: Leader inputs nominal + photo proof -> `MENUNGGU_KONFIRMASI`; Collector taps 1-tap `Konfirmasi Setoran` -> `SELESAI_DISETOR`).

### `OQ-006` — Collector Account Management — **RESOLVED**
- **Decision**: Admin manages Areas & `CollectorID`/`AreaID` generation; Leader manages Residents via `ResidentID` QR generation.

### `OQ-007` — Missing `Profil` Screen Across Roles — **RESOLVED**
- **Decision**: Add a simple `Profil` screen to all 4 apps displaying Role label, Name (editable for Leader/Collector/Resident), Area info, and Logout.

---

## 2. Minor Remaining Items (Non-Blocking for MVP)

### `OQ-008` — Exact Hex Colors & Font Family
- Figma exports are flattened visual outputs without CSS/token metadata. All hex colors (`#0D6E5B`, `#094D40`, `#F4F7F6`, etc.) and font family in `DESIGN.md` are marked `[ESTIMATED]`.
- **Action**: Proceed with `[ESTIMATED]` tokens in `packages/design_system` for MVP; fine-tune later if raw Figma tokens are exported.

### `OQ-009` — "QRIS" Label vs "QR Code"
- Figma labels login and checkpoint QR codes as `QRIS`. Keep UI copy aligned with Figma (`QRIS`) unless stakeholder requests renaming to `QR Code` later.
- **Update**: all QR-related copy uses **`QRIS`**. `ARIS` seen in some extracted labels is not a separate product term and must not be used in UI or documentation.

---

## 3. Design Reconciliation Decisions (Resolved)

### `OQ-010` — Collector `Task` Navigation Tab
- **Decision**: Collector bottom navigation has **4 items**: `Dashboard` | `Task` | `Scan QRIS` | `Analytic`.
- The `Task` tab lists today's assigned/approved pickups, task detail, and cancellation; `Scan QRIS` remains the two-stage field execution flow.

### `OQ-011` — Leader `Approval` Tab Renamed to `Task`
- **Decision**: the Leader tab previously documented as `Approval` is named **`Task`**. The screen remains the standalone day-grouped pickup task menu (`LDR-03`).

### `OQ-012` — Resident Data Fields in Leader's `Data Warga`
- **Decision**: adding/editing a resident captures **`Nama`**, **`Jumlah Keluarga`**, and **`Alamat`** only.
- `NIK KK`, `No HP`, and `Jenis Role` are **not** captured in the MVP form. Additional fields may be added later.

### `OQ-013` — Analytic Prediction Widget
- **Decision**: the prediction widget (`Prediksi Des 2026`, trend line) is **optional** for MVP. It is shown as a UI widget using mock values, but its calculation is not a mandatory requirement.

### `OQ-014` — Language Convention
- **Decision**: documentation and code (identifiers, comments, commit messages) use **English**; end-user UI copy uses **Indonesian**, matching the Figma references. Example: the admin login field is documented as “Username or Email”, while the app shows “Username atau Email”.

---

## 4. Architectural Assumptions (MVP)
1. **Cross-Role Mock Data**: Because the 4 apps run as independent executables without a backend in MVP, each app boots with realistic seeded Indonesian mock data (`RT 03 / RW 02 · Kel. Melati`, etc.). Cross-role transitions are verified deterministically via shared tests in `packages/shared`.
2. **Dark Mode Deferred**: Light Mode is implemented per Figma; Dark Mode tokens in `DESIGN.md` remain structural placeholders.

---

## 5. Service Implementation Decisions (Rust backend)

### `OQ-023` — Logout token revocation in the MVP — **DEFERRED**
- **Decision (2026-12-11)**: for the MVP, `POST /v1/auth/logout` only clears the access token from the client / process memory. The service does not persist a revocation record, so the token remains valid until `exp`.
- **Implication**: the API contract wording "revokes the presented token" is not fully met in this phase. Clients must discard the token after logout.
- **Follow-up (required before horizontal scaling or a security hardening pass)**: add a database-backed `auth_sessions` / `revoked_tokens` table (or short token TTL plus refresh rotation) and enforce it in the authentication extractor.
- **Status**: open; approved as a temporary MVP limitation.

