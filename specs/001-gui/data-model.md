# Data Model: 数値加算器GUIアプリケーション

**Feature**: 001-gui
**Date**: 2025-10-14
**Purpose**: Define the core data structures and their relationships

## Overview

This document defines the data model for the accumulator GUI application. The model follows domain-driven design principles with clear separation between domain entities, application state, and UI concerns.

## Core Entities

### 1. AdditionEntry

**Purpose:** Represents a single addition operation recorded in the history log.

**Fields:**
- `id: usize` - Unique identifier for this entry (assigned sequentially)
- `value: i64` - The integer value that was added
- `timestamp: DateTime<Local>` - When this entry was created (local timezone)

**Invariants:**
- `id` is unique within the accumulator's lifetime
- `id` values are monotonically increasing
- `timestamp` is immutable after creation

**Rust Definition:**
```rust
use chrono::{DateTime, Local};

#[derive(Debug, Clone)]
pub struct AdditionEntry {
    pub id: usize,
    pub value: i64,
    pub timestamp: DateTime<Local>,
}

impl AdditionEntry {
    /// Creates a new addition entry with the current timestamp
    pub fn new(id: usize, value: i64) -> Self {
        Self {
            id,
            value,
            timestamp: Local::now(),
        }
    }

    /// Formats the timestamp for display: "YYYY-MM-DD HH:MM:SS"
    pub fn formatted_timestamp(&self) -> String {
        self.timestamp.format("%Y-%m-%d %H:%M:%S").to_string()
    }

    /// Formats the entry for display: "2025-10-14 10:23:45  +15"
    pub fn display(&self) -> String {
        format!("{}  {:+}", self.formatted_timestamp(), self.value)
    }
}
```

**Usage Example:**
```rust
let entry = AdditionEntry::new(0, 42);
println!("{}", entry.display());
// Output: "2025-10-14 10:23:45  +42"
```

---

### 2. Accumulator

**Purpose:** Core domain model that manages the collection of addition entries and provides operations to manipulate them.

**Fields:**
- `entries: Vec<AdditionEntry>` - Ordered list of all addition entries (insertion order)
- `next_id: usize` - Counter for generating unique entry IDs

**Invariants:**
- `entries` is always sorted by ID (implicitly, due to sequential insertion)
- `next_id` is always greater than any existing entry ID
- Total is always the sum of all entry values (derived, not stored)

**Operations:**
- `add(value: i64)` - Add a new entry with the given value
- `delete(id: usize)` - Remove the entry with the specified ID
- `reset()` - Clear all entries and reset ID counter
- `total()` - Calculate the sum of all entry values
- `entries()` - Get a reference to all entries

**Rust Definition:**
```rust
use super::{AdditionEntry, ValidationError};

#[derive(Debug, Clone)]
pub struct Accumulator {
    entries: Vec<AdditionEntry>,
    next_id: usize,
}

impl Accumulator {
    /// Creates a new empty accumulator
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            next_id: 0,
        }
    }

    /// Adds a new entry with the given value
    ///
    /// # Errors
    /// Returns `ValidationError::IntegerOutOfRange` if adding the value would cause overflow
    pub fn add(&mut self, value: i64) -> Result<(), ValidationError> {
        // Check for overflow
        self.total().checked_add(value)
            .ok_or_else(|| ValidationError::IntegerOutOfRange(
                format!("Adding {} would cause overflow", value)
            ))?;

        let entry = AdditionEntry::new(self.next_id, value);
        self.entries.push(entry);
        self.next_id += 1;
        Ok(())
    }

    /// Deletes the entry with the specified ID
    ///
    /// # Errors
    /// Returns `ValidationError::EntryNotFound` if no entry with the given ID exists
    pub fn delete(&mut self, id: usize) -> Result<(), ValidationError> {
        let index = self.entries.iter().position(|e| e.id == id)
            .ok_or(ValidationError::EntryNotFound(id))?;

        self.entries.remove(index);
        Ok(())
    }

    /// Clears all entries and resets the ID counter
    pub fn reset(&mut self) {
        self.entries.clear();
        self.next_id = 0;
    }

    /// Calculates the current total (sum of all entry values)
    pub fn total(&self) -> i64 {
        self.entries.iter().map(|e| e.value).sum()
    }

    /// Returns a reference to all entries (in insertion order)
    pub fn entries(&self) -> &[AdditionEntry] {
        &self.entries
    }

    /// Returns entries in reverse chronological order (newest first)
    ///
    /// This creates a temporary Vec for display purposes without modifying the underlying storage
    pub fn entries_descending(&self) -> Vec<&AdditionEntry> {
        self.entries.iter().rev().collect()
    }

    /// Checks if the accumulator has any entries
    pub fn has_data(&self) -> bool {
        !self.entries.is_empty()
    }
}

impl Default for Accumulator {
    fn default() -> Self {
        Self::new()
    }
}
```

**Usage Example:**
```rust
let mut acc = Accumulator::new();

acc.add(10)?;
acc.add(5)?;
assert_eq!(acc.total(), 15);

let first_id = acc.entries()[0].id;
acc.delete(first_id)?;
assert_eq!(acc.total(), 5);

acc.reset();
assert_eq!(acc.total(), 0);
```

---

### 3. ValidationError

**Purpose:** Represents validation and operational errors that can occur during accumulator operations.

**Variants:**
- `EmptyInput` - Input string is empty or whitespace-only
- `InvalidInteger(String)` - Input cannot be parsed as an integer
- `IntegerOutOfRange(String)` - Operation would cause integer overflow/underflow
- `EntryNotFound(usize)` - Requested entry ID does not exist

**Rust Definition:**
```rust
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    EmptyInput,
    InvalidInteger(String),
    IntegerOutOfRange(String),
    EntryNotFound(usize),
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::EmptyInput => write!(f, "入力が空です"),
            Self::InvalidInteger(msg) => {
                if msg.contains('.') || msg.contains("decimal") {
                    write!(f, "整数のみを入力してください（小数は不可）")
                } else {
                    write!(f, "無効な整数: {}", msg)
                }
            }
            Self::IntegerOutOfRange(msg) => write!(f, "数値が範囲外です: {}", msg),
            Self::EntryNotFound(id) => write!(f, "エントリが見つかりません: ID {}", id),
        }
    }
}

impl std::error::Error for ValidationError {}
```

**Usage Example:**
```rust
fn parse_input(input: &str) -> Result<i64, ValidationError> {
    if input.trim().is_empty() {
        return Err(ValidationError::EmptyInput);
    }

    input.trim().parse::<i64>().map_err(|e| {
        ValidationError::InvalidInteger(e.to_string())
    })
}
```

---

### 4. AppState

**Purpose:** Application-level state that bridges the domain model (Accumulator) with the UI layer. Contains both domain state and UI-specific state.

**Fields:**
- `accumulator: Accumulator` - The core domain model
- `input_text: String` - Current text in the input field
- `error_message: Option<String>` - Validation error to display (if any)
- `selected_entry_id: Option<usize>` - ID of currently selected log entry (if any)
- `show_reset_confirmation: bool` - Whether the reset confirmation dialog is visible

**Invariants:**
- `selected_entry_id` is None or refers to an existing entry ID
- `error_message` is cleared when a valid operation succeeds
- `show_reset_confirmation` is only true when user initiates reset

**Rust Definition:**
```rust
use super::domain::{Accumulator, ValidationError};

#[derive(Debug)]
pub struct AppState {
    pub accumulator: Accumulator,
    pub input_text: String,
    pub error_message: Option<String>,
    pub selected_entry_id: Option<usize>,
    pub show_reset_confirmation: bool,
}

impl AppState {
    /// Creates a new application state with default values
    pub fn new() -> Self {
        Self {
            accumulator: Accumulator::new(),
            input_text: String::new(),
            error_message: None,
            selected_entry_id: None,
            show_reset_confirmation: false,
        }
    }

    /// Attempts to add the current input value to the accumulator
    ///
    /// On success: clears input and error message
    /// On failure: sets error message and preserves input
    pub fn add_from_input(&mut self) -> Result<(), ValidationError> {
        let value = self.parse_input()?;
        self.accumulator.add(value)?;

        // Success: clear input and error
        self.input_text.clear();
        self.error_message = None;
        Ok(())
    }

    /// Attempts to delete the currently selected entry
    ///
    /// On success: clears selection and error message
    /// On failure: sets error message
    pub fn delete_selected(&mut self) -> Result<(), ValidationError> {
        let id = self.selected_entry_id
            .ok_or(ValidationError::EntryNotFound(0))?; // No entry selected

        self.accumulator.delete(id)?;

        // Success: clear selection and error
        self.selected_entry_id = None;
        self.error_message = None;
        Ok(())
    }

    /// Initiates the reset flow (shows confirmation if data exists)
    pub fn initiate_reset(&mut self) {
        if self.accumulator.has_data() {
            self.show_reset_confirmation = true;
        } else {
            // No data, reset directly
            self.confirm_reset();
        }
    }

    /// Confirms and executes the reset operation
    pub fn confirm_reset(&mut self) {
        self.accumulator.reset();
        self.input_text.clear();
        self.error_message = None;
        self.selected_entry_id = None;
        self.show_reset_confirmation = false;
    }

    /// Cancels the reset operation
    pub fn cancel_reset(&mut self) {
        self.show_reset_confirmation = false;
    }

    /// Parses the current input text as an i64
    fn parse_input(&self) -> Result<i64, ValidationError> {
        if self.input_text.trim().is_empty() {
            return Err(ValidationError::EmptyInput);
        }

        self.input_text.trim().parse::<i64>().map_err(|e| {
            if self.input_text.contains('.') {
                ValidationError::InvalidInteger("小数は許可されていません".to_string())
            } else {
                ValidationError::InvalidInteger(e.to_string())
            }
        })
    }

    /// Checks if the delete button should be enabled
    pub fn can_delete(&self) -> bool {
        self.selected_entry_id.is_some()
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
```

**Usage Example:**
```rust
let mut state = AppState::new();

// Add entry
state.input_text = "42".to_string();
state.add_from_input()?;

// Select and delete entry
state.selected_entry_id = Some(0);
state.delete_selected()?;

// Reset with confirmation
state.initiate_reset();
assert!(state.show_reset_confirmation);
state.confirm_reset();
```

---

## Entity Relationships

```
┌─────────────┐
│  AppState   │ (Application Layer)
├─────────────┤
│ accumulator │───┐
│ input_text  │   │
│ error_msg   │   │
│ selected_id │   │
│ show_modal  │   │
└─────────────┘   │
                  │ owns
                  ▼
            ┌─────────────┐
            │ Accumulator │ (Domain Layer)
            ├─────────────┤
            │ entries     │───┐
            │ next_id     │   │
            └─────────────┘   │
                              │ contains
                              ▼
                        ┌────────────────┐
                        │ AdditionEntry  │ (Domain Layer)
                        ├────────────────┤
                        │ id             │
                        │ value          │
                        │ timestamp      │
                        └────────────────┘

Error Handling:
┌─────────────────┐
│ValidationError  │ (Domain Layer)
├─────────────────┤
│ EmptyInput      │
│ InvalidInteger  │
│ IntegerOutOfRange│
│ EntryNotFound   │
└─────────────────┘
        ▲
        │ returned by
        │
    Domain operations
```

## State Transitions

### Add Entry Flow
```
[User Input] → parse_input() → add() → [Success/Error]
                                │
                                ├─ Success → clear input, clear error
                                └─ Error → set error message
```

### Delete Entry Flow
```
[Entry Selection] → selected_entry_id = Some(id)
                                │
                                ▼
                         [Delete Button]
                                │
                                ▼
                           delete(id)
                                │
                                ├─ Success → clear selection, clear error
                                └─ Error → set error message
```

### Reset Flow
```
[Reset Button] → has_data()?
                      │
                      ├─ Yes → show_reset_confirmation = true
                      │         │
                      │         ├─ [Confirm] → reset(), clear all state
                      │         └─ [Cancel] → show_reset_confirmation = false
                      │
                      └─ No → reset(), clear all state (no confirmation)
```

## Invariant Rules

1. **Total Consistency**: `accumulator.total()` MUST always equal `accumulator.entries().iter().map(|e| e.value).sum()`

2. **ID Uniqueness**: No two `AdditionEntry` instances may have the same `id` within a single `Accumulator` instance

3. **ID Monotonicity**: For any two entries A and B, if A was added before B, then `A.id < B.id`

4. **Selection Validity**: If `selected_entry_id` is `Some(id)`, then an entry with that ID MUST exist in `accumulator.entries` OR the next operation MUST handle the error gracefully

5. **Error Display**: After any operation that returns `Err(e)`, `error_message` SHOULD be set to `Some(e.to_string())`

6. **Modal Exclusivity**: When `show_reset_confirmation` is true, no other operations (add/delete) should be processed until the modal is dismissed

## Testing Invariants

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_total_consistency() {
        let mut acc = Accumulator::new();
        acc.add(10).unwrap();
        acc.add(5).unwrap();
        acc.add(-3).unwrap();

        let expected: i64 = acc.entries().iter().map(|e| e.value).sum();
        assert_eq!(acc.total(), expected);
    }

    #[test]
    fn test_id_uniqueness() {
        let mut acc = Accumulator::new();
        acc.add(1).unwrap();
        acc.add(2).unwrap();
        acc.add(3).unwrap();

        let ids: Vec<usize> = acc.entries().iter().map(|e| e.id).collect();
        let unique_ids: std::collections::HashSet<_> = ids.iter().collect();

        assert_eq!(ids.len(), unique_ids.len(), "All IDs must be unique");
    }

    #[test]
    fn test_id_monotonicity() {
        let mut acc = Accumulator::new();
        acc.add(1).unwrap();
        acc.add(2).unwrap();
        acc.add(3).unwrap();

        for window in acc.entries().windows(2) {
            assert!(window[0].id < window[1].id, "IDs must be monotonically increasing");
        }
    }
}
```

## Summary

This data model provides:
- **Clear separation**: Domain (Accumulator, AdditionEntry), Application (AppState), Errors (ValidationError)
- **Type safety**: Rust's type system enforces many invariants at compile time
- **Testability**: Pure domain logic with no UI dependencies
- **Extensibility**: Trait-based design allows future extensions (persistence, undo/redo, etc.)
- **Simplicity**: Minimal dependencies, straightforward relationships
