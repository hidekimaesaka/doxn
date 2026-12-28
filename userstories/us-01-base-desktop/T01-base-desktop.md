# T01 — Validar a base desktop

**Status:** BLOCKED
**História:** Como usuário, quero abrir o Katch no Windows e no Linux.
**Dependências:** nenhuma.
**Referências:** escopo e evidência inicial em `../README.md`; instruções em `../../README.md`.

## Objetivo e contexto

A base Tauri 2 + TypeScript existe; falta compilar e abrir nativamente. Manter a estrutura enxuta.

## Arquivos e implementação

- Revisar `package.json`, `tsconfig.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` e `src-tauri/src/main.rs`.
- Instalar os pré-requisitos oficiais do Tauri com autorização para mudanças no sistema.
- Corrigir somente problemas que impeçam compilação, comunicação com o backend ou inicialização.
- Conferir CSP e permissões sem liberar acesso genérico ao sistema.
- Documentar passos reproduzíveis no `README.md`.

## Restrições e fora de escopo

Sem trocar stack, adicionar framework de UI ou instalar dependências do sistema silenciosamente. Não implementar novos sites.

## Aceite e testes

- [ ] Instalação limpa das dependências JS funciona.
- [ ] TypeScript e build web passam.
- [ ] Compilação Rust e testes existentes passam.
- [ ] Janela desktop abre em Windows e Linux, sem erros de inicialização.
- [ ] Prévia web continua disponível e informa que não baixa arquivos.

Comandos: `npm ci`, `npm run build`, `npm run tauri info`, `cargo test --manifest-path src-tauri/Cargo.toml`, `npm run tauri dev`.

## Progresso, evidências e restante

Linux: Rust stable 1.101.0; `cargo test --manifest-path src-tauri/Cargo.toml` passou (5 testes após T03); `npm run tauri dev` iniciou o binário; `npm run tauri build` gerou DEB, RPM, AppImage e tar.gz Pacman. Windows não disponível nesta sessão.

**Restante:** compilar/abrir e validar a base no Windows. A validação cruzada permanece bloqueada.

**Definição de pronto:** checklist completo, resultados registrados por sistema e README atualizado.
