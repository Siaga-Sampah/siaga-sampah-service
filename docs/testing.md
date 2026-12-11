# Testing Strategy

Test levels, tooling, and rules for the Rust service.

## Testing Strategy

| Level | Scope | Expectation |
| :--- | :--- | :--- |
| **Unit** | H-1 and quota rules, token generation, state transitions, area scoping, validators, mappers. | Deterministic, no network or database. |
| **Integration** | Each endpoint against a real PostgreSQL instance (migrations + seed roles). | Covers happy paths plus `400/401/403/404/409/422`. |
| **Contract** | Request/response shapes against `docs/api/*.md` examples. | Protects the mobile apps from silent wire-format drift. |
| **End-to-end role flows** | Admin creates Area → Leader/Collector QR login → Resident onboarding → pickup approval → scan → dues token → handover confirm. | One deterministic scenario per critical journey. |

Tests must never depend on execution order or wall-clock time; inject the clock for date-based rules.
