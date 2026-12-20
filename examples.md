# Runnable examples

[Python source](examples/fuzzy.py) · [Rust source](examples/fuzzy.rs)

Run both from the repository root:

```sh
python3 examples/fuzzy.py > /tmp/fuzzy-python.out
rustc --edition=2021 -D warnings examples/fuzzy.rs -o /tmp/ross-fuzzy
/tmp/ross-fuzzy > /tmp/fuzzy-rust.out
diff -u /tmp/fuzzy-python.out /tmp/fuzzy-rust.out
```

[Lab semantics and verification](examples/README.md).
