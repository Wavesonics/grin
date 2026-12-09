#!/usr/bin/env bash
# Build the release tarball into dist/.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
name=grin-$version-$(uname -m)-linux

cargo build --release --locked -p grin-ui

rm -rf dist
mkdir -p "dist/$name"
install -Dm755 target/release/grin "dist/$name/grin"
cp -r data extension "dist/$name/"
cp install.sh uninstall.sh README.md COPYING "dist/$name/"
tar -C dist -czf "dist/$name.tar.gz" "$name"

echo "dist/$name.tar.gz"
if [[ -n ${GITHUB_OUTPUT:-} ]]; then
    {
        echo "version=$version"
        echo "tarball=dist/$name.tar.gz"
    } >> "$GITHUB_OUTPUT"
fi
