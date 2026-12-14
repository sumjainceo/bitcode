# Bitcode task runner — https://just.systems
# `just` lists every recipe.

default:
    @just --list

# Run every test suite (Rust core, property tests, SDK, CLI)
test:
    cargo test --all-features
    pnpm install --frozen-lockfile
    pnpm build
    pnpm test

# Lints exactly as CI runs them
lint:
    cargo fmt --all -- --check
    cargo clippy --all-targets --all-features -- -D warnings
    pnpm typecheck

# Regenerate Rust -> TypeScript conformance vectors
vectors:
    cargo run -q -p bitcode-core --example vectors --all-features > test-vectors/vectors.json

# Micro-benchmarks (release)
bench:
    cargo run --release -p bitcode-core --example bench --all-features

# End-to-end offline walkthrough
demo:
    cargo run --release -p bitcode-core --example walkthrough --all-features

# Build the on-chain program (requires Solana CLI + Anchor 0.31)
program:
    anchor build

# Typeset the whitepaper
paper:
    cd paper && latexmk -pdf -interaction=nonstopmode bitcode.tex

# Re-render every image and video in the README
media:
    python3 scripts/media/brand.py
    python3 scripts/media/figures.py
    python3 scripts/media/render.py

# Cut the README film from the three Higgsfield shots in DIR
film DIR:
    scripts/media/film.sh {{DIR}}

# Supply-chain checks
audit:
    cargo deny check
