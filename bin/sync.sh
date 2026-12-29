#!/usr/bin/env bash
set -euo pipefail

# Check if the current branch is clean before touching remotes or branches
if [[ -n $(git status --porcelain) ]]; then
    echo "Your working directory is not clean. Please commit or stash your changes before syncing."
    exit 1
fi

# Check if the template remote already exists
if git remote get-url template &>/dev/null; then
    echo "The 'template' remote already exists. Skipping setup."
else
    git remote add template git@github.com:OhKannaDuh/bevy-template.git
fi

git fetch template

git checkout -B sync-template

if git merge template/main --allow-unrelated-histories --no-commit --no-ff; then
    echo "Template merged cleanly (not yet committed). Review Cargo.toml, run cargo check, then commit."
else
    echo "Merge conflicts detected. Resolve them (keeping this project's [package].name in Cargo.toml), run cargo check, then commit."
fi
