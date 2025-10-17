use std::fmt;

/// Validation and operational errors for accumulator operations
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    /// Input string is empty or whitespace-only
    EmptyInput,
    /// Input cannot be parsed as an integer
    InvalidInteger(String),
    /// Operation would cause integer overflow/underflow
    IntegerOutOfRange(String),
    /// Requested entry ID does not exist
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
