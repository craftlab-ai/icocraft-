<div align="center">

# ✦ IcoCraft 2D

**Estúdio de Ícones 2D 100% em Rust com Operação Dual-Mode — feito para designers, programadores e agentes de IA (MCP).**  
*Acabamento Liquid Glass premium. 100% Gratuito e Open-Source. Sem paywalls.*

[![Rust](https://img.shields.io/badge/Feito%20em-100%25%20Rust-orange?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)
[![Licença: MIT](https://img.shields.io/badge/Licen%C3%A7a-MIT-emerald?style=for-the-badge)](./LICENSE)
[![Release](https://img.shields.io/github/v/release/craftlab-ai/icocraft-?style=for-the-badge&color=f5a623)](https://github.com/craftlab-ai/icocraft-/releases/latest)
[![MCP Nativo](https://img.shields.io/badge/MCP-Servidor%20Rust%20Nativo-10b981?style=for-the-badge)](https://modelcontextprotocol.io/)

[English](./README.md) · **Português (Brasil)**

<br/>

<img src="./assets/preview-obsidian-mel.png" alt="IcoCraft 2D — Obsidian Liquid Glass (Tonalidade Mel)" width="900" />

</div>

---

## 🎬 Vídeo Promocional Oficial (Smoked Champagne Liquid Glass)

<div align="center">

[![Assistir Vídeo Promocional IcoCraft 2D (16:9 — 1080p)](./assets/promo-video-preview.jpg)](https://github.com/craftlab-ai/icocraft-/releases/download/v0.2.0/icocraft-promo-en.mp4)

**▶ [Assistir / Baixar 16:9 Horizontal (1920×1080 MP4)](https://github.com/craftlab-ai/icocraft-/releases/download/v0.2.0/icocraft-promo-en.mp4)** · **📱 [Assistir / Baixar 9:16 Vertical — Reels / Shorts (1080×1920 MP4)](https://github.com/craftlab-ai/icocraft-/releases/download/v0.2.0/icocraft-promo-en-vertical.mp4)**  
*Quer trocar a narração em inglês para Português (BR)? Siga o passo a passo em [`docs/PROMO_VIDEO_GUIDE.md`](./docs/PROMO_VIDEO_GUIDE.md).*

</div>

---

## Por que o IcoCraft 2D?

Editores vetoriais genéricos são pesados para criar coleções consistentes de ícones em 16px–64px e não foram pensados para agentes de IA operarem sem barreiras. O **IcoCraft 2D** foca **100% em ícones 2D**, do zero ao código pronto para produção:

- **Dual-Mode na Mesma Janela (`Manual ⇄ Agente IA`):** Alterne instantaneamente entre o estúdio vetorial manual completo e o modo exclusivo para **Agentes de IA / MCP** compartilhando o mesmo documento ao vivo e histórico de Undo/Redo.
- **Use Suas Assinaturas de IA (Sem Chave de API Extra):** Conecte **Antigravity, Claude Desktop/Code, OpenAI/Codex, Gemini CLI ou Cursor** ao servidor **MCP nativo em Rust (`icocraft-mcp`)** copiando o `mcp.json` em 1 clique.
- **Interface Minimalista Apple Liquid Glass:** Abre em **Obsidian Liquid Glass · Tonalidade Mel**, com troca rápida para **Amarelo, Verde, Cristal** e **Vidro Claro**, além de seletor de idioma integrado (**Inglês padrão** e **Português BR** via `EN / PT`).
- **Icon Linter & Preview Multi-Escala:** Visualização em tempo real em 16px, 24px e 32px + auditoria automática de grade, limites do artboard, nós duplicados e nitidez em 16px.
- **Catálogo Gratuito Open-Source:** Navegue e carregue ícones gratuitos (estilo Lucide, Phosphor, Tabler — MIT) direto no canvas ou como referência de estilo para agentes de IA.
- **Exportação para Desenvolvedores:** SVG otimizado, PNG multi-resolução (`tiny-skia`) e componentes **React TSX**.

---

## Pack Vitrine: Global Fauna Pack (30 Ícones · 6 Estilos)

Gerado **100% pelo próprio `icocraft-mcp.exe`** (Rust) — 10 animais domésticos, 10 exóticos brasileiros e 10 internacionais em **6 estilos profissionais distintos** (*Gravura/ArtCraft, Outline 24×24, Duotone, Apple Liquid Glass, Flat Geométrico e Pixel Art 16×16*), exportados em **SVG + React TSX** em [`packs/global-fauna/`](./packs/global-fauna/).

<img src="./assets/global-fauna-pack-30.png" alt="IcoCraft 2D — Global Fauna Pack (30 Ícones em 6 Estilos)" width="900" />

---

## Download Direto (Windows x64)

Baixe os executáveis prontos em [**GitHub Releases**](https://github.com/craftlab-ai/icocraft-/releases/latest):

| Arquivo | Descrição |
| :--- | :--- |
| `icocraft.exe` | Estúdio desktop nativo em Rust (Obsidian Liquid Glass · EN/PT-BR) |
| `icocraft-mcp.exe` | Servidor MCP nativo em Rust (`stdio` JSON-RPC 2.0) |
| `IcoCraft-2D-v0.1.1-windows-x64.zip` | Pacote portátil completo para Windows x64 |

---

## Como Compilar do Código-Fonte

```powershell
# Abrir o estúdio desktop (Inglês padrão, troca para PT-BR na barra superior)
cargo run -p icocraft-ui

# Executar o servidor MCP nativo (stdio)
cargo run -p icocraft-mcp

# Rodar todos os testes unitários
cargo test --workspace
```

---

## Regras de Engenharia & Contribuição (IA & Humanos)

Para evitar commits grandes e instabilidades, todas as correções devem ser feitas em **pedaços pequenos e commits atômicos**. Consulte [AGENTS.md](./AGENTS.md) e [CONTRIBUTING.md](./CONTRIBUTING.md).

## Licença

Licenciado sob a [Licença MIT](./LICENSE). 100% gratuito e open-source.
