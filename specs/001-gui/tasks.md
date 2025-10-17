# Tasks: 数値加算器GUIアプリケーション

**Input**: Design documents from `/specs/001-gui/`
**Prerequisites**: plan.md, spec.md, data-model.md, contracts/accumulator.md, research.md

**Tests**: Tests are not explicitly requested in the feature specification, so they are excluded from this task list. If testing is desired, tasks can be added following TDD patterns.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`
- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3, US4)
- Include exact file paths in descriptions

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure

- [X] T001 Initialize Rust project: run `cargo init --name accumulator_gui` in repository root if Cargo.toml doesn't exist
- [X] T002 Configure Cargo.toml with dependencies: egui = "0.27", eframe = "0.27" (with default_fonts feature), chrono = "0.4"
- [X] T003 [P] Create project directory structure: src/domain/, src/state/ subdirectories
- [X] T004 [P] Create module files: src/domain/mod.rs, src/state/mod.rs
- [X] T005 [P] Setup .gitignore for Rust: add target/, Cargo.Lock (if library), .DS_Store, etc.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core domain infrastructure that MUST be complete before ANY user story can be implemented

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [X] T006 [P] Define ValidationError enum in src/domain/error.rs with variants: EmptyInput, InvalidInteger(String), IntegerOutOfRange(String), EntryNotFound(usize)
- [X] T007 [P] Implement Display trait for ValidationError in src/domain/error.rs with Japanese error messages
- [X] T008 [P] Implement std::error::Error trait for ValidationError in src/domain/error.rs
- [X] T009 [P] Define AdditionEntry struct in src/domain/entry.rs with fields: id (usize), value (i64), timestamp (DateTime<Local>)
- [X] T010 [P] Implement AdditionEntry::new(id, value) constructor in src/domain/entry.rs
- [X] T011 [P] Implement AdditionEntry::formatted_timestamp() method in src/domain/entry.rs returning "YYYY-MM-DD HH:MM:SS" format
- [X] T012 [P] Implement AdditionEntry::display() method in src/domain/entry.rs for UI display
- [X] T013 Define Accumulator struct in src/domain/accumulator.rs with fields: entries (Vec<AdditionEntry>), next_id (usize)
- [X] T014 Implement Accumulator::new() constructor in src/domain/accumulator.rs
- [X] T015 Implement Accumulator::add(value: i64) method in src/domain/accumulator.rs with overflow detection using checked_add
- [X] T016 Implement Accumulator::delete(id: usize) method in src/domain/accumulator.rs
- [X] T017 Implement Accumulator::reset() method in src/domain/accumulator.rs
- [X] T018 Implement Accumulator::total() method in src/domain/accumulator.rs (sum of all entry values)
- [X] T019 Implement Accumulator::entries() method in src/domain/accumulator.rs returning &[AdditionEntry]
- [X] T020 Implement Accumulator::entries_descending() method in src/domain/accumulator.rs for reverse chronological display
- [X] T021 Implement Accumulator::has_data() method in src/domain/accumulator.rs
- [X] T022 Update src/domain/mod.rs to export all domain types: pub use entry::AdditionEntry; pub use accumulator::Accumulator; pub use error::ValidationError;
- [X] T023 Define AppState struct in src/state/app_state.rs with fields: accumulator, input_text, error_message, selected_entry_id, show_reset_confirmation
- [X] T024 Implement AppState::new() constructor in src/state/app_state.rs
- [X] T025 Implement AppState::parse_input() private method in src/state/app_state.rs for input validation
- [X] T026 Update src/state/mod.rs to export AppState: pub use app_state::AppState;

**Checkpoint**: Foundation ready - user story implementation can now begin

---

## Phase 3: User Story 1 - 数値の加算と合計値の表示 (Priority: P1) 🎯 MVP

**Goal**: Enable users to input integer values and see the running total updated immediately

**Independent Test**: Enter a number in the input field, click Add button, verify the total displays correctly. This provides the basic value of "add numbers and see results".

### Implementation for User Story 1

- [X] T027 [US1] Implement AppState::add_from_input() method in src/state/app_state.rs that parses input, calls accumulator.add(), clears input on success, sets error_message on failure
- [X] T028 [US1] Create src/app.rs with App struct containing state: AppState field
- [X] T029 [US1] Implement App::new() constructor in src/app.rs initializing AppState
- [X] T030 [US1] Implement eframe::App trait for App in src/app.rs with update() method
- [X] T031 [US1] In App::update(), render CentralPanel with vertical layout in src/app.rs
- [X] T032 [US1] Add heading "数値加算器 (Accumulator)" in src/app.rs
- [X] T033 [US1] Add separator and spacing in src/app.rs
- [X] T034 [US1] Render total display with label "合計: {total}" using larger font in src/app.rs
- [X] T035 [US1] Add horizontal layout for input field and Add button in src/app.rs
- [X] T036 [US1] Implement text input field bound to state.input_text with label "数値を入力:" in src/app.rs
- [X] T037 [US1] Implement "Add" button that calls state.add_from_input() on click in src/app.rs
- [X] T038 [US1] Implement error message display below input (red text if error_message.is_some()) in src/app.rs
- [X] T039 [US1] Create src/main.rs with main() function that runs eframe::run_native with NativeOptions (window size 400x600)
- [X] T040 [US1] Update src/main.rs to import App and set window title to "数値加算器"

**Checkpoint**: At this point, User Story 1 is fully functional - users can add numbers and see the total

---

## Phase 4: User Story 2 - 加算履歴ログの表示 (Priority: P1)

**Goal**: Display timestamped history of all additions in reverse chronological order (newest first)

**Independent Test**: Add multiple numbers, verify the log area displays each entry with timestamp and value in descending order (newest at top)

### Implementation for User Story 2

- [X] T041 [US2] Add separator and "加算履歴:" heading in src/app.rs after the input section
- [X] T042 [US2] Create ScrollArea for log entries in src/app.rs with max height constraint
- [X] T043 [US2] Iterate over state.accumulator.entries_descending() in src/app.rs
- [X] T044 [US2] For each entry, render as label using entry.display() format in src/app.rs
- [X] T045 [US2] Handle empty log case with placeholder text "（履歴なし）" in src/app.rs

**Checkpoint**: At this point, User Stories 1 AND 2 are functional - users can add numbers, see total, and view history

---

## Phase 5: User Story 3 - ログエントリの削除 (Priority: P2)

**Goal**: Allow users to select and delete specific log entries, with automatic total recalculation

**Independent Test**: Add multiple entries, select one from the log, click Delete button, verify entry is removed and total updates correctly

### Implementation for User Story 3

- [X] T046 [US3] Implement AppState::delete_selected() method in src/state/app_state.rs that calls accumulator.delete(), clears selection on success
- [X] T047 [US3] Implement AppState::can_delete() helper method in src/state/app_state.rs that checks if selected_entry_id.is_some()
- [X] T048 [US3] Replace log labels with selectable_label widgets in src/app.rs
- [X] T049 [US3] Track selection: if selectable_label clicked, set state.selected_entry_id = Some(entry.id) in src/app.rs
- [X] T050 [US3] Highlight selected entry (selectable_label automatically handles this) in src/app.rs
- [X] T051 [US3] Add horizontal layout below log area for action buttons in src/app.rs
- [X] T052 [US3] Add "Delete Selected" button in src/app.rs, enabled only when state.can_delete() is true
- [X] T053 [US3] On "Delete Selected" click, call state.delete_selected() and handle errors in src/app.rs

**Checkpoint**: At this point, User Stories 1, 2, AND 3 are functional - full CRUD for entries (Create, Read, Delete)

---

## Phase 6: User Story 4 - 合計値のリセット (Priority: P3)

**Goal**: Provide a reset button that clears all data with confirmation dialog

**Independent Test**: Add some entries, click Reset button, confirm in dialog, verify all data is cleared (total = 0, log empty)

### Implementation for User Story 4

- [X] T054 [US4] Implement AppState::initiate_reset() method in src/state/app_state.rs that checks has_data() and sets show_reset_confirmation
- [X] T055 [US4] Implement AppState::confirm_reset() method in src/state/app_state.rs that calls accumulator.reset() and clears all UI state
- [X] T056 [US4] Implement AppState::cancel_reset() method in src/state/app_state.rs that sets show_reset_confirmation = false
- [X] T057 [US4] Add "Reset All" button in action buttons row in src/app.rs
- [X] T058 [US4] On "Reset All" click, call state.initiate_reset() in src/app.rs
- [X] T059 [US4] Render modal confirmation dialog using egui::Window when state.show_reset_confirmation is true in src/app.rs
- [X] T060 [US4] In modal, display message "すべてのデータをリセットしますか?" in src/app.rs
- [X] T061 [US4] Add "はい" button in modal that calls state.confirm_reset() in src/app.rs
- [X] T062 [US4] Add "いいえ" button in modal that calls state.cancel_reset() in src/app.rs
- [X] T063 [US4] Style modal as non-collapsible, non-resizable, centered in src/app.rs

**Checkpoint**: All user stories are now complete and independently functional

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: Code quality, documentation, and final validation

- [X] T064 [P] Add doc comments (///) to all public types and methods in src/domain/
- [X] T065 [P] Add doc comments (///) to AppState public methods in src/state/app_state.rs
- [X] T066 [P] Add module-level documentation in src/domain/mod.rs, src/state/mod.rs
- [X] T067 Run cargo fmt to format all code
- [X] T068 Run cargo clippy --all-targets and fix all warnings
- [X] T069 [P] Test edge cases manually: empty input, non-integer input, decimal input, negative numbers, very large numbers (overflow)
- [X] T070 [P] Test UI flow: add → view log → delete → reset with confirmation → cancel reset
- [X] T071 Verify performance: add 100+ entries, verify UI remains responsive
- [X] T072 Verify timestamp display format is correct (YYYY-MM-DD HH:MM:SS)
- [X] T073 Final build check: cargo build --release
- [X] T074 Verify executable runs correctly: target/release/accumulator_gui.exe (Windows) or target/release/accumulator_gui (Linux/macOS)

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - **BLOCKS all user stories**
- **User Story 1 (Phase 3)**: Depends on Foundational phase completion
- **User Story 2 (Phase 4)**: Depends on Foundational phase completion (can run in parallel with US1 if multiple developers, but US1 provides base UI structure)
- **User Story 3 (Phase 5)**: Depends on User Story 2 completion (needs log display to select entries)
- **User Story 4 (Phase 6)**: Depends on Foundational phase completion (independent of other user stories)
- **Polish (Phase 7)**: Depends on all desired user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: ✅ Can start after Foundational - No dependencies on other stories
- **User Story 2 (P1)**: ⚠️ Can start after Foundational, but benefits from US1's UI structure
- **User Story 3 (P2)**: ⚠️ Depends on US2 (needs log rendering to make entries selectable)
- **User Story 4 (P3)**: ✅ Independent - can be implemented anytime after Foundational

### Within Each User Story

- Tasks are ordered sequentially within each story
- Tasks marked [P] within Foundational phase can run in parallel
- Domain model tasks (T006-T022) can mostly run in parallel since they're in different files
- UI tasks (T027-T074) are generally sequential as they build on previous UI elements

### Parallel Opportunities

**Foundational Phase (T006-T026):**
- T006, T007, T008 (error.rs) can run in parallel
- T009, T010, T011, T012 (entry.rs) can run in parallel
- T013-T021 (accumulator.rs) are sequential but can run parallel to T006-T012
- T023-T025 (app_state.rs) can run in parallel after accumulator.rs is done
- T022, T026 (mod.rs exports) must be done after their respective modules

**User Story 1 (T027-T040):**
- T027 must complete before UI work
- T028-T040 are mostly sequential (building UI layer by layer)

**Other User Stories:**
- US4 could theoretically start in parallel with US2/US3 since it's independent
- Polish tasks marked [P] can run in parallel

---

## Parallel Example: Foundational Phase

```bash
# Domain model can be built in parallel across files:
Task T006-T008: "Implement ValidationError in src/domain/error.rs"
Task T009-T012: "Implement AdditionEntry in src/domain/entry.rs"
Task T013-T021: "Implement Accumulator in src/domain/accumulator.rs"

# Then sequentially:
Task T022: "Export from src/domain/mod.rs"
Task T023-T025: "Implement AppState in src/state/app_state.rs"
Task T026: "Export from src/state/mod.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1 + User Story 2)

1. Complete Phase 1: Setup (T001-T005)
2. Complete Phase 2: Foundational (T006-T026) - **CRITICAL: blocks all stories**
3. Complete Phase 3: User Story 1 (T027-T040) - Basic add and display
4. Complete Phase 4: User Story 2 (T041-T045) - Add history log
5. **STOP and VALIDATE**: Test adding numbers and viewing history
6. This provides the core functionality: users can track their additions

### Full Feature Set

1. Complete MVP (US1 + US2)
2. Add Phase 5: User Story 3 (T046-T053) - Enable deletion
3. Add Phase 6: User Story 4 (T054-T063) - Enable reset
4. Complete Phase 7: Polish (T064-T074) - Quality and documentation

### Incremental Delivery Strategy

- **Milestone 1**: Setup + Foundational → Foundation ready
- **Milestone 2**: +US1 → Can add numbers and see total (basic calculator!)
- **Milestone 3**: +US2 → Can view addition history (full audit trail!)
- **Milestone 4**: +US3 → Can correct mistakes by deleting entries
- **Milestone 5**: +US4 → Can start fresh with reset
- **Milestone 6**: Polish → Production ready

Each milestone delivers incremental value without breaking previous functionality.

---

## Task Statistics

- **Total Tasks**: 74
- **Setup Phase**: 5 tasks
- **Foundational Phase**: 21 tasks (CRITICAL - blocks all stories)
- **User Story 1**: 14 tasks (MVP core)
- **User Story 2**: 5 tasks (MVP extension)
- **User Story 3**: 8 tasks (P2 feature)
- **User Story 4**: 10 tasks (P3 feature)
- **Polish Phase**: 11 tasks

**Parallel Opportunities**: ~15-20 tasks can run in parallel (mostly in Foundational phase)

**Suggested MVP Scope**: Phase 1 + Phase 2 + Phase 3 + Phase 4 (US1 + US2) = 45 tasks

---

## Notes

- [P] tasks = different files, no dependencies - safe to parallelize
- [Story] label maps each task to its user story for traceability
- Each user story builds on the foundational layer but is independently valuable
- Foundational phase is CRITICAL PATH - must complete before user story work
- No tests included (not requested in spec) - can add later if needed
- Commit after completing each phase or logical group of tasks
- Use checkpoints to validate each story works independently
- Rust conventions: module files (mod.rs) must be updated when adding submodules
