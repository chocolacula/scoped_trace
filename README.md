# scoped_trace

Names the failing case of a table-driven test, like GoogleTest's `SCOPED_TRACE`.

```toml
[dev-dependencies]
scoped_trace = { git = "https://github.com/chocolacula/scoped_trace" }
```

```rust
use scoped_trace::scoped_trace;

#[test]
fn length() {
  let check = |name: &str, input: &str, want: usize| {
      scoped_trace!("{name}");
      assert_eq!(input.len(), want);
  };
  check("empty", "", 0);
  check("short", "ab", 3);
}
```

When a case fails, the trace follows the assertion's message:

```text
thread 'tests::length' panicked at src/lib.rs:10:5:
assertion `left == right` failed
  left: 2
 right: 3
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
  trace: short
```

The trace prints only if panics unwind, the default for tests.
