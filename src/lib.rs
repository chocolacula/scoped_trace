//! Names the failing case of a table-driven test, like GoogleTest's `SCOPED_TRACE`.
//!
//! ```
//! use scoped_trace::scoped_trace;
//!
//! let check = |name: &str, input: &str, want: usize| {
//!     scoped_trace!("{name}");
//!     assert_eq!(input.len(), want);
//! };
//! check("empty", "", 0);
//! check("short", "abc", 3);
//! ```
//!
//! If `check("short", ...)` failed, the output would end with `  trace: short`
//! after the assertion's own message.

/// Prints the message to stderr if the enclosing scope is left by a panic.
///
/// Takes the same arguments as `format!`. Several traces in one scope print
/// innermost first. Nothing is printed when panics abort instead of unwinding.
#[macro_export]
macro_rules! scoped_trace {
    ($($arg:tt)*) => {
        let _scoped_trace = {
            struct ScopedTrace(String);
            impl Drop for ScopedTrace {
                fn drop(&mut self) {
                    if std::thread::panicking() {
                        eprintln!("  trace: {}", self.0);
                    }
                }
            }
            ScopedTrace(format!($($arg)*))
        };
    };
}
