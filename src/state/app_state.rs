use crate::domain::{Accumulator, ValidationError};

/// Application-level state that bridges the domain model with the UI layer
#[derive(Debug)]
pub struct AppState {
    /// The core domain model
    pub accumulator: Accumulator,
    /// Current text in the input field
    pub input_text: String,
    /// Validation error to display (if any)
    pub error_message: Option<String>,
    /// ID of currently selected log entry (if any)
    pub selected_entry_id: Option<usize>,
    /// Whether the reset confirmation dialog is visible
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
        let id = self
            .selected_entry_id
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

    /// Checks if the delete button should be enabled
    pub fn can_delete(&self) -> bool {
        self.selected_entry_id.is_some()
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
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
