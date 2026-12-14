# Regras de Engenharia e Resolução de Bugs — IcoCraft 2D (IA & Humanos)

Este documento define as diretrizes obrigatórias para **agentes de IA** e **desenvolvedores humanos** que atuam neste repositório.

---

## 1. Regra de Ouro: Pedaços Pequenos e Commits Atômicos
- **Nunca faça commits grandes ou misturados.** Cada bug ou problema deve ser quebrado em passos pequenos, independentes e verificáveis.
- **1 Problema = 1 Causa Raiz = 1 Commit:** Nunca misture correção de bug com refatoração, limpeza estética ou novas funcionalidades no mesmo commit.
- **Diff cirúrgico:** Altere apenas as linhas e arquivos estritamente necessários. Se uma correção exigir tocar em mais de um crate (`icocraft-core`, `icocraft-mcp`, `icocraft-ui`), divida em commits sequenciais e funcionais (ex.: primeiro a correção no `core` + teste, depois o ajuste na `ui`).
- **Rollback seguro:** Todo commit deve deixar o projeto compilando e com todos os testes passando, permitindo `git revert` sem efeito cascata.

---

## 2. Protocolo Obrigatório para Resolver Bugs
1. **Isolar e Reproduzir:** Entenda exatamente onde o erro acontece antes de editar código. Sempre que possível, adicione um teste mínimo em `cargo test` que falhe reproduzindo o bug.
2. **Corrigir na Menor Superfície Possível:** Aplique a menor alteração limpa que resolve a causa raiz sem alterar comportamentos paralelos.
3. **Validar Localmente:** Execute antes de commitar:
   ```powershell
   cargo test --workspace
   cargo check --workspace
   ```
4. **Commit Curto e Descritivo (Conventional Commits):**
   - `fix(core): corrigir snap 0.5px em coordenadas negativas`
   - `fix(mcp): validar campo shape antes de criar camada`
   - `fix(ui): impedir sobrescrita de seleção ao alternar modo`

---

## 3. Proteção Arquitetural (Isolamento de Camadas)
- `crates/icocraft-core`: **Proibido** importar qualquer crate de UI (`egui`, `eframe`, `winit`).
- `crates/icocraft-mcp`: Depende apenas de `icocraft-core` e serialização JSON.
- `crates/icocraft-ui`: Camada de apresentação; lógica de geometria, histórico (`CommandEngine`), linter e exportação deve permanecer no `icocraft-core`.
- **Dual-Mode intacto:** Toda alteração no modelo de documento deve continuar funcionando tanto no **Modo Manual** quanto via ferramentas **MCP**.

---

## 4. Regras Extras para Agentes de IA
- Não reescreva arquivos inteiros quando uma edição pontual resolve o problema.
- Se descobrir um segundo bug durante uma correção, **não corrija no mesmo commit**: registre e resolva em um commit separado logo em seguida.
- Nunca altere configurações de build, dependências no `Cargo.toml` ou tema padrão (**Modelo A — Obsidian Liquid Glass · Mel**) sem solicitação explícita.
