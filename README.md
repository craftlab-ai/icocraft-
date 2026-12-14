# IcoCraft 2D (v0.1 — 100% Rust)

Estúdio profissional, minimalista e 100% gratuito dedicado exclusivamente à criação, auditoria e exportação de **ícones 2D** — com operação **Dual-Mode na mesma janela** (**Modo Manual** ⇄ **Modo Agente IA / MCP**).

## Arquitetura em Camadas (Inspirada no VectorCraft)
- `crates/icocraft-core`: Motor vetorial 2D puro (sem dependência de UI), modelo `.icocraft.json`, *Command Pattern* (Undo/Redo compartilhado), *Icon Linter*, catálogo open-source e exportação **SVG / PNG (`tiny-skia`) / React TSX**.
- `crates/icocraft-mcp`: Servidor **MCP nativo em Rust** (JSON-RPC 2.0 sobre `stdio`) para operar o motor diretamente com assinaturas existentes (**Antigravity, Claude, OpenAI/Codex, Gemini, Cursor**) sem exigir chave de API.
- `crates/icocraft-ui`: Interface desktop nativa (`eframe`/`egui`) em estética **Obsidian Liquid Glass · Tonalidade Mel** (com troca instantânea para Amarelo, Verde, Cristal e Vidro Claro).

## Download Direto (Windows x64)
Baixe o executável pronto na aba [**Releases**](https://github.com/craftlab-ai/icocraft-/releases/latest):
- `icocraft.exe` — Estúdio desktop 2D (Obsidian Liquid Glass · Tonalidade Mel)
- `icocraft-mcp.exe` — Servidor MCP nativo em Rust para agentes de IA (Antigravity, Claude, OpenAI/Codex, Gemini, Cursor)
- `IcoCraft-2D-v0.1.0-windows-x64.zip` — Pacote completo pronto para usar

## Como Executar a partir do Código-Fonte
```powershell
# Abrir o estúdio desktop (Obsidian Liquid Glass · Mel)
cargo run -p icocraft-ui

# Rodar o servidor MCP nativo (stdio)
cargo run -p icocraft-mcp

# Rodar todos os testes unitários do motor e MCP
cargo test
```

## Regras de Desenvolvimento e Correção de Bugs (IA & Humanos)
Para evitar commits grandes e instabilidades, todas as correções devem ser feitas em **pedaços pequenos e atômicos**. Consulte [AGENTS.md](./AGENTS.md) e [CONTRIBUTING.md](./CONTRIBUTING.md) antes de alterar o código.
