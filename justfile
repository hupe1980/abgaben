# CI sets this for every job.
export RUSTFLAGS := "-D warnings"

default: ci

# Everything CI gates on, runnable locally.
ci: test lint no-std no-floats deny msrv package

test:
    cargo test --all-features
    cargo test
    cargo run --example household -- 2027

lint:
    cargo fmt --all -- --check
    cargo clippy --all-targets --all-features
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features

no-std:
    cargo build --lib --target thumbv7em-none-eabihf --all-features
    cargo build --lib --target wasm32-unknown-unknown

no-floats:
    ! grep -rnwE 'f32|f64' src/

deny:
    cargo deny check

msrv:
    cargo +1.85 build --lib --all-features

package:
    cargo package --allow-dirty

# The official pages against the figures held here. Needs the network.
sources:
    python3 -I tools/check_sources.py
