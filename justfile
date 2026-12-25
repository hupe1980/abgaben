# CI sets this for every job.
export RUSTFLAGS := "-D warnings"

default: ci

# Everything CI gates on, runnable locally.
ci: test lint rates tools no-std no-floats deny msrv package site-build

test:
    cargo test --all-features
    cargo test
    cargo run --example household -- 2027

lint:
    cargo fmt --all -- --check
    cargo clippy --all-targets --all-features
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features

# RATES.md, its copies on the website (English, German) and figures.json are generated: they must match the tables.
rates:
    cargo run -q --example rates | diff -u RATES.md -
    diff -u RATES.md site/includes/rates.md
    cargo run -q --example rates -- de | diff -u site/includes/rates.de.md -
    cargo run -q --example json --features serde | diff -u site/static/figures.json -

# Write RATES.md, its copies on the website (English, German) and figures.json again after a change to a table.
rates-write:
    cargo run -q --example rates > RATES.md
    cp RATES.md site/includes/rates.md
    cargo run -q --example rates -- de > site/includes/rates.de.md
    cargo run -q --example json --features serde > site/static/figures.json

# The source check's own tests, and: is every address on RATES.md watched? No network.
tools:
    python3 -I tools/test_check_sources.py
    python3 -I tools/check_sources.py --offline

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

# The website, served with live reload.
site:
    zola --root site serve

# The website built with its internal links checked, as the Pages workflow builds it.
site-build:
    zola --root site build
