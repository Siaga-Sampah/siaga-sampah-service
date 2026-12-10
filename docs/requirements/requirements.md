# Requirements Specification — Siaga Sampah (SMPKL)

> **Project**: Siaga Sampah — *Sistem Manajemen & Pelaporan Kebersihan Lingkungan (SMPKL)*  
> **Target Platform**: Flutter Modular Monorepo (4 independent mobile apps: Collector, Leader, Resident, Admin)  
> **MVP Data Mode**: Mock Data via Repository Pattern (architected for future Cloud/REST API integration)  
> **Primary Sources**: `docs/concept/Laporan_Konsep.pdf` (v2.0, pp. 1–5), Figma exports in `docs/reference/` (`Role_Admin.png`, `Role_Collector.png`, `Role_Leader.png`, `Role_Resident.png`), and **Approved Stakeholder Decisions** (logged in `docs/open-questions.md`).
>
> **2026-12-11 revision (approved)**: the data/API contract is now defined by [docs/database/erd.md](../database/erd.md) and [docs/api/README.md](../api/README.md). Key changes: Admin logs in with **email or phone + password** (no username); **Leader logs in with a `leader:` QR issued by Admin**; each role has its own login QR; dues use a cash **token** (`TUN-YYMM-NNN`) shown as a QR and verified by the Leader; dues status is `pending`; pickup status is limited to `submitted`/`scheduled`/`completed`/`rejected`; **`pickup_time` is removed**; Collector completes pickups without a QR and cannot cancel/reject. Where this document still describes the older mock-era flow, the ERD/API contract and `docs/open-questions.md` win.

---

## 1. Application Overview

### 1.1 Purpose
Siaga Sampah (SMPKL) is a micro-scale public service digitalization system for neighborhood-level (*Rukun Tetangga* / RT) waste collection management and monthly sanitation dues (*iuran*) transparency. It replaces informal verbal coordination and manual paper ledgers with structured mobile workflows across four distinct user roles (`Laporan_Konsep.pdf`, p. 1).

### 1.2 Scope
The system covers:
- **Role-separated mobile applications** for four actors: Administrator (`admin`), Ketua RT (`leader`), Warga (`resident`), and Petugas (`collector`).
- **Area & QR-based onboarding**: Admin creates Areas (`AreaID` QR plus `leader:` and `collector:` login QR codes); Leader scans their `leader:` QR to sign in and generates `resident:` login QRs for offline resident onboarding.
- **Waste collection tracking**: Start/Finish `AreaID` QR scans paired with **live camera photo proof** (gallery disabled) and **estimated volume categorization** (`Small`, `Medium`, `Large`, `Extra Large`).
- **Additional/event pickup requests**: Resident submits requests (H-1 rule, max 5 requests/day per RT); Leader approves/rejects via a day-grouped standalone menu (Today & Future); Collector views **Today's approved** requests only.
- **Cash-only sanitation dues (*iuran*) & deposit handover**: Resident pays cash to Leader -> Leader confirms `Lunas` -> Leader hands over cash deposit to Collector (`MENUNGGU_KONFIRMASI` + photo proof) -> Collector confirms `SELESAI_DISETOR`.
- **Operational & financial analytics** at RT level (Leader, Collector) and cross-RT level (Admin).
- **Simple Profile screen** across all 4 apps (role label, name, area info, logout).

**Out of Scope (MVP)**:
- Bank transfer (`Transfer Bank` shown but disabled) and payment gateway integration.
- Live backend server / Firebase deployment (MVP uses realistic seeded mock repositories).
- Multi-collector assignment UI (schema supports `List<String> collectorIds`, MVP issues 1 `CollectorID` per Area).
- Hardware IoT sensors (`Laporan_Konsep.pdf`, p. 2).

### 1.3 Target Users
| App | Role Code | Indonesian Label | Target User Profile |
| :--- | :--- | :--- | :--- |
| `apps/admin` | `ADMIN` | Administrator | Service manager creating Areas, generating `AreaID` + `leader:`/`collector:` login QRs, and monitoring cross-RT analytics |
| `apps/leader` | `NEIGHBORHOOD_COMMITTEE` | Ketua RT | Neighborhood head signing in via `leader:` QR, generating `resident:` QRs, approving pickups, confirming cash dues by token, and handing over deposits |
| `apps/resident` | `RESIDENT` | Warga | Household resident signing in via `resident:` QR, completing own Name/Address, submitting H-1 pickup requests, and paying cash dues with a token QR |
| `apps/collector` | `GARBAGE_COLLECTOR` | Petugas ("Kang Sampah") | Field collector signing in via `collector:` QR, scanning `AreaID` (`Mulai`/`Selesai`) + live camera photo + Volume enum, completing Today's pickups, and confirming cash deposits |

---

## 2. Role Analysis

### 2.1 Administrator (`apps/admin`)
- **Responsibilities**: Log in (`admin`/`admin` MVP); create/edit/delete **Area** (`RT No`, `RW No`, `Kelurahan`, `Kecamatan`, `City`); generate `AreaID` and `CollectorID` UUID QR codes; monitor cross-RT operational & dues analytics; manage own simple Profile.
- **Restrictions**: Does not manage individual Residents (managed by Leader) and does not enter Leader/Collector names during Area creation.
- **Navigation**: Auth (`Login Administrator`) -> Main Tabs: `Dashboard` | `Analytic` | `Profil`.

### 2.2 Ketua RT / Leader (`apps/leader`)
- **Responsibilities**: Scan `AreaID` to sign in (auto-assigned to Area) and set own Name in Profile; place `AreaID` physically in the RT; generate unassigned `ResidentID` (UUID QR) for offline resident onboarding; view Residents who have scanned & registered; approve/reject day-grouped pickup requests (Today & Future, max 5/day); confirm resident cash dues (`Lunas` / `Tolak`); submit cash deposit handover to Collector; view RT analytics.
- **Restrictions**: Scoped strictly to own Area. Past pickup requests are hidden.
- **Navigation**: Auth (`Login Ketua RT` -> `Scan AreaID`) -> Main Tabs: `Dashboard` | `Task` | `Iuran` | `Data Warga` | `Analytic` (+ `Profil` accessible from header/menu).

### 2.3 Warga / Resident (`apps/resident`)
- **Responsibilities**: Scan `ResidentID` to sign in (auto-assigned to Area) and input own Name & Block/Address on first setup; submit additional/event pickup requests (H-1 constraint, max 5/day per RT); track request progress; view cash payment instructions (`Tunai`) and payment history/receipts; manage own simple Profile.
- **Restrictions**: `Transfer Bank` is shown but disabled in MVP; cannot view other residents' data.
- **Navigation**: Auth (`Login Warga` -> `Scan ResidentID` -> `Lengkapi Profil` if first time) -> Main Tabs: `Dashboard` | `Pengajuan` | `Pembayaran` | `History` (+ `Profil` accessible from header/menu).

### 2.4 Petugas / Collector (`apps/collector`)
- **Responsibilities**: Scan `CollectorID` to sign in (auto-assigned to Area) and set own Name in Profile; scan `AreaID` at `01 Mulai` (+ live camera arrival photo) and `02 Selesai` (+ live camera clean-site photo + Volume Enum `Small`/`Medium`/`Large`/`Extra Large`); view **Today's approved** pickup requests only; confirm cash deposit handovers from Leader (`SELESAI_DISETOR`); view Collector analytics.
- **Restrictions**: Ultra-minimalist task-oriented UI; gallery upload disabled on photo proof; no past or future pickup requests shown.
- **Navigation**: Auth (`Login Petugas` -> `Scan CollectorID`) -> Main Tabs: `Dashboard` | `Task` | `Scan QRIS` | `Analytic` (+ `Profil` accessible from header/menu, plus `Notifikasi` / `Setoran` access).

---

## 3. Functional Requirements

### 3.1 Authentication & Onboarding (`AUTH`)
| ID | Requirement | Role(s) |
| :--- | :--- | :--- |
| `FR-AUTH-001` | Admin shall authenticate using **email + password or phone + password** (no username; MVP credentials `admin@siaga-sampah.id` / `admin`). | Admin |
| `FR-AUTH-002` | Leader shall authenticate by scanning the `leader:` login QR issued by Admin (`user_leaders.login_qr_id`), binding their session to that Area. | Leader |
| `FR-AUTH-003` | Collector shall authenticate by scanning the `collector:` login QR issued by Admin (`user_collectors.login_qr_id`), binding their session to their Area. | Collector |
| `FR-AUTH-004` | Resident shall authenticate by scanning the `resident:` login QR issued offline by Leader (`user_residents.login_qr_id`). On first login, Resident completes Name and Address, which appear in Leader's Resident List. | Resident |
| `FR-AUTH-005` | All 4 apps shall provide a simple `Profil` screen displaying Role label, Name (editable for Leader/Collector/Resident), Area info, and Logout action. | All |

### 3.2 Administrator Features (`ADMIN`)
| ID | Requirement |
| :--- | :--- |
| `FR-ADMIN-001` | Display KPI summary (`Jumlah RT`, `Ketua RT Aktif`, `Total Warga`) and searchable Area list. |
| `FR-ADMIN-002` | Create/Edit/Delete **Area** with fields: `RT No`, `RW No`, `Kelurahan` (Sub-District), `Kecamatan` (District), and `City` (no Leader/Collector name required). *The Ketua RT fields shown in the Figma design are intentionally excluded (see `OQ-002`).* |
| `FR-ADMIN-003` | Upon saving an Area, automatically generate UUID-based **`AreaID`** QR plus **`leader:`** and **`collector:`** login QRs (1 collector in MVP). Allow viewing/regenerating the Area QR. |
| `FR-ADMIN-004` | View cross-RT `Operasional` analytics (collection counts, estimated volume summary, per-RT performance) and `Setoran RT` cash recapitulation. |

### 3.3 Ketua RT / Leader Features (`LEADER`)
| ID | Requirement |
| :--- | :--- |
| `FR-LEADER-001` | Display Dashboard KPIs (`Perlu konfirmasi`, `Sudah lunas`, `Terkumpul`), pending resident cash payment confirmations (`Konfirmasi Lunas` / `Tolak`), and quick access to `AreaID` operational QR & `Serah Terima Kas` (Cash Handover). |
| `FR-LEADER-002` | Generate unassigned **`ResidentID`** (UUID QR code) without pre-entering Resident Name or Address. Display list of Residents who have signed in via `ResidentID` (`Data Warga`), and allow editing a resident's **`Nama`**, **`Jumlah Keluarga`**, and **`Alamat`** only (no `NIK KK` / `No HP` in MVP). |
| `FR-LEADER-003` | Standalone **Pickup Task** menu (`Task`): display pickup requests grouped by day for **Today & Future** only (past requests hidden), enforce/display max **5 requests/day** per RT, view detail, and **Approve (`Terima`)** or **Reject (`Tolak`)**. |
| `FR-LEADER-004` | Monitor monthly RT cash dues (`Iuran`) with status (`Semua`, `Belum`, `Lunas`), month, and year filters. |
| `FR-LEADER-005` | Submit **Cash Deposit Handover** (`Serah Terima Kas`) to Collector: input nominal amount and attach photo proof -> status becomes `MENUNGGU_KONFIRMASI`. |
| `FR-LEADER-006` | View RT `Analytic` (`Iuran Bulanan`, `Pengambilan`, `Volume Sampah` estimation & composition). The prediction widget (next-month estimate / trend) is optional for MVP and may use mock values. |

### 3.4 Warga / Resident Features (`RESIDENT`)
| ID | Requirement |
| :--- | :--- |
| `FR-RESIDENT-001` | Display Dashboard KPIs (`Total pengajuan`, `Dalam proses`, `Selesai`), approval notification banner, active request stepper (`Diajukan (`submitted`) -> Terjadwal (`scheduled`) -> Selesai (`completed`)`; `Ditolak` maps to `rejected`), and `Buat pengajuan baru` CTA. |
| `FR-RESIDENT-002` | Submit additional/event pickup request (`Pengajuan`) with **H-1 minimum date** validation (cannot select today/past) and **5 requests/day per RT quota** check (reject/disable when daily quota is full). |
| `FR-RESIDENT-003` | View monthly sanitation dues (`Pembayaran`) with **Cash (`Tunai`) only** (`Transfer Bank` shown but disabled for MVP) and 3-step cash payment instructions. |
| `FR-RESIDENT-004` | View `History Pembayaran` (cash transactions) with year filter and `Detail Pembayaran` (`Download Struk Pembayaran`). |

### 3.5 Petugas / Collector Features (`COLLECTOR`)
| ID | Requirement |
| :--- | :--- |
| `FR-COLLECTOR-001` | Display Dashboard KPIs (`Bukti scan`, `Volume Terangkut` / scan summary), **Today's approved** pickup requests banner/list (no past or future requests), and `Daftar bukti scan` with date/status filters. |
| `FR-COLLECTOR-002` | Perform **`01 Mulai`** task validation: scan `AreaID` QR + capture **live camera photo** of cart on arrival (`Foto Gerobak Awal`, gallery disabled) -> status `Proses`. |
| `FR-COLLECTOR-003` | Perform **`02 Selesai`** task validation: scan `AreaID` QR + capture **live camera photo** of clean site (`Foto Hasil Angkut`, gallery disabled) + select **Estimated Volume Enum** (`Small` = 120 L, `Medium` = 320 L, `Large` = 450 L, `Extra Large` = 800 L) -> status `Selesai`. |
| `FR-COLLECTOR-004` | View pending **Cash Deposit Handover** (`MENUNGGU_KONFIRMASI`) from Leader (nominal + photo proof) and tap simple **Confirm (`Konfirmasi Setoran`)** -> locks status to `SELESAI_DISETOR`. |
| `FR-COLLECTOR-005` | View Collector `Analytic` (`Iuran Bulanan`, `Pengambilan` summary & period filters). |
| `FR-COLLECTOR-006` | View the `Task` tab: today's assigned/approved (`scheduled`) pickup tasks with detail; mark a task `completed` directly (no QR, no time field). Cancellation by Collector is removed from MVP. |

---

## 4. Non-Functional Requirements

| ID | Category | Requirement |
| :--- | :--- | :--- |
| `NFR-PERF-001` | Performance | Screens and filters shall render at 60fps with mock data; simulated async latency (300–500ms) shall exercise loading states cleanly. |
| `NFR-MAINT-001` | Maintainability | Melos + Dart Workspace monorepo with strict unidirectional dependencies (`apps/*` -> `features/*` -> `shared` -> `core`/`design_system`). |
| `NFR-MAINT-002` | Maintainability | Repository Pattern isolates Presentation/Notifiers from Mock vs future API data sources. |
| `NFR-REL-001` | Reliability | Every async screen handles Loading, Empty, Error, and Populated states; H-1 and 5/day quota rules are enforced in domain/repository layer. |
| `NFR-USA-001` | Usability | Collector UI uses large tap targets, minimal text, and simple 1-tap confirmations (`Laporan_Konsep.pdf`, p. 3, 5). |
| `NFR-ACC-001` | Accessibility | Minimum touch target `44pt` (iOS) / `48dp` (Android); dynamic font scaling; color always paired with text status labels. |
| `NFR-SEC-001` | Security | Gallery upload disabled for Collector field proof photos (live camera only). |
| `NFR-COMP-001` | Compatibility | All 4 apps build independently for Android and iOS on latest stable Flutter & Dart. |
| `NFR-TEST-001` | Testability | Deterministic unit, widget, and integration tests using `0ms` mock repository overrides. |

---

## 5. Workflow Analysis

### 5.1 Onboarding & QR Hierarchy
```mermaid
sequenceDiagram
    actor Admin
    actor Leader as Ketua RT
    actor Collector as Petugas
    actor Resident as Warga

    Admin->>Admin: Login (email/phone + password) & Create Area
    Admin-->>Leader: Issue AreaID QR + leader: login QR
    Admin-->>Collector: Issue collector: login QR
    Leader->>Leader: Scan leader: QR to Sign-In & Set Name
    Leader->>Leader: Place AreaID at RT Operational Point
    Collector->>Collector: Scan collector: QR to Sign-In & Set Name
    Leader-->>Resident: Generate account + share resident: login QR
    Resident->>Resident: Scan resident: QR -> Input Name & Address
    Resident-->>Leader: Auto-appears in Leader's Data Warga list
```

### 5.2 Collector Two-Stage Validation (`Mulai` & `Selesai`)
```mermaid
stateDiagram-v2
    [*] --> Ready: Scheduled / Approved Today
    Ready --> InProgress: 01 Mulai: Scan AreaID QR\n+ Live Camera Photo (Arrival)
    InProgress --> Completed: 02 Selesai: Scan AreaID QR\n+ Live Camera Photo (Clean Site)\n+ Volume Enum (Small/Medium/Large/Extra Large)
    Completed --> [*]
```

### 5.3 Pickup Request & Task Approval (H-1, Max 5/Day)
```mermaid
sequenceDiagram
    actor Resident as Warga
    actor Leader as Ketua RT
    actor Collector as Petugas

    Resident->>Leader: Submit Pengajuan (Date >= H+1, Quota < 5/day)
    Note over Leader: Standalone Task Menu\n(Grouped by Day: Today & Future)
    alt Approved
        Leader->>Resident: Terima -> Status: Terjadwal
        Leader-->>Collector: Visible on Collector Today's List (on target day)
    else Rejected
        Leader->>Resident: Tolak -> Status: Dibatalkan
    end
```

### 5.4 Cash-Only Dues & Deposit Handover
```mermaid
sequenceDiagram
    actor Resident as Warga
    actor Leader as Ketua RT
    actor Collector as Petugas
    participant API as Backend API

    Resident->>API: POST /dues-payments -> pending + token TUN-YYMM-NNN
    Resident-->>Leader: Show token QR + hand over cash
    Leader->>API: GET /dues-payments/by-token?token=...
    Leader->>API: POST /dues-payments/{id}/confirm -> paid
    Note over Leader,Collector: End of Period Cash Handover
    Leader->>Collector: Input Amount + Photo Proof (waiting_confirmation)
    Collector->>Leader: Tap Konfirmasi Setoran (confirmed)
```

---

## 6. Screen Inventory

### 6.1 Administrator (`apps/admin`)
| ID | Screen Name | Purpose | Nav Entry | Expected States |
| :--- | :--- | :--- | :--- | :--- |
| `ADM-01` | Login Administrator | Hardcoded `admin`/`admin` MVP login | App Launch | Default, Loading, Error |
| `ADM-02` | Dashboard | KPI summary, searchable Area list, `+` FAB | Tab `Dashboard` | Loading, Populated, Empty |
| `ADM-03` | Kelola / Tambah / Edit Area (Sheets) | Input RT/RW/Kelurahan/Kecamatan/City; view/regenerate `AreaID` & `CollectorID` QRs | `+` FAB or `Edit / Hapus` | Default, Validation Error, QR Generated |
| `ADM-04` | Analytic | Cross-RT `Operasional` & `Setoran RT` charts | Tab `Analytic` | Loading, Populated |
| `ADM-05` | Profil | Simple role label (`Administrator`), name, logout | Tab `Profil` | Default |

### 6.2 Ketua RT / Leader (`apps/leader`)
| ID | Screen Name | Purpose | Nav Entry | Expected States |
| :--- | :--- | :--- | :--- | :--- |
| `LDR-01` | Login & Scan `AreaID` | Scan `AreaID` QR to sign in & bind Area | App Launch | Default, Scanning, Error |
| `LDR-02` | Dashboard | KPI summary, Resident cash confirmations (`Konfirmasi Lunas`/`Tolak`), `AreaID` QR viewer, `Serah Terima Kas` trigger | Tab `Dashboard` | Loading, Populated, Empty |
| `LDR-03` | Pickup Task (Standalone Menu) | Day-grouped pickup requests (Today & Future, max 5/day), detail sheet, `Terima` / `Tolak` | Tab `Task` | Loading, Populated, Empty |
| `LDR-04` | Iuran | Monthly RT cash dues list with status/month/year filters | Tab `Iuran` | Loading, Populated, Filtered |
| `LDR-05` | Data Warga | Generate unassigned `ResidentID` QR & view registered residents | Tab `Data Warga` | Loading, Populated, Empty |
| `LDR-06` | Serah Terima Kas (Sheet) | Input deposit nominal + photo proof for Collector confirmation | Dashboard action | Default, Submitting, `MENUNGGU_KONFIRMASI` |
| `LDR-07` | Analytic | `Iuran Bulanan`, `Pengambilan`, `Volume Sampah` charts | Tab `Analytic` | Loading, Populated |
| `LDR-08` | Profil | Simple role label (`Ketua RT`), editable Name, Area info, Logout | Header / Menu | Default, Editing |

### 6.3 Warga / Resident (`apps/resident`)
| ID | Screen Name | Purpose | Nav Entry | Expected States |
| :--- | :--- | :--- | :--- | :--- |
| `RES-01` | Login & Scan `ResidentID` | Scan `ResidentID` QR to sign in & bind Area | App Launch | Default, Scanning, Error |
| `RES-02` | Lengkapi Data Warga (First Login) | Input Resident Name & Block/Address after first scan | Post-scan (if profile incomplete) | Default, Validation Error |
| `RES-03` | Dashboard | KPI summary, approval banner, 4-step progress stepper, `Buat pengajuan baru` | Tab `Dashboard` | Loading, Populated, Empty |
| `RES-04` | Pengajuan | Event pickup form with H-1 date rule & 5/day quota feedback | Tab `Pengajuan` | Default, Quota Full Error, Submitting |
| `RES-05` | Pembayaran (Cash Only) | Monthly bill (`Rp25.000`) + 3-step `Tunai` instructions (`Transfer Bank` shown but disabled) | Tab `Pembayaran` | Unpaid, Paid |
| `RES-06` | History & Detail Pembayaran | Cash payment history + receipt download | Tab `History` | Loading, Populated, Empty |
| `RES-07` | Profil | Simple role label (`Warga`), editable Name & Address, Area info, Logout | Header / Menu | Default, Editing |

### 6.4 Petugas / Collector (`apps/collector`)
| ID | Screen Name | Purpose | Nav Entry | Expected States |
| :--- | :--- | :--- | :--- | :--- |
| `COL-01` | Login & Scan `CollectorID` | Scan `CollectorID` QR to sign in | App Launch | Default, Scanning, Error |
| `COL-02` | Dashboard | 2-col KPI, **Today's approved** pickup requests, `Daftar bukti scan` + filters, `Setoran Kas` confirmation banner | Tab `Dashboard` | Loading, Populated, Empty |
| `COL-03` | Scan QRIS (`01 Mulai` / `02 Selesai`) | Select stage -> Scan `AreaID` QR -> Live camera photo (no gallery) -> Volume Enum (`Small`/`Medium`/`Large`/`Extra Large`) on `Selesai` | Tab `Scan QRIS` | Stage Select, Scanning, Camera Proof, Volume Select |
| `COL-04` | Konfirmasi Setoran Kas (Sheet) | View Leader nominal + photo proof -> 1-tap `Konfirmasi Setoran` (`SELESAI_DISETOR`) | Dashboard banner | Pending, Confirmed |
| `COL-05` | Analytic | `Iuran Bulanan` & `Pengambilan` summary | Tab `Analytic` | Loading, Populated |
| `COL-06` | Profil | Simple role label (`Petugas`), editable Name, Area info, Logout | Header / Menu | Default, Editing |
| `COL-07` | Task List | Today's assigned/approved pickup tasks, task detail, cancel task with reason | Tab `Task` | Loading, Populated, Empty |
