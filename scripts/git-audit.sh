#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
set -euo pipefail

REPO_ROOT="$(git rev-parse --show-toplevel)"
cd "$REPO_ROOT"

echo "[git-audit] 1/5 Checking git object integrity (git fsck --full --strict)..."
git fsck --full --strict --no-dangling

echo "[git-audit] 2/5 Checking for forbidden tracked files..."
forbidden_matches="$(git ls-files | grep -E '(^|/)(\.DS_Store|\.env(\..*)?|target/.*|.*\.(pem|key|p12|pfx))$' || true)"
if [[ -n "$forbidden_matches" ]]; then
  echo "ERROR: Forbidden files are tracked in git:" >&2
  echo "$forbidden_matches" >&2
  exit 1
fi

echo "[git-audit] 3/5 Checking required open-source and lock files..."
required_files=(
  "LICENSE"
  "NOTICE"
  "README.md"
  "SKILL.md"
  "Cargo.toml"
  "Cargo.lock"
)
for file in "${required_files[@]}"; do
  if ! git ls-files --error-unmatch "$file" >/dev/null 2>&1; then
    echo "ERROR: Required file '$file' is not tracked in git." >&2
    exit 1
  fi
done

echo "[git-audit] 4/5 Checking SPDX headers on tracked src/*.rs files..."
while IFS= read -r rs_file; do
  first_line="$(head -n 1 "$rs_file")"
  if [[ "$first_line" != "// SPDX-License-Identifier: AGPL-3.0-or-later" ]]; then
    echo "ERROR: Missing SPDX header in '$rs_file' (found: '$first_line')." >&2
    exit 1
  fi
done < <(git ls-files 'src/*.rs')

echo "[git-audit] 5/5 Checking for hardcoded local home paths in tracked files..."
path_hits="$(
  git ls-files \
    | grep -v -E '^(Cargo\.lock|scripts/git-audit\.sh)$' \
    | xargs -r grep -nE '(/Users/|/home/)' || true
)"
if [[ -n "$path_hits" ]]; then
  echo "ERROR: Hardcoded local home path found in tracked files:" >&2
  echo "$path_hits" >&2
  exit 1
fi

echo "[git-audit] All 5 git audit checks passed."
