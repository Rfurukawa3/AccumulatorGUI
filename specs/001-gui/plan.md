# Implementation Plan: 数値加算器GUIアプリケーション

**Branch**: `001-gui` | **Date**: 2025-10-14 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `/specs/001-gui/spec.md`

## Summary

A cross-platform GUI application built with Rust and egui that allows users to add integers to a running total, view timestamped addition history in reverse chronological order, delete specific log entries with automatic recalculation, and reset all data with confirmation. Data persists only during the application session (in-memory storage).

## Technical Context

**Language/Version**: Rust (stable channel - 1.75+ recommended for modern egui support)
**Primary Dependencies**:
- `egui` 0.27+ (immediate mode GUI framework)
- `eframe` 0.27+ (egui application framework with native + WASM support)
- `chrono` 0.4+ (date/time handling for timestamps)

**Storage**: In-memory only (data lost on application close)
**Testing**: cargo test (unit/integration), cargo clippy (linting), rustfmt (formatting)
**Target Platform**: Windows (primary), with cross-platform support (Linux/macOS)
**Project Type**: Single desktop GUI application
**Performance Goals**:
- UI operations complete within 100ms
- Support 1000+ log entries without UI degradation
- Maintain 60fps rendering

**Constraints**:
- Minimal dependencies (as requested)
- No external storage/database
- No network communication
- Integer-only arithmetic

**Scale/Scope**:
- Single window application
- ~500-1000 lines of code (estimated)
- 4 primary user stories

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

Verify compliance with [constitution.md](../../.specify/memory/constitution.md):

- [x] **Single Responsibility**: Each module has one clear purpose (domain logic, UI, state management)
- [x] **Interface Segregation**: Traits defined for core operations (accumulator behavior)
- [x] **Open/Closed**: Design supports extension via traits and composition
- [x] **Liskov Substitution**: Trait contracts clearly defined and honored
- [x] **Rust Idioms**: Ownership model used, Result types for operations, no unnecessary cloning
- [x] **Modular Architecture**: Clear separation: domain (accumulator logic), application (state), ui (egui)
- [x] **Testing**: Unit tests for domain logic, integration tests for state management
- [x] **Documentation**: All public APIs documented with doc comments
- [x] **Error Handling**: Custom error types for validation failures, proper propagation
- [x] **Dependencies**: Minimal (egui/eframe for GUI, chrono for timestamps only)

*No violations - architecture follows constitution principles.*

## Project Structure

### Documentation (this feature)

```
specs/001-gui/
├── plan.md              # This file
├── research.md          # Phase 0 output (egui best practices, patterns)
├── data-model.md        # Phase 1 output (domain entities)
├── quickstart.md        # Phase 1 output (build/run instructions)
├── contracts/           # Phase 1 output (API/trait definitions)
│   └── accumulator.md   # Core accumulator trait contract
└── tasks.md             # Phase 2 output (NOT created yet - via /speckit.tasks)
```

### Source Code (repository root)

```
src/
├── main.rs                      # Application entry point, eframe setup
├── app.rs                       # Main application struct, egui UI rendering
├── domain/
│   ├── mod.rs                   # Domain module exports
│   ├── accumulator.rs           # Core accumulator logic (add, delete, reset)
│   ├── entry.rs                 # AdditionEntry type definition
│   └── error.rs                 # Custom error types (ValidationError)
└── state/
    ├── mod.rs                   # State module exports
    └── app_state.rs             # Application state management

tests/
├── integration/
│   └── accumulator_tests.rs    # Integration tests for full workflows
└── common/
    └── mod.rs                   # Shared test utilities

Cargo.toml                       # Project dependencies
Cargo.lock                       # Locked dependency versions
README.md                        # Project overview and quickstart
```

**Structure Decision**: Single Rust binary with modular internal structure. The domain module contains pure business logic (accumulator operations, validation), the state module manages application state, and app.rs handles all UI rendering with egui. This follows a clean architecture pattern suitable for the application's scope.

## Complexity Tracking

*No violations to justify - the architecture adheres to all constitution principles.*

## Phase 0: Research & Decisions

### Research Topics

1. **egui Best Practices**
   - Immediate mode GUI patterns
   - State management in egui applications
   - Input validation and error display
   - Modal dialogs (for reset confirmation)
   - List rendering with selectable items

2. **Cross-Platform Considerations**
   - eframe native backend configuration
   - Platform-specific build flags
   - Window management and sizing

3. **Date/Time Formatting**
   - chrono usage for timestamps
   - Localized vs ISO 8601 formatting
   - Display format for Japanese/international users

4. **Integer Handling**
   - Integer type selection (i32 vs i64)
   - Overflow detection and error handling
   - Input parsing from strings

### Key Decisions

**Decision 1: Integer Type**
- **Choice**: `i64` (64-bit signed integer)
- **Rationale**: Provides wide range (-9,223,372,036,854,775,808 to 9,223,372,036,854,775,807), handles negative results from deletions, standard for general-purpose integer arithmetic
- **Alternatives**: `i32` (too limiting for cumulative sums), `BigInt` (overkill, external dependency)

**Decision 2: Timestamp Format**
- **Choice**: Display format: `YYYY-MM-DD HH:MM:SS` (ISO 8601-like, readable)
- **Rationale**: Internationally understood, sortable, concise, no timezone complexity needed (local time only)
- **Alternatives**: Full ISO 8601 with timezone (unnecessary complexity), relative time (less precise)

**Decision 3: Entry Identification**
- **Choice**: Unique ID using monotonic counter (`usize`)
- **Rationale**: Simple, fast, guarantees uniqueness, suitable for in-memory storage
- **Alternatives**: UUID (overkill, external dependency), timestamp-based (collision risk)

**Decision 4: State Management**
- **Choice**: Single `AppState` struct owned by `App`, passed to rendering methods
- **Rationale**: egui's immediate mode model fits well with centralized state, simple to test
- **Alternatives**: Message-passing architecture (unnecessary complexity for this scope)

**Decision 5: Modal Dialog for Reset**
- **Choice**: egui's built-in `Window` with modal flag
- **Rationale**: Native egui feature, no external dependency, sufficient for simple confirmation
- **Alternatives**: Custom modal overlay (more complex), platform-native dialogs (breaks cross-platform)

**Decision 6: Log Entry Selection**
- **Choice**: egui's `Selectable` widget with selected index tracking in state
- **Rationale**: Built-in egui feature, keyboard and mouse navigation, visually clear
- **Alternatives**: Button per entry (cluttered UI), right-click context menu (less discoverable)

**Decision 7: Error Display**
- **Choice**: Inline error text below input field, red color styling
- **Rationale**: Immediate feedback near input context, non-intrusive, follows web form patterns
- **Alternatives**: Toast notifications (transient, might be missed), status bar (too far from context)

**Decision 8: Negative Number Handling**
- **Choice**: Allow negative numbers (treated as subtraction from total)
- **Rationale**: Provides flexibility, matches mathematical intuition, spec doesn't forbid it
- **Alternatives**: Reject negative numbers (limits functionality)

**Decision 9: Log Entry Limit**
- **Choice**: No hard limit, rely on Vec performance (efficient up to 10k+ entries)
- **Rationale**: Rust's Vec handles large collections well, NFR-005 requires 1000 entries to perform well, premature optimization to limit
- **Alternatives**: Fixed limit (arbitrary, might frustrate users), circular buffer (loses history)

**Decision 10: Confirmation Dialog Behavior**
- **Choice**: Show confirmation only when data exists (total != 0 or entries.len() > 0)
- **Rationale**: Balances safety with UX convenience, avoids unnecessary clicks for no-op resets
- **Alternatives**: Always confirm (annoying for empty state), never confirm (dangerous, violates FR-009)

## Phase 1: Design & Data Model

### Domain Model

See [data-model.md](data-model.md) for detailed entity definitions.

**Core Entities:**

1. **AdditionEntry**
   - `id: usize` - Unique identifier (monotonic counter)
   - `value: i64` - The integer that was added
   - `timestamp: DateTime<Local>` - When the entry was created

2. **Accumulator**
   - `entries: Vec<AdditionEntry>` - All addition entries (in insertion order)
   - `next_id: usize` - Counter for generating unique IDs
   - Operations: `add(i64)`, `delete(usize)`, `reset()`, `total() -> i64`

3. **AppState**
   - `accumulator: Accumulator` - The domain model
   - `input_text: String` - Current input field content
   - `error_message: Option<String>` - Validation error to display
   - `selected_entry_id: Option<usize>` - Currently selected log entry
   - `show_reset_confirmation: bool` - Reset dialog visibility

**State Transitions:**

```
Add Number Flow:
  1. User types in input field → input_text updated
  2. User clicks "Add" → validate input_text
  3. If valid → accumulator.add(value), clear input_text, clear error_message
  4. If invalid → set error_message

Delete Entry Flow:
  1. User selects entry → selected_entry_id = Some(id)
  2. User clicks "Delete" → accumulator.delete(id), clear selected_entry_id
  3. Total automatically recalculated (derived from entries)

Reset Flow:
  1. User clicks "Reset" → check if data exists
  2. If data exists → show_reset_confirmation = true
  3. User confirms → accumulator.reset(), show_reset_confirmation = false
  4. User cancels → show_reset_confirmation = false
```

### API Contracts

See [contracts/accumulator.md](contracts/accumulator.md) for trait definitions.

**Core Trait: `AccumulatorOps`**

```rust
pub trait AccumulatorOps {
    fn add(&mut self, value: i64) -> Result<(), ValidationError>;
    fn delete(&mut self, id: usize) -> Result<(), ValidationError>;
    fn reset(&mut self);
    fn total(&self) -> i64;
    fn entries(&self) -> &[AdditionEntry];
}
```

**Error Types:**

```rust
pub enum ValidationError {
    EmptyInput,
    InvalidInteger(String),
    IntegerOutOfRange(String),
    EntryNotFound(usize),
}
```

### UI Layout

```
┌─────────────────────────────────────────────────────┐
│  数値加算器 (Accumulator)                           │
├─────────────────────────────────────────────────────┤
│                                                     │
│  合計: 25                                           │
│  ═══════════════════════════════════════════        │
│                                                     │
│  数値を入力: [__________] [Add]                    │
│  (Error: 整数のみを入力してください)                │
│                                                     │
│  ─────────────────────────────────────────────      │
│                                                     │
│  加算履歴:                                          │
│  ┌──────────────────────────────────────┐          │
│  │ 2025-10-14 10:23:45  +15  [selected] │          │
│  │ 2025-10-14 10:22:30  +10             │          │
│  │                                      │          │
│  └──────────────────────────────────────┘          │
│                                                     │
│  [Delete Selected]  [Reset All]                    │
│                                                     │
└─────────────────────────────────────────────────────┘

Modal Dialog (Reset Confirmation):
┌─────────────────────────────────┐
│  確認                           │
├─────────────────────────────────┤
│  すべてのデータをリセットします │
│  か?                            │
│                                 │
│  [はい]  [いいえ]               │
└─────────────────────────────────┘
```

### Testing Strategy

**Unit Tests (domain logic):**
- `accumulator.rs`: Test add, delete, reset, total calculation
- `entry.rs`: Test entry creation and field access
- `error.rs`: Test error types and Display implementation

**Integration Tests:**
- Full add/delete/reset workflows
- Edge cases: overflow detection, empty operations, invalid IDs
- State consistency: total always matches sum of entries

**Property-Based Tests (optional, if time permits):**
- Use `proptest` to verify invariants:
  - `total()` always equals sum of `entries.iter().map(|e| e.value).sum()`
  - Adding then deleting same entry returns to original state

### Quickstart

See [quickstart.md](quickstart.md) for complete build/run instructions.

**Quick Commands:**
```bash
# Build and run
cargo run

# Run tests
cargo test

# Check code quality
cargo clippy

# Format code
cargo fmt
```

## Phase 2: Task Breakdown

Task generation will be handled by the `/speckit.tasks` command, which will create `tasks.md` based on this plan and the feature specification.

**Expected Task Structure:**
1. **Setup Phase**: Initialize Cargo project, add dependencies
2. **Foundational Phase**: Implement domain models (AdditionEntry, Accumulator)
3. **User Story Implementation**:
   - US1: Add number and display total
   - US2: Display addition history log
   - US3: Delete log entries
   - US4: Reset with confirmation
4. **Polish Phase**: Error handling, edge cases, UI refinement, testing

## Next Steps

1. ✅ Phase 0: Research completed (see Research & Decisions section)
2. ✅ Phase 1: Design completed (see Domain Model and API Contracts sections)
3. ⏭️ Phase 2: Run `/speckit.tasks` to generate actionable task breakdown
4. 🔨 Implementation: Execute tasks from `tasks.md`
5. ✅ Validation: Verify all functional requirements and success criteria

## Notes

- **Constitution Compliance**: Architecture follows all principles - modular structure, single responsibility, trait-based abstraction, minimal dependencies
- **Cross-Platform**: egui/eframe provides native support for Windows/Linux/macOS with single codebase
- **Performance**: In-memory Vec-based storage exceeds NFR-005 requirement (1000 entries), egui's immediate mode ensures <100ms operations
- **Simplicity**: Only 3 dependencies (egui/eframe/chrono), ~500-1000 LOC estimated, straightforward architecture
