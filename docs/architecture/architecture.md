# Architecture Specification — Siaga Sampah (SMPKL)

> **Architecture Style**: Feature-First Modular Monorepo (Dart Workspace + Melos)  
> **State Management & DI**: Riverpod  
> **Navigation**: `go_router` (per-app router)  
> **Data Access**: Repository Pattern (MVP Mock Data -> Future Cloud/REST API)

---

## 1. Monorepo Structure

The repository uses a Flutter/Dart monorepo managed by **Melos** and native Dart Workspaces (`pubspec.yaml` at root).

```text
siaga-sampah-mobile/
├── AGENTS.md
├── DESIGN.md
├── README.md
├── pubspec.yaml                  # Dart workspace root + Melos scripts (analyze, test, format)
│
├── apps/
│   ├── collector/                # Petugas app (APK/IPA)
│   │   ├── AGENTS.md
│   │   ├── pubspec.yaml
│   │   └── lib/main.dart
│   ├── leader/                   # Ketua RT app (APK/IPA)
│   │   ├── AGENTS.md
│   │   ├── pubspec.yaml
│   │   └── lib/main.dart
│   ├── resident/                 # Warga app (APK/IPA)
│   │   ├── AGENTS.md
│   │   ├── pubspec.yaml
│   │   └── lib/main.dart
│   └── admin/                    # Administrator app (APK/IPA)
│       ├── AGENTS.md
│       ├── pubspec.yaml
│       └── lib/main.dart
│
├── packages/
│   ├── core/                     # Technical foundations (no UI, no domain)
│   │   └── lib/src/
│   │       ├── constants/
│   │       ├── exceptions/
│   │       ├── extensions/
│   │       ├── network/          # HTTP client abstractions for future API
│   │       ├── routing/          # Shared route helpers & guards
│   │       └── utils/            # Formatters (Rp, dates), UUID helpers, validators
│   │
│   ├── design_system/            # Tokens, themes, typography, reusable UI widgets
│   │   └── lib/src/
│   │       ├── tokens/
│   │       ├── themes/
│   │       ├── typography/
│   │       ├── components/       # Buttons, cards, status pills, sheets, inputs, charts
│   │       └── layouts/          # Scaffold shells, safe-area wrappers, KPI strips
│   │
│   ├── shared/                   # Shared domain models, repository contracts, mock store, providers
│   │   └── lib/src/
│   │       ├── models/           # Immutable domain entities & enums
│   │       ├── repositories/     # Abstract contracts + MVP mock implementations
│   │       ├── services/         # Domain services (QR payload parser, quota validator, receipt builder)
│   │       └── providers/        # Riverpod repository & session providers
│   │
│   └── features/                 # Reusable functional feature modules
│       ├── authentication/       # Admin login, QR login (AreaID/CollectorID/ResidentID), simple Profile
│       ├── qr_scanner/           # Camera viewfinder, torch toggle, QR frame overlay
│       └── analytics_charts/     # Shared bar charts & period filter sheets
│
└── docs/
    ├── concept/                  # Laporan_Konsep.pdf
    ├── reference/                # Role_*.png Figma exports
    ├── requirements/
    │   └── requirements.md
    ├── architecture/
    │   └── architecture.md
    └── open-questions.md
```

---

## 2. Package Responsibilities & Dependency Direction

### 2.1 Package Responsibilities
| Package | Responsibility | Must NOT Contain |
| :--- | :--- | :--- |
| `core` | Technical foundations, formatters, exceptions, network client interfaces, routing helpers | Flutter UI widgets, role-specific business rules, domain entities |
| `design_system` | Design tokens, `ThemeData`, typography, reusable UI components, layout shells | Business logic, Riverpod providers, repository calls, role rules |
| `shared` | Domain entities, abstract repository contracts, MVP mock repositories/data sources, shared Riverpod DI providers | App-specific navigation routers, full screen implementations |
| `features/*` | Self-contained reusable UI/state modules composed by multiple apps (`authentication`, `qr_scanner`, `analytics_charts`) | Direct dependencies on other `features/*` or `apps/*` |
| `apps/*` | Role-specific screens, `go_router` configuration, role navigation shell, app entry point (`main.dart`), DI overrides | Cross-app imports (`apps/leader` must never import `apps/resident`) |

### 2.2 Dependency Graph
```mermaid
flowchart TB
    subgraph Applications
        A[apps/collector]
        B[apps/leader]
        C[apps/resident]
        D[apps/admin]
    end

    subgraph SharedPackages["Shared Packages"]
        E["packages/features/*"]
        S[packages/shared]
        F[packages/core]
        G[packages/design_system]
    end

    A --> E & S & F & G
    B --> E & S & F & G
    C --> E & S & F & G
    D --> E & S & F & G

    E --> S & F & G
    S --> F
    G --> F
```

**Strict Rules**:
1. **Unidirectional only**: Arrows point strictly downward. Circular dependencies are forbidden.
2. **No sibling app imports**: `apps/*` packages are completely isolated from each other.
3. **No sibling feature imports**: `packages/features/a` must not depend on `packages/features/b`; coordinate via `packages/shared` or app-level composition.
4. **No role logic in `design_system`**: Generic widgets accept data/callbacks via parameters only.

---

## 3. Core Domain Models (`packages/shared`)

> **Contract note**: the Dart models in `packages/shared` have been aligned with the **backend contract** defined by [docs/database/erd.md](../database/erd.md) and [docs/api/README.md](../api/README.md). `pickupTime`, the `reviewed` status, `username`, and the `resident_qrs` pool are gone; enum wire values are snake_case on the API (`pending`, `in_progress`, `extra_large`, `waiting_confirmation`) and mapped by a future DTO layer.

Target backend entities (see ERD §2 for the authoritative schema):
- **`Area`** → `areas`: `id`, `areaQrId`, `rtNo`, `rwNo`, `subDistrict`, `district`, `city`, `active`.
- **`UserProfile`** → `users` + one `user_*` profile: `id`, `role`, `email?`, `phone?`, `password` (hash), `active`, profile `id`, `userId`, `name?`, `photoKey?`, `areaId?`, `loginQrId?`, `address?`, `familyCount`.
- **`PickupRequest`** → `pickup_requests`: `id`, `areaId`, `userId`, `userName`, `userAddress`, `eventType`, `pickupDate`, `status` (`submitted` / `scheduled` / `completed` / `rejected`), `reviewedBy?`, `reviewedAt?`, `rejectionReason?`, `completedBy?`, `completedAt?`, `notes?`. **No `pickupTime`, no `reviewed` status.**
- **`CollectionScan`** → `collection_scans`: `id`, `areaId`, `userId`, `startedAt`, `startPhotoKey`, `completedAt?`, `completionPhotoKey?`, `estimatedVolume?`, `volumeLiters?`, `dominantCategory?`, `status` (`in_progress` / `completed`).
- **`DuesPayment`** → `dues_payments`: `id`, `areaId`, `userId`, `userName`, `userAddress`, `periodMonth`, `periodYear`, `amount`, `method`, `status` (`unpaid` / `pending` / `paid` / `rejected`), `token?`, `paidAt?`, `confirmedBy?`, `confirmedAt?`, `rejectionReason?`.
- **`CashHandover`** → `cash_handovers`: `id`, `areaId`, `giverId`, `recipientId`, `amount`, `proofPhotoKey`, `status` (`waiting_confirmation` / `confirmed`), `submittedAt`, `confirmedAt?`.

MVP Dart equivalents (unchanged code, for reference): `Area(id, rtNo, rwNo, kelurahan, kecamatan, city, areaId, collectorIds)`, `UserProfile(id, role, name?, areaId?, blockAddress?, familyCount)`, `PickupRequest(... pickupTime, status with reviewed ...)`, `CollectionScan(... arrivalPhotoPath ...)`, `DuesPayment(... pendingConfirmation, paidAt ...)`, `CashHandover(... leaderId, collectorId, nominal, proofPhotoPath ...)`.

### 3.1 Estimated Volume Mapping (`EstimatedVolume`)

| Enum | UI label | Capacity | Cubic meters |
| :--- | :--- | :--- | :--- |
| `small` | Tong | 120 L | `0,12 m³` |
| `medium` | Gerobak Sedang | 320 L | `0,32 m³` |
| `large` | Gerobak Besar | 450 L | `0,45 m³` |
| `extraLarge` | Mobil Bak | 800 L | `0,80 m³` |

Collector may also enter a custom volume; the enum is the categorized estimate used for analytics.

---

## 4. Layered Architecture & Repository Pattern

```mermaid
flowchart LR
    P["Presentation Layer\n(Widgets / Screens)"] --> SM["Application / State Layer\n(Riverpod Notifiers)"]
    SM --> RC["Domain Layer\n(Entities & Repository Contracts)"]
    RI["Data Layer\n(Mock / API Repository Impl)"] -. implements .-> RC
    RI --> DS["Data Source\n(Seeded Mock Store / HTTP / Cloud)"]
```

- **Repository Contracts** (`packages/shared`): `AuthRepository`, `AreaRepository`, `ResidentRepository`, `PickupRequestRepository`, `CollectionScanRepository`, `DuesRepository`, `CashHandoverRepository`, `AnalyticsRepository`.
- **Camera Proof Rule**: Collector photo capture uses live camera capture only (gallery picker disabled) and passes local file paths to `CollectionScanRepository` / `CashHandoverRepository`.

---

## 5. MVP Mock Data & Cross-Role Strategy

### 5.1 Realistic Seeded Mock Data
Mock repositories use a configurable `MockBehaviorConfig` (default `300ms` latency; `0ms` in tests) and realistic Indonesian neighborhood data (`RT 03 / RW 02 · Kel. Melati · Kec. Sukamaju · Kota Bekasi`, resident names, realistic `Rp25.000` monthly dues, and `Small`/`Medium`/`Large`/`Extra Large` collection logs).

### 5.2 Business Rule Enforcement in Mock Repositories
- **Auth**: `admin`/`admin` hardcoded for Admin; UUID QR validation for `AreaID`, `CollectorID`, `ResidentID`.
- **Pickup Quota**: `MockPickupRequestRepository.submitRequest()` enforces `pickupDate >= today + 1 day` (H-1) and rejects if `count(areaId, pickupDate) >= 5`.
- **Day Filtering**: Leader queries Today & Future (`>= today`); Collector queries Today only (`== today` and `status == scheduled`).

### 5.3 Cross-Role Persistence Assumption (MVP)
Because the four apps run as independent executables without a backend in MVP, each app boots with a consistent seeded `MockDataSource`. Cross-role state transitions (e.g., Resident submits -> Leader approves -> Collector sees Today's request; Leader submits cash handover -> Collector confirms) are verified deterministically via shared integration tests in `packages/shared`.

---

## 6. State Management (`Riverpod`) & Navigation (`go_router`)

- **Riverpod**: Repository providers live in `packages/shared` and are overridden in `ProviderScope` at each app's `main.dart` or test harness. Screen state uses `AsyncNotifier` / `Notifier` with immutable state classes.
- **`go_router`**: Each app owns its `GoRouter` with an auth redirect guard (including Resident's post-scan `Lengkapi Data Warga` check if `name`/`blockAddress` is empty) and `StatefulShellRoute.indexedStack` for bottom navigation tabs.

---

## 7. Mock-to-API Migration Strategy

1. Implement `Api*Repository` + `*Dto` mappers in `packages/shared` (or `packages/data_remote`).
2. Swap Riverpod provider overrides in each app's `main.dart` via environment flag (`--dart-define=USE_MOCK=false`).
3. **Zero changes** required in `apps/*/screens`, `packages/design_system`, or Riverpod UI notifiers.

---

## 8. Testing Strategy

| Test Type | Scope | Tooling & Rules |
| :--- | :--- | :--- |
| **Unit Tests** | Domain entities, H-1 & 5/day quota validator, `EstimatedVolume` enum, mock repositories, Riverpod notifiers | `flutter_test` / `test`; `0ms` mock latency |
| **Widget Tests** | `design_system` components, forms, loading/empty/error states, role screens (including Pickup Task & Cash Handover) | `flutter_test` with `ProviderScope` overrides |
| **Integration Tests** | End-to-end role journeys (QR Login, Resident H-1 submit, Leader Approve/Handover, Collector Photo+Volume Scan & Confirm) | `integration_test` with deterministic mock overrides |
