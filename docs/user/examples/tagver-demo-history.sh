#!/usr/bin/env bash
set -euo pipefail

DEMO_DIR="$(mktemp -d)"
trap 'rm -rf "$DEMO_DIR"' EXIT
cd "$DEMO_DIR"

git init -q
git config user.name "Demo Author"
git config user.email "demo@example.com"

printf '# demo\n' > README.md
git add README.md
git commit -q -m "Initial commit"
git tag 1.2.3

echo "=== On tag 1.2.3 ==="
tagver

printf 'hello\n' > app.txt
git add app.txt
git commit -q -m "Add app file"

echo "=== One commit after 1.2.3 (text) ==="
tagver

echo "=== One commit after 1.2.3 (json) ==="
tagver --format json

echo "=== One commit after 1.2.3 (minor auto-increment) ==="
tagver --auto-increment minor
