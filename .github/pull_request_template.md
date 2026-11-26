**What this changes and why**


**Checklist**

- [ ] One topic, kept small
- [ ] `cargo test` passes
- [ ] `cargo clippy --all-targets -- -D warnings` is clean
- [ ] `NULL_SMOKE=1 cargo run` passes on my system
- [ ] Docs in `docs/wiki/` and the README tables updated if behaviour, commands or keys changed (`python3 scripts/check-wiki.py`)
- [ ] `CHANGELOG.md` updated if users will notice the change
- [ ] `PROTOCOL.md` updated if a message between host and scripts changed

**Tried by hand on**

- [ ] macOS
- [ ] Windows
- [ ] Linux
