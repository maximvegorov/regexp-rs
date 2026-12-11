# regexp-rs

A small Rust library for matching text against simple wildcard patterns. Use it
to search strings or filter text with reusable patterns and no external dependencies.

The pattern syntax includes literal text, `*` and `?` wildcards, `^` and `$`
anchors, and backslash escaping. It is a limited pattern language rather than a
full regular expression engine.

## Usage

Create a pattern once, then call `matches` for each string you want to check:

```rust
use regexp_rs::Regexp;

fn main() {
    let pattern = Regexp::new("hello*world".to_owned(), false);

    assert!(pattern.matches("hello world"));
    assert!(pattern.matches("Say hello to the world!"));
    assert!(pattern.matches("helloworld"));
    assert!(!pattern.matches("world hello"));
}
```

Here, `*` allows an empty or nonempty sequence between `hello` and `world`.
Without anchors, the pattern can match anywhere in the input. The second
constructor argument is `ignore_case`; `false` requests case-sensitive matching.
