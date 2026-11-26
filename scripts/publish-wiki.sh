#!/bin/sh
# Publishes docs/wiki (pages and images) to the GitHub wiki of this repository.
#
# GitHub creates the wiki repository only when its first page is saved in the web
# interface: open the repository's Wiki tab and save any page once, then run this.
set -eu
cd "$(dirname "$0")/.."

python3 scripts/check-wiki.py

origin=$(git remote get-url origin)
wiki="${origin%.git}.wiki.git"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

if ! git clone -q "$wiki" "$work" 2>/dev/null; then
  echo "The wiki does not exist yet." >&2
  echo "Open the repository's Wiki tab on GitHub, save any first page, then run this again." >&2
  exit 1
fi

# The wiki mirrors docs/wiki exactly: pages and images removed here are removed there.
find "$work" -maxdepth 1 -name '*.md' -delete
rm -rf "$work/images"
cp docs/wiki/*.md "$work/"
cp -R docs/wiki/images "$work/images"

cd "$work"
git add -A
if git diff --cached --quiet; then
  echo "The wiki is already up to date."
  exit 0
fi
git commit -q -m "Update from docs/wiki"
git push -q origin HEAD
echo "Published $(ls ./*.md | wc -l | tr -d ' ') pages to the wiki."
