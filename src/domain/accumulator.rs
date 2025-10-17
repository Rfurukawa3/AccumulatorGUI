use super::{AdditionEntry, ValidationError};

/// Core domain model that manages the collection of addition entries
#[derive(Debug, Clone)]
pub struct Accumulator {
    /// Ordered list of all addition entries (insertion order)
    entries: Vec<AdditionEntry>,
    /// Counter for generating unique entry IDs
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
    /// # Arguments
    /// * `value` - The integer value to add
    ///
    /// # Returns
    /// * `Ok(())` - Entry was successfully added
    /// * `Err(ValidationError::IntegerOutOfRange)` - Adding this value would cause overflow
    ///
    /// # Examples
    /// ```
    /// let mut acc = Accumulator::new();
    /// acc.add(42)?;
    /// assert_eq!(acc.total(), 42);
    /// ```
    pub fn add(&mut self, value: i64) -> Result<(), ValidationError> {
        // Check for overflow
        self.total().checked_add(value).ok_or_else(|| {
            ValidationError::IntegerOutOfRange(format!("Adding {} would cause overflow", value))
        })?;

        let entry = AdditionEntry::new(self.next_id, value);
        self.entries.push(entry);
        self.next_id += 1;
        Ok(())
    }

    /// Deletes the entry with the specified ID
    ///
    /// # Arguments
    /// * `id` - The unique ID of the entry to delete
    ///
    /// # Returns
    /// * `Ok(())` - Entry was successfully deleted
    /// * `Err(ValidationError::EntryNotFound)` - No entry with the given ID exists
    pub fn delete(&mut self, id: usize) -> Result<(), ValidationError> {
        let index = self
            .entries
            .iter()
            .position(|e| e.id == id)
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
