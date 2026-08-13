//! Integer-only rendering of wei amounts plus the CSV batch exporter.

use crate::error::WeiError;

/// Fractional digits in one ether.
pub const WEI_DECIMALS: u32 = 18;

const WEI_PER_ETHER: u128 = 1_000_000_000_000_000_000;

/// Rendering knobs resolved from the command line flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatOptions {
    pub decimals: u32,
    pub trim_trailing_zeros: bool,
    pub unit_suffix: bool,
}

impl Default for FormatOptions {
    fn default() -> Self {
        Self {
            decimals: WEI_DECIMALS,
            trim_trailing_zeros: true,
            unit_suffix: false,
        }
    }
}

impl FormatOptions {
    pub fn with_decimals(mut self, decimals: u32) -> Self {
        self.decimals = decimals;
        self
    }

    pub fn keep_zeros(mut self) -> Self {
        self.trim_trailing_zeros = false;
        self
    }

    pub fn with_suffix(mut self) -> Self {
        self.unit_suffix = true;
        self
    }
}

/// Parse a base-10 wei amount, rejecting signs and overflow.
pub fn parse_wei(raw: &str) -> Result<u128, WeiError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(WeiError::EmptyInput);
    }
    if trimmed.starts_with('-') {
        return Err(WeiError::NegativeNotSupported);
    }
    let digits = trimmed.strip_prefix('+').unwrap_or(trimmed);
    if digits.is_empty() {
        return Err(WeiError::EmptyInput);
    }
    let mut total: u128 = 0;
    for (position, ch) in digits.char_indices() {
        if !ch.is_ascii_digit() {
            return Err(WeiError::InvalidDigit { position, found: ch });
        }
        let digit = u128::from(ch as u8 - b'0');
        total = total.checked_mul(10).ok_or(WeiError::Overflow)?;
        total = total.checked_add(digit).ok_or(WeiError::Overflow)?;
    }
    Ok(total)
}

/// Render a wei amount as a decimal ether string.
pub fn format_wei_with(amount: u128, options: FormatOptions) -> Result<String, WeiError> {
    if options.decimals > WEI_DECIMALS {
        return Err(WeiError::PrecisionOutOfRange {
            requested: options.decimals,
        });
    }
    let whole = amount / WEI_PER_ETHER;
    let remainder = amount % WEI_PER_ETHER;
    let mut fraction = format!("{remainder:018}");
    fraction.truncate(options.decimals as usize);
    if options.trim_trailing_zeros {
        while fraction.ends_with('0') {
            fraction.pop();
        }
    }
    let mut rendered = String::with_capacity(24 + options.decimals as usize);
    rendered.push_str(&whole.to_string());
    if !fraction.is_empty() {
        rendered.push('.');
        rendered.push_str(&fraction);
    }
    if options.unit_suffix {
        rendered.push_str(" ETH");
    }
    Ok(rendered)
}

/// Convenience wrapper using the default options.
pub fn format_wei(amount: u128) -> String {
    format_wei_with(amount, FormatOptions::default()).unwrap_or_default()
}

/// Convert a `label,wei` CSV body into `label,ether` rows.
pub fn format_csv(input: &str, options: FormatOptions) -> Result<String, WeiError> {
    let mut output = String::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let columns: Vec<&str> = line.split(',').map(str::trim).collect();
        if columns.len() != 2 {
            return Err(WeiError::CsvColumnMismatch {
                expected: 2,
                found: columns.len(),
            });
        }
        let amount = parse_wei(columns[1])?;
        let rendered = format_wei_with(amount, options)?;
        output.push_str(columns[0]);
        output.push(',');
        output.push_str(&rendered);
        output.push('\n');
    }
    Ok(output)
}
