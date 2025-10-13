# Implementation Plan: [FEATURE]

**Branch**: `[###-feature-name]` | **Date**: [DATE] | **Spec**: [link]
**Input**: Feature specification from `/specs/[###-feature-name]/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

[Extract from feature spec: primary requirement + technical approach from research]

## Technical Context

<!--
  ACTION REQUIRED: Replace the content in this section with the technical details
  for the project. The structure here is presented in advisory capacity to guide
  the iteration process.
-->

**Language/Version**: Rust (stable channel - check `rustc --version`)
**Primary Dependencies**: [e.g., tokio (async runtime), serde (serialization), clap (CLI) or NEEDS CLARIFICATION]
**Storage**: [if applicable, e.g., SQLite (rusqlite), PostgreSQL (diesel/sqlx), files (std::fs) or N/A]
**Testing**: cargo test (unit/integration), cargo clippy (linting), cargo bench (criterion)
**Target Platform**: [e.g., Linux/Windows/macOS desktop, WASM browser, embedded or NEEDS CLARIFICATION]
**Project Type**: [single/web/mobile - determines source structure]
**Performance Goals**: [domain-specific, e.g., 1000 req/s, 10k lines/sec, 60 fps or NEEDS CLARIFICATION]
**Constraints**: [domain-specific, e.g., <200ms p95, <100MB memory, offline-capable or NEEDS CLARIFICATION]
**Scale/Scope**: [domain-specific, e.g., 10k users, 1M LOC, 50 screens or NEEDS CLARIFICATION]

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

Verify compliance with [constitution.md](.specify/memory/constitution.md):

- [ ] **Single Responsibility**: Each module/component has one clear purpose
- [ ] **Interface Segregation**: Traits are narrow and focused; no forced dependencies
- [ ] **Open/Closed**: Design includes extension points (traits, generics)
- [ ] **Liskov Substitution**: Trait contracts are clear and honored
- [ ] **Rust Idioms**: Ownership model respected, idiomatic patterns used
- [ ] **Modular Architecture**: Clear module boundaries, minimal coupling
- [ ] **Testing**: Test strategy defined (unit, integration, property-based)
- [ ] **Documentation**: Public APIs documented, ADRs for key decisions
- [ ] **Error Handling**: Custom error types planned, proper propagation
- [ ] **Dependencies**: Minimal, justified, and documented

*Any violations MUST be justified in Complexity Tracking section below.*

## Project Structure

### Documentation (this feature)

```
specs/[###-feature]/
├── plan.md              # This file (/speckit.plan command output)
├── research.md          # Phase 0 output (/speckit.plan command)
├── data-model.md        # Phase 1 output (/speckit.plan command)
├── quickstart.md        # Phase 1 output (/speckit.plan command)
├── contracts/           # Phase 1 output (/speckit.plan command)
└── tasks.md             # Phase 2 output (/speckit.tasks command - NOT created by /speckit.plan)
```

### Source Code (repository root)
<!--
  ACTION REQUIRED: Replace the placeholder tree below with the concrete layout
  for this feature. Delete unused options and expand the chosen structure with
  real paths (e.g., apps/admin, packages/something). The delivered plan must
  not include Option labels.
-->

```
# [REMOVE IF UNUSED] Option 1: Single Rust project (DEFAULT)
src/
├── main.rs or lib.rs          # Binary entry point or library root
├── domain/                     # Core business logic (domain models, traits)
├── application/                # Use cases, orchestration
├── infrastructure/             # External adapters (DB, file I/O, HTTP clients)
└── ui/ or cli/                 # User interface (GUI or CLI)

tests/
├── integration/                # Integration tests (in tests/ dir per Rust convention)
└── common/                     # Shared test utilities

Cargo.toml                      # Dependencies and project metadata
Cargo.lock                      # Locked dependency versions

# [REMOVE IF UNUSED] Option 2: Rust workspace (multi-crate project)
Cargo.toml                      # Workspace definition
crates/
├── core/                       # Core domain crate
│   ├── src/
│   └── Cargo.toml
├── api/                        # API/backend crate
│   ├── src/
│   └── Cargo.toml
└── cli/                        # CLI binary crate
    ├── src/
    └── Cargo.toml

# [REMOVE IF UNUSED] Option 3: Web application (Rust backend + frontend)
backend/
├── src/
│   ├── main.rs
│   ├── domain/
│   ├── application/
│   └── infrastructure/
├── tests/
└── Cargo.toml

frontend/
├── src/
│   ├── components/
│   ├── pages/
│   └── services/
└── [package.json or similar depending on frontend tech]
```

**Structure Decision**: [Document the selected structure and reference the real
directories captured above]

## Complexity Tracking

*Fill ONLY if Constitution Check has violations that must be justified*

| Principle Violation | Why Needed | Simpler Alternative Rejected Because |
|---------------------|------------|-------------------------------------|
| [e.g., Single Responsibility] | [specific reason] | [why focused design insufficient] |
| [e.g., Modular Architecture] | [specific reason] | [why simpler structure insufficient] |

Common justifiable violations:
- Performance-critical code requiring unsafe blocks (document safety invariants)
- Tight coupling for optimization (must benchmark to justify)
- Complex abstractions for extensibility (must show concrete extension scenarios)
