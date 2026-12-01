# advent-of-code-2026-rust

## Useful commands

Start a new day:

```sh
cd src/bin/
cp -r empty ./dayXX
```

Watch changes with `cargo-watch`:

```sh
cargo watch -x 'test --bin dayXX'
```

Test everything, even for cases that are ignored:

```sh
cargo test -- --include-ignored
```
