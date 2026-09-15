# weifmt-cli

Moving wei around by hand invites rounding bugs, and floats make it worse: an
f64 cannot hold eighteen significant decimals. This tool keeps the whole
pipeline in integers. It parses the wei value into a u128, divides by 10^18 and
pads the remainder to eighteen characters before trimming.

## Behaviour

- input is ASCII digits only; a leading `+` is tolerated, `-` is rejected outright
- rendering truncates at the requested precision, it never rounds up
- trailing zeros are trimmed by default, `--keep-zeros` preserves all eighteen
- `--decimals N` accepts 0..=18; anything larger is a hard error
- `--csv path` reads `label,wei` rows (or `-` for stdin) and writes `label,ether`
- exit codes: 0 success, 1 io failure, 2 bad flags, 3 malformed amount

## Usage

    cargo run --quiet -- 1234500000000000000
    1.2345

    cargo run --quiet -- --decimals 2 --suffix 1999999999999999999
    1.99 ETH

Batch export from a spreadsheet dump:

    cargo run --quiet -- --csv balances.csv
    alice,0.5
    bob,12.000000000000000001

## Known limits

- wei values above u128::MAX are rejected rather than saturated
- the CSV reader is naive on purpose: no quoting, no embedded commas, no header handling
- no locale formatting and no thousands separators

## Tests

    cargo test
