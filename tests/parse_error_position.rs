#![cfg(all(feature = "std", feature = "parser"))]

use winnow::ModalResult;
use winnow::Parser;

fn diagnostic_after(prefix: &str, input: &str) -> String {
    let mut parser = |remaining: &mut &str| -> ModalResult<()> {
        (prefix, 'x').parse_next(remaining).map(|_| ())
    };
    parser.parse(input).unwrap_err().to_string()
}

#[test]
fn eof_after_line_break_points_to_next_line() {
    let diagnostic = diagnostic_after("first\n", "first\n");
    assert!(
        diagnostic.starts_with("parse error at line 2, column 1\n  |\n2 | \n  | ^\n"),
        "{diagnostic}"
    );
}

#[test]
fn column_counts_characters_before_multibyte_token() {
    let diagnostic = diagnostic_after("first\né", "first\néé");
    assert!(
        diagnostic.starts_with("parse error at line 2, column 2\n  |\n2 | éé\n  |  ^\n"),
        "{diagnostic}"
    );
}
