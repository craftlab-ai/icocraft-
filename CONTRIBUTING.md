# Contributing to IcoCraft 2D

Thank you for contributing! To keep **IcoCraft 2D** fast, stable, and predictable, both human contributors and AI agents follow these rules (see also [AGENTS.md](./AGENTS.md)).

## Small Changes Philosophy
- **Break problems into small pieces:** Prefer 3 small, focused commits over 1 large commit.
- **One concern per commit/PR:** Do not mix `fix`, `refactor`, and `feat` together.
- **Keep `main` always green:** Every commit must build and pass all tests independently.

## Bug-Fix Workflow
1. Reproduce the bug (ideally with a unit test in `crates/icocraft-core` or `crates/icocraft-mcp`).
2. Apply the minimal root-cause fix.
3. Run workspace verification:
   ```bash
   cargo test --workspace
   cargo check --workspace
   ```
4. Commit using Conventional Commits (`fix(core): ...`, `fix(ui): ...`, `fix(mcp): ...`, `docs: ...`).

## Language & i18n Policy
- **English is the default language** for code, commits, documentation, and UI.
- All user-facing UI strings must also include **Portuguese (BR)** translations in `crates/icocraft-ui/src/i18n.rs`.
