use wei_core::format::{format_csv, format_wei_with, FormatOptions};

#[test]
fn zero_precision_drops_the_fraction() {
    let options = FormatOptions::default().with_decimals(0);
    let rendered = format_wei_with(1_999_999_999_999_999_999, options).unwrap();
    assert_eq!(rendered, "1");
}

#[test]
fn comment_only_csv_is_empty() {
    let rendered = format_csv("# label,wei\n\n", FormatOptions::default()).unwrap();
    assert_eq!(rendered, "");
}
