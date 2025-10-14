# Research Document: 数値加算器GUIアプリケーション

**Feature**: 001-gui
**Date**: 2025-10-14
**Purpose**: Document technical research findings and decisions for the accumulator GUI application

## Overview

This document consolidates research findings for implementing a cross-platform GUI accumulator application using Rust and egui. It covers technology selection, best practices, patterns, and implementation approaches.

## Technology Stack Research

### 1. egui Framework

**What is egui?**
- Immediate mode GUI framework for Rust
- Highly portable (native + WASM support)
- Pure Rust, minimal dependencies
- Active development, good documentation

**Key Characteristics:**
- **Immediate Mode**: UI is rebuilt every frame based on current state
- **Retained State**: Application logic manages state, UI reflects it
- **Platform Support**: Windows, Linux, macOS, Web (WASM)
- **Performance**: Efficient for moderate UI complexity (<1000 widgets visible)

**Best Practices:**
1. **State Management**: Keep UI logic separate from business logic
   - Use dedicated state struct
   - Pass state references to rendering functions
   - UI functions should be pure (no side effects except state updates)

2. **Layout Patterns**:
   ```rust
   ui.vertical(|ui| {
       ui.heading("Title");
       ui.horizontal(|ui| {
           ui.label("Input:");
           ui.text_edit_singleline(&mut state.input);
       });
   });
   ```

3. **Input Validation**:
   - Validate on action (button click), not on every keystroke
   - Display errors inline near input field
   - Use `ui.colored_label(Color32::RED, error_msg)` for visibility

4. **Selectable Lists**:
   ```rust
   for item in items {
       let is_selected = state.selected_id == Some(item.id);
       if ui.selectable_label(is_selected, format!("{}", item)).clicked() {
           state.selected_id = Some(item.id);
       }
   }
   ```

5. **Modal Dialogs**:
   ```rust
   if show_modal {
       egui::Window::new("Confirmation")
           .collapsible(false)
           .resizable(false)
           .show(ctx, |ui| {
               ui.label("Are you sure?");
               ui.horizontal(|ui| {
                   if ui.button("Yes").clicked() { /* action */ }
                   if ui.button("No").clicked() { show_modal = false; }
               });
           });
   }
   ```

**Resources:**
- Official docs: https://docs.rs/egui/
- Examples: https://github.com/emilk/egui/tree/master/examples
- Demo: https://www.egui.rs/

### 2. eframe Application Framework

**What is eframe?**
- Official application framework for egui
- Handles window creation, event loop, rendering backend
- Provides native and WASM targets

**Setup Pattern:**
```rust
fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([400.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "App Name",
        options,
        Box::new(|_cc| Box::new(MyApp::default())),
    )
}
```

**Application Trait:**
```rust
impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            // Render UI here
        });
    }
}
```

### 3. chrono for Date/Time

**Usage for Timestamps:**
```rust
use chrono::{DateTime, Local};

// Create timestamp
let now: DateTime<Local> = Local::now();

// Format for display
let formatted = now.format("%Y-%m-%d %H:%M:%S").to_string();
```

**Why chrono?**
- Industry standard for Rust date/time handling
- Supports formatting, parsing, arithmetic
- Timezone-aware (using Local for this project)
- Well-maintained, minimal dependencies

**Alternatives Considered:**
- `time` crate: More modern API, but chrono has wider adoption
- `std::time::SystemTime`: Too low-level, requires manual formatting

## Implementation Patterns

### Pattern 1: Domain-Driven Design (Lightweight)

**Structure:**
```
domain/    - Pure business logic, no UI dependencies
  accumulator.rs
  entry.rs
  error.rs
state/     - Application state, bridges domain and UI
  app_state.rs
app.rs     - UI rendering, delegates to domain
```

**Benefits:**
- Testable domain logic (no UI dependencies)
- Clear separation of concerns
- Easy to extend or replace UI

**Example:**
```rust
// domain/accumulator.rs (pure logic)
impl Accumulator {
    pub fn add(&mut self, value: i64) -> Result<(), ValidationError> {
        let entry = AdditionEntry::new(self.next_id, value);
        self.entries.push(entry);
        self.next_id += 1;
        Ok(())
    }
}

// app.rs (UI rendering)
if ui.button("Add").clicked() {
    match state.accumulator.add(parsed_value) {
        Ok(()) => state.input_text.clear(),
        Err(e) => state.error_message = Some(e.to_string()),
    }
}
```

### Pattern 2: Result-Based Error Handling

**Philosophy:**
- Use `Result<T, E>` for recoverable errors (validation failures)
- Use `panic!` only for programmer errors (unreachable code paths)
- Propagate errors to UI for user feedback

**Custom Error Type:**
```rust
#[derive(Debug, Clone)]
pub enum ValidationError {
    EmptyInput,
    InvalidInteger(String),
    IntegerOutOfRange(String),
    EntryNotFound(usize),
}

impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::EmptyInput => write!(f, "入力が空です"),
            Self::InvalidInteger(s) => write!(f, "無効な整数: {}", s),
            Self::IntegerOutOfRange(s) => write!(f, "範囲外: {}", s),
            Self::EntryNotFound(id) => write!(f, "エントリが見つかりません: {}", id),
        }
    }
}

impl std::error::Error for ValidationError {}
```

### Pattern 3: State Ownership and Updates

**Single Source of Truth:**
```rust
pub struct AppState {
    pub accumulator: Accumulator,
    pub input_text: String,
    pub error_message: Option<String>,
    pub selected_entry_id: Option<usize>,
    pub show_reset_confirmation: bool,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            accumulator: Accumulator::new(),
            input_text: String::new(),
            error_message: None,
            selected_entry_id: None,
            show_reset_confirmation: false,
        }
    }
}
```

**Rationale:**
- All mutable state in one place
- Clear ownership (App owns AppState)
- Easy to serialize/deserialize if persistence added later

## Performance Considerations

### Vec Performance for Log Entries

**Research Findings:**
- Rust's `Vec` is highly optimized
- Linear scan for 1000 entries: ~microseconds on modern CPUs
- No need for HashMap unless >10k entries
- Deletion: O(n) but n is small (<1000), acceptable

**Benchmarking Approach (if needed):**
```rust
use std::time::Instant;

let start = Instant::now();
// operation
let duration = start.elapsed();
println!("Time: {:?}", duration);
```

### egui Rendering Performance

**Best Practices:**
- Minimize widget count per frame (<1000 visible widgets)
- Use `ScrollArea` for long lists (virtualization not needed for <1000 items)
- Avoid expensive computations in `update()` - cache results

**Expected Performance:**
- 1000 log entries: <5ms to render (well under 16ms for 60fps)
- Input validation: <1ms (simple string parsing)
- Total recalculation: O(n) sum, <1ms for 1000 entries

## Cross-Platform Build

### Windows (Primary Target)

**Build Command:**
```bash
cargo build --release
```

**Output:**
- `target/release/accumulator_gui.exe`
- Single executable, no external dependencies
- Requires Visual C++ Redistributable (typically pre-installed)

### Linux

**Build Command:**
```bash
cargo build --release
```

**Dependencies (runtime):**
- X11 or Wayland display server
- OpenGL or Vulkan drivers

**Package Installation (Ubuntu/Debian):**
```bash
sudo apt-get install libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
```

### macOS

**Build Command:**
```bash
cargo build --release
```

**Output:**
- `target/release/accumulator_gui`
- Native Cocoa backend, no external dependencies

### WASM (Bonus)

**Build Command:**
```bash
trunk build --release
```

**Requirements:**
- `trunk` tool: `cargo install trunk`
- `wasm32-unknown-unknown` target: `rustup target add wasm32-unknown-unknown`

**Note:** WASM support available via eframe, but not primary focus

## Integer Handling Research

### Type Selection: i64

**Range:**
- Min: -9,223,372,036,854,775,808
- Max: 9,223,372,036,854,775,807

**Overflow Handling:**
```rust
fn add(&mut self, value: i64) -> Result<(), ValidationError> {
    // Check for overflow before adding
    if let Some(new_total) = self.total().checked_add(value) {
        // Safe to add
        let entry = AdditionEntry::new(self.next_id, value);
        self.entries.push(entry);
        self.next_id += 1;
        Ok(())
    } else {
        Err(ValidationError::IntegerOutOfRange(
            format!("Adding {} would cause overflow", value)
        ))
    }
}
```

**String Parsing:**
```rust
fn parse_input(input: &str) -> Result<i64, ValidationError> {
    if input.trim().is_empty() {
        return Err(ValidationError::EmptyInput);
    }

    input.trim().parse::<i64>().map_err(|e| {
        if input.contains('.') {
            ValidationError::InvalidInteger("小数は許可されていません".to_string())
        } else {
            ValidationError::InvalidInteger(e.to_string())
        }
    })
}
```

## Testing Strategy Research

### Unit Testing Pattern

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_entry() {
        let mut acc = Accumulator::new();
        assert_eq!(acc.total(), 0);

        acc.add(10).unwrap();
        assert_eq!(acc.total(), 10);
        assert_eq!(acc.entries().len(), 1);
    }

    #[test]
    fn test_delete_entry() {
        let mut acc = Accumulator::new();
        acc.add(10).unwrap();
        let id = acc.entries()[0].id;

        acc.delete(id).unwrap();
        assert_eq!(acc.total(), 0);
        assert_eq!(acc.entries().len(), 0);
    }

    #[test]
    fn test_overflow_detection() {
        let mut acc = Accumulator::new();
        acc.add(i64::MAX).unwrap();
        assert!(acc.add(1).is_err()); // Should detect overflow
    }
}
```

### Integration Testing Pattern

```rust
// tests/integration/accumulator_tests.rs
#[test]
fn test_full_workflow() {
    let mut state = AppState::new();

    // Add entries
    state.accumulator.add(10).unwrap();
    state.accumulator.add(5).unwrap();
    assert_eq!(state.accumulator.total(), 15);

    // Delete entry
    let id = state.accumulator.entries()[0].id;
    state.accumulator.delete(id).unwrap();
    assert_eq!(state.accumulator.total(), 5);

    // Reset
    state.accumulator.reset();
    assert_eq!(state.accumulator.total(), 0);
    assert_eq!(state.accumulator.entries().len(), 0);
}
```

## Dependency Justification

### egui (v0.27+)

**Purpose:** GUI rendering framework
**Justification:**
- Specified by user requirement
- Mature, well-documented
- Pure Rust, minimal dependencies
- Cross-platform support

**Alternatives:** None (user requirement)

### eframe (v0.27+)

**Purpose:** Application framework for egui
**Justification:**
- Official companion to egui
- Handles window/event loop boilerplate
- Provides native and WASM backends
- Minimal additional dependencies beyond egui

**Alternatives:** Manual windowing (winit, etc.) - more complex, unnecessary

### chrono (v0.4)

**Purpose:** Date/time handling for timestamps
**Justification:**
- Industry standard for Rust
- Required for FR-004 (timestamp recording)
- Supports formatting for display (NFR-007)
- Well-maintained, stable API

**Alternatives:**
- `time` crate: Newer but less ecosystem support
- Manual `std::time` handling: Too low-level, requires significant boilerplate

## Summary of Key Decisions

1. **Architecture**: Domain-driven design with clear separation (domain/state/ui)
2. **Integer Type**: i64 with overflow detection using checked arithmetic
3. **Timestamp Format**: `YYYY-MM-DD HH:MM:SS` via chrono
4. **Entry ID**: Monotonic usize counter
5. **State Management**: Single AppState struct owned by App
6. **Modal Dialogs**: egui::Window with conditional rendering
7. **List Selection**: egui::selectable_label with tracked selected_id
8. **Error Display**: Inline colored_label below input field
9. **Negative Numbers**: Allowed (treated as subtraction)
10. **Log Entry Limit**: None (Vec performs well for expected scale)

## References

- egui documentation: https://docs.rs/egui/
- eframe documentation: https://docs.rs/eframe/
- chrono documentation: https://docs.rs/chrono/
- Rust API Guidelines: https://rust-lang.github.io/api-guidelines/
- egui demo source: https://github.com/emilk/egui/tree/master/examples
