test:
    cargo test --workspace

test-full:
    cargo test --workspace -- --include-ignored

polish:
    cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings

build:
    cargo build --workspace

clean:
    cargo clean

doc:
    cargo doc --workspace --no-deps

publish:
    cargo publish

ci: polish test-full
