#!/bin/sh

set -e 

(
  cd "$(dirname "$0")" 
  cargo build --release --target-dir=/tmp/bush --manifest-path Cargo.toml
)

exec /tmp/bush/release/bush "$@"
