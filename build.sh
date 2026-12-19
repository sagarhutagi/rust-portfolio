#!/usr/bin/env bash
set -euo pipefail

cargo test
trunk build
cp dist/index.html dist/404.html
cargo run --bin prerender
