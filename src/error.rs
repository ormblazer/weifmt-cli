//! Error type shared by the parser, the formatter and the CSV exporter.

use std::fmt;

/// Every failure mode the tool can report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WeiError {
    /// The input string had no characters at all.
    EmptyInput,
    /// A character other than an ASCII digit appeared in a wei amount.
    InvalidDigit { position: usize, found: char },
    /// Negative amounts are rejected; wei is an unsigned quantity.
    NegativeNotSupported,
    /// The caller asked for more fractional digits than wei can express.
    PrecisionOutOfRange { requested: u32 },
    /// A CSV row did not carry exactly the expected number of columns.
    CsvColumnMismatch { expected: usize, found: usize },
    /// The wei value overflowed a u128 while accumulating digits.
    Overflow,
}

impl fmt::Display for WeiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WeiError::EmptyInput => write!(f, "empty wei amount"),
            WeiError::InvalidDigit { position, found } => {
                write!(f, "invalid digit {found:?} at byte {position}")
            }
            WeiError::NegativeNotSupported => write!(f, "negative amounts are not supported"),
            WeiError::PrecisionOutOfRange { requested } => {
                write!(f, "precision {requested} exceeds 18 decimals")
            }
            WeiError::CsvColumnMismatch { expected, found } => {
                write!(f, "expected {expected} CSV columns, found {found}")
            }
            WeiError::Overflow => write!(f, "wei amount overflows u128"),
        }
    }
}

impl std::error::Error for WeiError {}
