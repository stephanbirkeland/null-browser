#!/usr/bin/env python3
"""Checks that every link and image in docs/wiki points at something that exists."""
import os
import re
import sys

root = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "docs", "wiki")
pages = {name[:-3] for name in os.listdir(root) if name.endswith(".md")}
problems = 0

for name in sorted(os.listdir(root)):
    if not name.endswith(".md"):
        continue
    with open(os.path.join(root, name), encoding="utf-8") as handle:
        text = handle.read()
    for target in re.findall(r"\]\(([^)\s]+)\)", text):
        if re.match(r"[a-z]+:", target):
            continue  # an external address
        if target.startswith("images/"):
            ok = os.path.exists(os.path.join(root, target))
        else:
            ok = target.split("#")[0] in pages
        if not ok:
            print(f"{name}: nothing at '{target}'")
            problems += 1

print(f"{len(pages)} pages checked, {problems} broken link(s)")
sys.exit(1 if problems else 0)
