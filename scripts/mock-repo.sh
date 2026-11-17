#!/usr/bin/env bash
# mock-repo.sh — builds a throwaway Git repo with every kind of change
# gitcommit-rs needs to handle, so you never stage files in your real project.
#
# Usage:
#   ./scripts/mock-repo.sh            # create in a new temp dir, print its path
#   ./scripts/mock-repo.sh <dir>      # (re)create at <dir> (wiped first)
#
# Then run:  gitcommit-rs -ld --repo "$(./scripts/mock-repo.sh)"
set -euo pipefail

DIR="${1:-$(mktemp -d -t gcr-mock-XXXXXX)}"
case "$DIR" in
  ""|"/"|"$HOME") echo "refusing to use '$DIR'" >&2; exit 1 ;;
esac
rm -rf "$DIR" && mkdir -p "$DIR" && cd "$DIR"

git init -q -b main
git config user.name  "Mock User"
git config user.email "mock@example.com"
git config commit.gpgsign false

# --- baseline commit -------------------------------------------------------
mkdir -p src docs
printf 'fn main() {\n    println!("hello");\n}\n'      > src/main.rs
printf 'pub fn add(a: i32, b: i32) -> i32 { a + b }\n' > src/lib.rs
printf '# Mock project\n'                                > README.md
printf 'old name\n'                                      > docs/old_name.md
printf 'to be deleted\n'                                 > obsolete.txt
printf '# lockfile\nversion = 1\n'                       > Cargo.lock
git add -A && git commit -q -m "initial commit"

# --- working-tree states ---------------------------------------------------
printf 'fn main() {\n    println!("hello, world");\n}\n' > src/main.rs   # M  modified
printf 'pub fn sub(a: i32, b: i32) -> i32 { a - b }\n' >> src/lib.rs
git add src/lib.rs                                                       # M  already staged (ledger test)
rm obsolete.txt                                                          # D  deleted
git mv -f docs/old_name.md docs/new_name.md                              # R  renamed (staged)
printf 'brand new file\n' > notes.txt                                    # ?? untracked
mkdir -p "with space" && printf 'x\n' > "with space/file name.txt"       # ?? path with spaces
printf '# lockfile\nversion = 2\n' > Cargo.lock                          # M  noise (should be excluded)
head -c 2048 /dev/urandom > logo.bin                                     # ?? binary
# large diff, for the size-limit path
for i in $(seq 1 4000); do echo "let value_$i = $i; // filler line for budget testing"; done > src/big.rs

echo "$DIR"
