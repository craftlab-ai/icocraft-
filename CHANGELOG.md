# Changelog

All notable changes to **IcoCraft 2D** are documented in this file following [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and small atomic commits (`AGENTS.md`).

## [0.2.0] - 2026-12-14
### Added
- **Gallery & Pack Showcase Recording Mode (`crates/icocraft-ui/src/gallery.rs`):** 3rd tab (`▶ Gallery` / `▶ Galeria`) inside the same Obsidian Liquid Glass window with `16:9`, `9:16 Reels`, and `1:1 Feed` framing presets, `Carousel` / `Live Grid` / `Zoom` motion presets, live recording timer (`60 FPS · MCP Auto-Cam`), 1-click PNG storyboard export, and instant `Edit in Manual` handoff.
- **Native SVG Bézier Path Support (`Shape::Path`):** Added cubic/quadratic SVG path support in `icocraft-core` (`doc.rs`, `export.rs`, `linter.rs`) enabling detailed woodcut/engraved and organic 2D icons via `icocraft-mcp`.
- **Global Fauna Pack (30 Icons · 6 Styles):** Added 30 production-ready icons (`60` files: SVG + React TSX) in `packs/global-fauna/` covering 10 domestic, 10 Brazilian exotic, and 10 international animals across Engraved/ArtCraft, Outline 24×24, Duotone, Apple Liquid Glass, Flat Geometric, and 16×16 Pixel Art styles.
- **Bilingual Promo Video Guide (`docs/PROMO_VIDEO_GUIDE.md`):** Step-by-step instructions to generate or swap voiceovers (English default / Portuguese BR).

## [0.1.1] - 2026-12-14
### Added
- **Built-in i18n (`crates/icocraft-ui/src/i18n.rs`):** English default UI with 1-click `EN / PT` switcher in the top bar.
- **Repository SEO & Open-Source Infrastructure:** English `README.md`, `README.pt-BR.md`, `LICENSE` (MIT), `AGENTS.md`, `CONTRIBUTING.md`, GitHub Actions CI workflow, and Issue/PR templates.

## [0.1.0] - 2026-12-14
### Added
- Initial **100% Rust** layered Cargo Workspace (`icocraft-core`, `icocraft-mcp`, `icocraft-ui`) inspired by VectorCraft's strict core/UI isolation.
- **Obsidian Liquid Glass · Honey Tint** UI with 4 accent tints (Honey, Yellow, Emerald, Crystal) and Obsidian/Light Frost toggle.
- **Dual-Mode (`Manual ⇄ AI Agent / MCP`)** operating on a shared `CommandEngine` (Undo/Redo), built-in **Icon Linter**, free MIT starter catalog, and SVG/PNG (`tiny-skia`)/React TSX exporters.
