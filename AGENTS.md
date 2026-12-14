# Engineering & Bug-Fixing Rules — IcoCraft 2D (AI Agents & Humans)

This document defines mandatory engineering rules for both **AI coding agents** and **human contributors** working on this repository.

---

## 1. Golden Rule: Small Incremental Steps & Atomic Commits
- **Never make large or mixed commits.** Break every bug or task into small, independent, verifiable steps.
- **1 Issue = 1 Root Cause = 1 Atomic Commit:** Never mix a bug fix with refactoring, visual restyling, or new features in the same commit.
- **Surgical diffs:** Touch only the exact lines and files required. If a fix spans multiple crates (`icocraft-core`, `icocraft-mcp`, `icocraft-ui`), split it into sequential, green commits (e.g., core fix + unit test first, UI adjustment second).
- **Safe rollback:** Every commit must compile cleanly and pass all tests so `git revert` works safely without side effects.

---

## 2. Mandatory Bug-Fixing Protocol
1. **Isolate & Reproduce:** Identify the exact root cause before editing code. Whenever possible, write a minimal unit test (`cargo test`) that reproduces the bug first.
2. **Fix on the Smallest Surface:** Apply the smallest clean change that fixes the root cause without altering unrelated behavior.
3. **Verify Locally Before Committing:**
   ```bash
   cargo test --workspace
   cargo check --workspace
   ```
4. **Use Short Conventional Commits:**
   - `fix(core): snap negative coordinates cleanly to 0.5px grid`
   - `fix(mcp): validate shape payload before adding layer`
   - `fix(ui): preserve active layer selection when switching mode`

---

## 3. Architectural Layer Isolation (VectorCraft-Inspired)
- `crates/icocraft-core`: **Must NEVER** depend on any UI crate (`egui`, `eframe`, `winit`).
- `crates/icocraft-mcp`: Depends only on `icocraft-core` and JSON serialization.
- `crates/icocraft-ui`: Presentation layer only; geometry, history (`CommandEngine`), linter, and export logic belong in `icocraft-core`.
- **Dual-Mode & i18n Integrity:** Every document mutation must work in both **Manual Mode** and **AI Agent / MCP Mode**, and all UI strings must support **English (default)** and **Portuguese (BR)** via `crates/icocraft-ui/src/i18n.rs`.

---

## 4. Extra Rules for AI Agents
- Do not rewrite whole files when a surgical edit solves the issue.
- If you discover a second bug while fixing one, **do not bundle it into the same commit** — fix it in a separate follow-up commit.
- Never change build settings, `Cargo.toml` dependencies, or the default visual theme (**Obsidian Liquid Glass · Honey Tint**) unless explicitly requested.
