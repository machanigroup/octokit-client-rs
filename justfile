# Copyright 2026 Machani Group
# SPDX-License-Identifier: Apache-2.0

export PATH := env_var('HOME') + "/.cargo/bin:" + env_var('PATH')

default:
    @just --list

fmt:
    cargo fmt --all

clippy:
    cargo clippy --workspace --all-targets -- -D warnings

test:
    cargo test --workspace --all-targets

deny:
    cargo deny check

# Download the pinned description, refuse it unless its SHA-256 matches
# spec/github.lock, cut and fix it with spec/fix.jq, and regenerate.
regenerate:
    #!/usr/bin/env bash
    set -euo pipefail
    lock=spec/github.lock
    url="$(sed -n 's/^url = "\(.*\)"$/\1/p' "$lock")"
    want="$(sed -n 's/^sha256 = "\(.*\)"$/\1/p' "$lock")"
    mkdir -p spec/download
    curl -fsSL "$url" -o spec/download/api.github.com.json
    got="$(shasum -a 256 spec/download/api.github.com.json | cut -d' ' -f1)"
    [ "$got" = "$want" ] || { echo "description is $got; github.lock pins $want. Review the change, then update the lock." >&2; exit 1; }
    jq -f spec/fix.jq spec/download/api.github.com.json > spec/download/fixed.json
    cargo run -q --release -p xtask -- generate spec/download/fixed.json
    cargo fmt --all

# Everything CI runs, in order.
ci:
    cargo fmt --all -- --check
    just clippy
    just test
    just deny
