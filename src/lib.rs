//! Core routines for turning integer wei amounts into decimal ether text.
//!
//! The crate deliberately avoids floating point: every conversion is integer
//! division and string padding, so 1 wei renders as 0.000000000000000001.

pub mod error;
pub mod format;

pub use error::WeiError;
pub use format::{format_csv, format_wei, format_wei_with, parse_wei, FormatOptions, WEI_DECIMALS};
