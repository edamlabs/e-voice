//! The terminal the binary speaks through: results to stdout, status to stderr.

use std::fmt::Arguments;
use std::io::{self, Write};

/// A result line on stdout, newline included; the caller propagates a failed write.
pub fn out(line: Arguments<'_>) -> io::Result<()> {
    writeln!(io::stdout().lock(), "{line}")
}

/// Status on stderr, exactly as given (a line, or cursor-addressed text with none); a stderr that cannot be
/// written leaves nowhere to report to, so the failure is dropped here and nowhere else.
pub fn status(text: Arguments<'_>) {
    drop(write!(io::stderr().lock(), "{text}"));
}
