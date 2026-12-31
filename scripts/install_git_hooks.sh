#!/usr/bin/env bash
set -euo pipefail

repo_root="$(git rev-parse --show-toplevel)"
hooks_path="$(git -C "$repo_root" config --local --get core.hooksPath || true)"

if [[ -n "$hooks_path" && "$hooks_path" != ".githooks" ]]; then
  printf 'Refusing to replace existing core.hooksPath: %s\n' "$hooks_path" >&2
  exit 1
fi

chmod +x "$repo_root/.githooks/post-commit"
git -C "$repo_root" config --local core.hooksPath .githooks
printf 'Installed Kivixa Git hooks for this clone.\n'
