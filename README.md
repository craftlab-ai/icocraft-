<div align="center">

# ✦ IcoCraft 2D

**A 100% Rust, Dual-Mode 2D Icon Design Studio — built for designers, developers, and AI agents (MCP).**  
*Premium Liquid Glass craft. 100% Free & Open-Source. Zero paywalls.*

[![Rust](https://img.shields.io/badge/Built%20with-100%25%20Rust-orange?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-emerald?style=for-the-badge)](./LICENSE)
[![Release](https://img.shields.io/github/v/release/craftlab-ai/icocraft-?style=for-the-badge&color=f5a623)](https://github.com/craftlab-ai/icocraft-/releases/latest)
[![MCP Native](https://img.shields.io/badge/MCP-Native%20Rust%20Server-10b981?style=for-the-badge)](https://modelcontextprotocol.io/)
[![CI](https://github.com/craftlab-ai/icocraft-/actions/workflows/ci.yml/badge.svg)](https://github.com/craftlab-ai/icocraft-/actions)

**English** · [Português (Brasil)](./README.pt-BR.md)

<br/>

<img src="./assets/preview-obsidian-mel.png" alt="IcoCraft 2D — Obsidian Liquid Glass (Honey Tint)" width="900" />

</div>

---

## 🎬 Official Promo Video (Smoked Champagne Liquid Glass)

<div align="center">

[![Watch IcoCraft 2D Promo Video (16:9 — 1080p)](./assets/promo-video-preview.jpg)](https://github.com/craftlab-ai/icocraft-/releases/download/v0.2.0/icocraft-promo-en.mp4)

**▶ [Watch / Download 16:9 Landscape (1920×1080 MP4)](https://github.com/craftlab-ai/icocraft-/releases/download/v0.2.0/icocraft-promo-en.mp4)** · **📱 [Watch / Download 9:16 Vertical — Reels / Shorts (1080×1920 MP4)](https://github.com/craftlab-ai/icocraft-/releases/download/v0.2.0/icocraft-promo-en-vertical.mp4)**  
*Want to swap the English voiceover for Portuguese (BR)? Follow [`docs/PROMO_VIDEO_GUIDE.md`](./docs/PROMO_VIDEO_GUIDE.md).*

</div>

---

## Why IcoCraft 2D?

General-purpose vector suites are heavy and slow for crafting consistent 16px–64px icon sets, and they weren't designed for AI agents to operate cleanly. **IcoCraft 2D** focuses **exclusively on 2D icons** from blank artboard to production code:

- **Dual-Mode in One Window (`Manual ⇄ AI Agent`):** Switch seamlessly between a full manual vector studio and an uncluttered **AI Agent / MCP** workspace operating on the exact same live document and shared Undo/Redo history.
- **Use Your Existing AI Subscriptions (No Extra API Keys):** Connect **Antigravity, Claude Desktop/Code, OpenAI/Codex, Gemini CLI, or Cursor** directly to the built-in native Rust **MCP server (`icocraft-mcp`)** with 1-click `mcp.json` pairing.
- **Minimalist Apple Liquid Glass UI:** Opens in **Obsidian Liquid Glass · Honey Tint**, with 1-click switching to **Yellow, Emerald, Crystal**, and **Light Frosted Glass**, plus built-in **English (default) & Português (BR)** language toggle (`EN / PT`).
- **Built-in Icon Linter & Multi-Scale Preview:** Live 16px, 24px, and 32px previews + automated checks for off-grid coordinates, artboard overflow, duplicate nodes, and 16px stroke sharpness.
- **Free Open-Source Icon Catalog:** Browse and load MIT-compatible starter icons (Lucide, Phosphor, Tabler styles) directly onto the canvas or expose them to AI agents as style references.
- **Developer-First Exports:** Clean SVG, multi-resolution PNG (`tiny-skia`), and ready-to-paste **React TSX** components.

---

## Showcase Pack: Global Fauna Pack (30 Icons · 6 Styles)

Generated **100% by `icocraft-mcp.exe`** (Rust) — 10 domestic, 10 Brazilian exotic, and 10 international animals across **6 distinct 2D styles** (*Engraved/ArtCraft, Outline 24×24, Duotone, Apple Liquid Glass, Flat Geometric, and 16×16 Pixel Art*), exported as both **SVG** and **React TSX** in [`packs/global-fauna/`](./packs/global-fauna/).

<img src="./assets/global-fauna-pack-30.png" alt="IcoCraft 2D — Global Fauna Pack (30 Icons across 6 Styles)" width="900" />

---

## Direct Download (Windows x64)

Download the pre-built native executables from [**GitHub Releases**](https://github.com/craftlab-ai/icocraft-/releases/latest):

| File | Description |
| :--- | :--- |
| `icocraft.exe` | Native Rust desktop studio (Obsidian Liquid Glass · EN/PT-BR) |
| `icocraft-mcp.exe` | Standalone native Rust MCP server (`stdio` JSON-RPC 2.0) |
| `IcoCraft-2D-v0.1.1-windows-x64.zip` | Complete portable Windows x64 bundle |

---

## Architecture (100% Rust — Layered Workspace)

Inspired by the strict layered Rust architecture of [VectorCraft](https://github.com/storytold/vectorcraft), specialized exclusively for 2D icon engineering:

```text
icocraft/
├── crates/
│   ├── icocraft-core/   # L0–L4: Pure 2D vector engine (zero UI deps), CommandEngine, Icon Linter, SVG/PNG/TSX exporters, MIT catalog
│   ├── icocraft-mcp/    # Native Rust MCP server (JSON-RPC 2.0 over stdio) driving icocraft-core directly
│   └── icocraft-ui/     # L6: Native desktop app (eframe/egui) with Obsidian Liquid Glass & EN/PT-BR i18n
└── assets/              # Visual previews
```

---

## Quickstart (Build from Source)

Requires [Rust](https://rustup.rs/) (2021 edition).

```bash
# Run the desktop studio (English default, 1-click switch to PT-BR)
cargo run -p icocraft-ui

# Run the native Rust MCP server (stdio)
cargo run -p icocraft-mcp

# Run all workspace unit tests
cargo test --workspace
```

### Connecting AI Agents via MCP (Zero API Keys)

Copy this configuration (or click **`Copy mcp.json`** inside **AI Agent Mode**) into your Antigravity, Claude Desktop, Cursor, or Codex MCP config:

```json
{
  "mcpServers": {
    "icocraft": {
      "command": "icocraft-mcp",
      "args": []
    }
  }
}
```

---

## Engineering Rules & Contributing (Humans & AI Agents)

To prevent large risky commits and regressions, all fixes and features must be delivered in **small, atomic commits** with unit tests. Read [AGENTS.md](./AGENTS.md) and [CONTRIBUTING.md](./CONTRIBUTING.md) before making changes.

## License

Licensed under the [MIT License](./LICENSE). 100% free and open-source.
