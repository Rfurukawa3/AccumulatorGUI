# API Contract: AccumulatorOps Trait

**Feature**: 001-gui
**Date**: 2025-10-14
**Purpose**: Define the contract for accumulator operations

## Overview

This document specifies the trait contract for accumulator operations. Any type implementing this trait must adhere to the behavioral contracts and invariants defined here.

## Trait Definition

```rust
use super::{AdditionEntry, ValidationError};

/// Trait defining the core operations for an accumulator that tracks addition entries
pub trait AccumulatorOps {
    /// Adds a new entry with the given value to the accumulator
    ///
    /// # Arguments
    /// * `value` - The integer value to add
    ///
    /// # Returns
    /// * `Ok(())` - Entry was successfully added
    /// * `Err(ValidationError::IntegerOutOfRange)` - Adding this value would cause overflow
    ///
    /// # Postconditions
    /// * A new entry is appended to the entries list
    /// * The entry has a unique ID greater than all existing IDs
    /// * The entry's timestamp reflects the current time
    /// * `total()` increases by `value`
    ///
    /// # Examples
    /// ```
    /// let mut acc = Accumulator::new();
    /// acc.add(42)?;
    /// assert_eq!(acc.total(), 42);
    /// ```
    fn add(&mut self, value: i64) -> Result<(), ValidationError>;

    /// Deletes the entry with the specified ID
    ///
    /// # Arguments
    /// * `id` - The unique ID of the entry to delete
    ///
    /// # Returns
    /// * `Ok(())` - Entry was successfully deleted
    /// * `Err(ValidationError::EntryNotFound)` - No entry with the given ID exists
    ///
    /// # Postconditions
    /// * The entry with the specified ID is removed from the entries list
    /// * `total()` decreases by the deleted entry's value
    /// * All other entries remain unchanged
    /// * Entry order is preserved
    ///
    /// # Examples
    /// ```
    /// let mut acc = Accumulator::new();
    /// acc.add(10)?;
    /// let id = acc.entries()[0].id;
    /// acc.delete(id)?;
    /// assert_eq!(acc.total(), 0);
    /// ```
    fn delete(&mut self, id: usize) -> Result<(), ValidationError>;

    /// Resets the accumulator to its initial state
    ///
    /// # Postconditions
    /// * All entries are removed (entries list is empty)
    /// * `total()` returns 0
    /// * The next entry added will have ID 0
    ///
    /// # Examples
    /// ```
    /// let mut acc = Accumulator::new();
    /// acc.add(10)?;
    /// acc.add(20)?;
    /// acc.reset();
    /// assert_eq!(acc.total(), 0);
    /// assert_eq!(acc.entries().len(), 0);
    /// ```
    fn reset(&mut self);

    /// Calculates the current total (sum of all entry values)
    ///
    /// # Returns
    /// The sum of all entry values. Returns 0 if no entries exist.
    ///
    /// # Invariant
    /// `total()` MUST always equal `entries().iter().map(|e| e.value).sum::<i64>()`
    ///
    /// # Examples
    /// ```
    /// let mut acc = Accumulator::new();
    /// acc.add(10)?;
    /// acc.add(5)?;
    /// assert_eq!(acc.total(), 15);
    /// ```
    fn total(&self) -> i64;

    /// Returns a reference to all entries in insertion order
    ///
    /// # Returns
    /// A slice containing all entries, ordered by ascending ID
    ///
    /// # Invariants
    /// * Entries are ordered by ID (ascending)
    /// * All IDs are unique
    /// * IDs are monotonically increasing
    ///
    /// # Examples
    /// ```
    /// let mut acc = Accumulator::new();
    /// acc.add(10)?;
    /// acc.add(5)?;
    /// assert_eq!(acc.entries().len(), 2);
    /// ```
    fn entries(&self) -> &[AdditionEntry];
}
```

## Contract Specifications

### add() Contract

**Preconditions:**
- None (any i64 value is acceptable as input)

**Postconditions:**
- If successful:
  - A new `AdditionEntry` is created with:
    - `id` = current `next_id` value
    - `value` = the provided value
    - `timestamp` = current local time
  - The entry is appended to the entries list
  - `next_id` is incremented by 1
  - `total()` returns previous_total + value

- If overflow detected:
  - Returns `Err(ValidationError::IntegerOutOfRange)`
  - No entry is added
  - State remains unchanged

**Invariants Maintained:**
- Total consistency: `total() == entries().iter().map(|e| e.value).sum()`
- ID uniqueness: All entry IDs remain unique
- ID monotonicity: New entry's ID is greater than all existing IDs

**Error Conditions:**
- `IntegerOutOfRange`: When `checked_add(total(), value)` returns None

**Performance:**
- O(n) time complexity (due to total calculation for overflow check)
- O(1) amortized append to Vec

---

### delete() Contract

**Preconditions:**
- `id` must be a valid usize value

**Postconditions:**
- If successful:
  - The entry with matching ID is removed from the list
  - `total()` returns previous_total - deleted_entry.value
  - All other entries remain unchanged
  - Entry order is preserved

- If ID not found:
  - Returns `Err(ValidationError::EntryNotFound(id))`
  - State remains unchanged

**Invariants Maintained:**
- Total consistency: `total() == entries().iter().map(|e| e.value).sum()`
- ID uniqueness: Remains true (removing one entry doesn't affect others)
- Entry order: Relative order of remaining entries is unchanged

**Error Conditions:**
- `EntryNotFound(id)`: When no entry with the specified ID exists

**Performance:**
- O(n) time complexity (linear search + Vec::remove)
- Acceptable for expected scale (<1000 entries)

---

### reset() Contract

**Preconditions:**
- None

**Postconditions:**
- All entries are removed (entries list is empty)
- `total()` returns 0
- `next_id` is reset to 0
- The accumulator is equivalent to a newly created instance

**Invariants Maintained:**
- Total consistency: `total() == 0 == entries().iter().map(|e| e.value).sum()`
- ID uniqueness: Vacuously true (no entries)

**Error Conditions:**
- None (reset always succeeds)

**Performance:**
- O(1) time complexity (Vec::clear is very fast)

---

### total() Contract

**Preconditions:**
- None

**Postconditions:**
- Returns the sum of all entry values
- Does not modify state (pure function)

**Invariants:**
- **MUST ALWAYS HOLD**: `total() == entries().iter().map(|e| e.value).sum::<i64>()`
- This is a derived value, not stored state

**Error Conditions:**
- None (never fails)

**Performance:**
- O(n) time complexity (iterates all entries)
- For expected scale (<1000 entries), this is <1ms

---

### entries() Contract

**Preconditions:**
- None

**Postconditions:**
- Returns an immutable reference to all entries
- Does not modify state (pure function)
- Entries are in insertion order (ascending by ID)

**Invariants:**
- **ID Uniqueness**: No two entries have the same ID
- **ID Monotonicity**: For any i < j, entries[i].id < entries[j].id
- **Immutability**: The returned slice cannot be used to modify entries

**Error Conditions:**
- None (never fails)

**Performance:**
- O(1) time complexity (returns reference, no allocation)

---

## Extended Behaviors (Implementation-Specific)

While not part of the trait contract, implementations MAY provide additional methods:

### entries_descending() -> Vec<&AdditionEntry>

**Purpose:** Returns entries in reverse chronological order (newest first) for display

**Contract:**
- Returns a Vec of references to entries
- Order is reversed from entries()
- Does not modify state

**Usage:**
```rust
for entry in acc.entries_descending() {
    println!("{}", entry.display());
}
// Output: newest entry first, oldest entry last
```

### has_data() -> bool

**Purpose:** Checks if the accumulator has any entries

**Contract:**
- Returns true if entries().len() > 0
- Returns false otherwise
- Equivalent to !entries().is_empty()

**Usage:**
```rust
if acc.has_data() {
    // Show reset confirmation
}
```

---

## Implementation Requirements

Any type implementing `AccumulatorOps` MUST:

1. **Maintain Invariants:**
   - Total consistency at all times
   - ID uniqueness for all entries
   - ID monotonicity (ascending order)

2. **Handle Errors:**
   - Detect integer overflow before it occurs (use checked arithmetic)
   - Return appropriate ValidationError variants
   - Leave state unchanged on error

3. **Preserve Order:**
   - Entries MUST remain in insertion order
   - Deletion MUST NOT reorder remaining entries

4. **Thread Safety (Optional):**
   - If used in multi-threaded context, ensure proper synchronization
   - For this application (single-threaded GUI), not required

5. **Testing:**
   - Provide unit tests verifying all contract conditions
   - Test all error paths
   - Verify invariants after every operation

---

## Usage Example

```rust
use accumulator_gui::domain::{Accumulator, AccumulatorOps, ValidationError};

fn example_usage() -> Result<(), ValidationError> {
    let mut acc = Accumulator::new();

    // Add entries
    acc.add(10)?;
    acc.add(5)?;
    acc.add(-3)?;
    assert_eq!(acc.total(), 12);
    assert_eq!(acc.entries().len(), 3);

    // Delete an entry
    let first_id = acc.entries()[0].id;
    acc.delete(first_id)?;
    assert_eq!(acc.total(), 2);
    assert_eq!(acc.entries().len(), 2);

    // Verify total consistency
    let expected: i64 = acc.entries().iter().map(|e| e.value).sum();
    assert_eq!(acc.total(), expected);

    // Reset
    acc.reset();
    assert_eq!(acc.total(), 0);
    assert_eq!(acc.entries().len(), 0);

    Ok(())
}
```

---

## Testing Contract Compliance

```rust
#[cfg(test)]
mod contract_tests {
    use super::*;

    #[test]
    fn test_add_maintains_total_consistency() {
        let mut acc = Accumulator::new();
        acc.add(10).unwrap();
        acc.add(5).unwrap();

        let expected: i64 = acc.entries().iter().map(|e| e.value).sum();
        assert_eq!(acc.total(), expected);
    }

    #[test]
    fn test_delete_maintains_total_consistency() {
        let mut acc = Accumulator::new();
        acc.add(10).unwrap();
        acc.add(5).unwrap();

        let id = acc.entries()[0].id;
        acc.delete(id).unwrap();

        let expected: i64 = acc.entries().iter().map(|e| e.value).sum();
        assert_eq!(acc.total(), expected);
    }

    #[test]
    fn test_id_uniqueness() {
        let mut acc = Accumulator::new();
        acc.add(1).unwrap();
        acc.add(2).unwrap();
        acc.add(3).unwrap();

        let ids: Vec<_> = acc.entries().iter().map(|e| e.id).collect();
        let unique_ids: std::collections::HashSet<_> = ids.iter().collect();
        assert_eq!(ids.len(), unique_ids.len());
    }

    #[test]
    fn test_id_monotonicity() {
        let mut acc = Accumulator::new();
        acc.add(1).unwrap();
        acc.add(2).unwrap();
        acc.add(3).unwrap();

        for window in acc.entries().windows(2) {
            assert!(window[0].id < window[1].id);
        }
    }

    #[test]
    fn test_overflow_detection() {
        let mut acc = Accumulator::new();
        acc.add(i64::MAX).unwrap();

        let result = acc.add(1);
        assert!(result.is_err());
        assert!(matches!(result, Err(ValidationError::IntegerOutOfRange(_))));

        // State should be unchanged
        assert_eq!(acc.total(), i64::MAX);
        assert_eq!(acc.entries().len(), 1);
    }

    #[test]
    fn test_delete_nonexistent_id() {
        let mut acc = Accumulator::new();
        acc.add(10).unwrap();

        let result = acc.delete(999);
        assert!(result.is_err());
        assert!(matches!(result, Err(ValidationError::EntryNotFound(999))));

        // State should be unchanged
        assert_eq!(acc.total(), 10);
        assert_eq!(acc.entries().len(), 1);
    }

    #[test]
    fn test_reset_postconditions() {
        let mut acc = Accumulator::new();
        acc.add(10).unwrap();
        acc.add(5).unwrap();

        acc.reset();

        assert_eq!(acc.total(), 0);
        assert_eq!(acc.entries().len(), 0);

        // Next entry should have ID 0
        acc.add(1).unwrap();
        assert_eq!(acc.entries()[0].id, 0);
    }
}
```

---

## Summary

This contract defines:
- **Clear behavior**: Each operation's preconditions, postconditions, and error conditions
- **Strong invariants**: Total consistency, ID uniqueness, ID monotonicity
- **Error handling**: Specific error types for each failure mode
- **Performance expectations**: Time complexity for each operation
- **Testability**: Comprehensive test coverage for contract compliance

Implementations MUST adhere to these contracts to ensure correctness and interoperability.
