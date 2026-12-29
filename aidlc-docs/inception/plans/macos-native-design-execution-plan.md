# Execution plan: macOS native design

- **Risk:** low to medium. Interface only, except the app menu in Rust. **Rollback:** easy (one branch).
- **Impact:** user-facing yes; structure, data model and existing commands no.

## Stages
| Stage | Decision | Why |
|---|---|---|
| User Stories | SKIP | no new behaviour |
| Application Design, Units Generation | SKIP | existing components, one unit |
| Functional Design, NFR stages, Infrastructure Design | SKIP | no business logic or infrastructure |
| Code Generation | EXECUTE | one unit, steps in the code plan |
| Build and Test | EXECUTE | type check, build, Rust tests, every page looked at in light, dark, narrow and Windows modes |

Order: tokens and shared controls, then shell, pages, popover, app menu. Pages depend on the tokens, so the order is fixed.

Flow (text): requirements (done) -> plan (done) -> code generation -> build and test -> user review.
