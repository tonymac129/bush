#!/bin/sh

set -e

cargo build --release --target-dir=/tmp/bush --manifest-path Cargo.toml
