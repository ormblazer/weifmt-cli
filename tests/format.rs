use wei_core::error::WeiError;
use wei_core::format::{format_csv, format_wei, format_wei_with, parse_wei, FormatOptions};

const ONE_ETHER: u128 = 1_000_000_000_000_000_000;

#[test]
fn one_ether_is_one() {
    assert_eq!(format_wei(ONE_ETHER), "1");
}

#[test]
fn one_wei_keeps_all_places() {
    assert_eq!(format_wei(1), "0.000000000000000001");
}

#[test]
fn keep_zeros_preserves_eighteen_places() {
    let rendered = format_wei_with(ONE_ETHER, FormatOptions::default().keep_zeros()).unwrap();
    assert_eq!(rendered, "1.000000000000000000");
}

#[test]
fn precision_truncates_instead_of_rounding() {
    let options = FormatOptions::default().with_decimals(2);
    let rendered = format_wei_with(1_999_999_999_999_999_999, options).unwrap();
    assert_eq!(rendered, "1.99");
}

#[test]
fn precision_above_eighteen_is_rejected() {
    let options = FormatOptions::default().with_decimals(19);
    let error = format_wei_with(1, options).unwrap_err();
    assert_eq!(error, WeiError::PrecisionOutOfRange { requested: 19 });
}

#[test]
fn suffix_is_opt_in() {
    let options = FormatOptions::default().with_suffix();
    let rendered = format_wei_with(500_000_000_000_000_000, options).unwrap();
    assert_eq!(rendered, "0.5 ETH");
}

#[test]
fn parse_rejects_signs_and_junk() {
    assert_eq!(parse_wei("-1"), Err(WeiError::NegativeNotSupported));
    assert_eq!(parse_wei(""), Err(WeiError::EmptyInput));
    assert!(matches!(
        parse_wei("12a"),
        Err(WeiError::InvalidDigit { position: 2, .. })
    ));
}

#[test]
fn parse_rejects_overflow() {
    assert_eq!(
        parse_wei("340282366920938463463374607431768211456"),
        Err(WeiError::Overflow)
    );
}

#[test]
fn csv_export_renders_each_row() {
    let input = "alice,500000000000000000\nbob,12000000000000000001\n";
    let rendered = format_csv(input, FormatOptions::default()).unwrap();
    assert_eq!(rendered, "alice,0.5\nbob,12.000000000000000001\n");
}

#[test]
fn csv_rows_must_have_two_columns() {
    let error = format_csv("solo\n", FormatOptions::default()).unwrap_err();
    assert_eq!(error, WeiError::CsvColumnMismatch { expected: 2, found: 1 });
}
