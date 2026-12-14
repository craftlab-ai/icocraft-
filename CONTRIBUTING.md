# Contribuindo com o IcoCraft 2D

Obrigado por contribuir! Para manter o **IcoCraft 2D** estável, leve e previsível, tanto contribuidores humanos quanto agentes de IA seguem as regras abaixo (veja também [AGENTS.md](./AGENTS.md)).

## Filosofia de Mudanças Pequenas
- **Divida problemas grandes em pedaços pequenos:** prefira 3 commits pequenos e claros a 1 commit gigante difícil de revisar.
- **Um foco por Pull Request / Commit:** não misture `fix`, `refactor` e `feat` na mesma entrega.
- **Mantenha a `main` sempre verde:** cada commit deve compilar e passar nos testes isoladamente.

## Fluxo Recomendado para Bugs
1. Reproduza o bug (preferencialmente com um teste unitário em `crates/icocraft-core` ou `crates/icocraft-mcp`).
2. Faça a correção mínima focada na causa raiz.
3. Rode a validação completa:
   ```powershell
   cargo test --workspace
   cargo check --workspace
   ```
4. Faça um commit objetivo usando prefixos (`fix(core): ...`, `fix(ui): ...`, `fix(mcp): ...`, `docs: ...`).

## Regras de Arquitetura
- Mantenha `icocraft-core` 100% livre de dependências de interface gráfica.
- Garanta que qualquer comando novo passe pelo `CommandEngine` para preservar Undo/Redo compartilhado entre **Modo Manual** e **Modo Agente IA / MCP**.
