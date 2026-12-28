# T06 — Adicionar TikTok como provedor separado

**Status:** TODO
**História:** Como usuário, quero baixar um vídeo do TikTok usando a mesma tela.
**Dependências:** T05.
**Referências:** escopo em `../README.md`; contrato existente em `../../src-tauri/src/providers/youtube.rs`.

## Objetivo e contexto

Introduzir o segundo site sem duplicar execução, destino, qualidade ou UI.

## Arquivos e implementação

- Criar `src-tauri/src/providers/tiktok.rs`.
- Centralizar seleção por domínio em `src-tauri/src/providers/mod.rs`.
- Ajustar `downloads.rs` para usar a seleção, preservando o contrato do comando.
- Validar HTTPS/domínios explicitamente; tratar formatos de link suportados pelo yt-dlp sem criar resolvedor genérico de URLs.
- Atualizar textos da interface e documentação para listar os dois provedores.
- Testar URL longa, link curto suportado, link inválido e download autorizado; registrar formatos realmente suportados.
- Reexecutar os testes do YouTube.

## Restrições e fora de escopo

Somente vídeo público individual. Sem login, cookies, perfis, lives, carrosséis ou contorno de bloqueios. Qualidade continua sendo um teto.

## Aceite e testes

- [ ] TikTok possui módulo próprio e seleção testada.
- [ ] Domínios semelhantes maliciosos e protocolos indevidos são rejeitados.
- [ ] Download autorizado gera MP4 reproduzível sem mudar o fluxo.
- [ ] YouTube continua funcionando.
- [ ] Validado no Windows e Linux; limitações documentadas.

Comandos: `cargo test --manifest-path src-tauri/Cargo.toml`, `npm run build`, `npm run tauri dev`; inspeção com `ffprobe arquivo.mp4`.

## Progresso, evidências e restante

Não implementado. Toda a entrega e validação pendentes.

**Definição de pronto:** critérios completos, testes por sistema e regressão registrados.
