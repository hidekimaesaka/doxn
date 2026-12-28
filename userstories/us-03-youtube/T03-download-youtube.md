# T03 — Validar downloads e seleção de qualidade do YouTube

**Status:** IN_PROGRESS
**História:** Como usuário, quero baixar um vídeo do YouTube na maior qualidade disponível ou com um limite escolhido.
**Dependências:** T01.
**Referências:** escopo em `../README.md`.

## Objetivo e contexto

O comando e o provedor inicial existem, mas ainda não foram compilados nem testados com downloads reais.

## Arquivos e implementação

- Revisar `src-tauri/src/providers/youtube.rs` e `src-tauri/src/downloads.rs`.
- Criar testes unitários para URLs watch, youtu.be, Shorts e live; rejeitar hosts falsos, protocolos indevidos e IDs inválidos.
- Preservar a normalização para URL canônica e o limite de um vídeo por operação, sem playlist.
- Testar “Maior disponível” e cada limite oferecido; nenhuma seleção limitada pode baixar acima do teto.
- Conferir MP4 final, áudio presente quando a fonte o tiver e destino Downloads.
- Verificar nomes seguros no Windows, comportamento com arquivo existente e ausência de shell na execução.
- Usar arquivos e links próprios ou autorizados nos testes reais.

## Restrições e fora de escopo

Sem login, cookies, playlists, conteúdo protegido ou reconstrução de mídia indisponível. Não prometer que toda origem terá a resolução escolhida.

## Aceite e testes

- [ ] Testes de URL cobrem casos válidos e inválidos.
- [ ] Maior disponível não impõe limite artificial.
- [ ] Seleções com teto respeitam esse teto, incluindo fonte de resolução inferior.
- [ ] MP4 reproduz com vídeo e áudio quando disponíveis.
- [ ] Download validado no Windows e Linux.

Comandos: `cargo test --manifest-path src-tauri/Cargo.toml`, `npm run build`, `npm run tauri dev`. Conferir resolução e contêiner com `ffprobe arquivo.mp4`.

## Progresso, evidências e restante

Cobertos por teste links watch, youtu.be, Shorts, live, host falso, protocolo não HTTP(S), ID inválido e query `v` duplicada. Testes de seleção verificam padrão sem teto, limites e preferência por HTTPS DASH. Teste de extração no link do usuário selecionou `399+251-3` com preferência HTTPS. Download de vídeo sintético local confirmou MP4, áudio, resolução 360p e arquivo final; transferência externa YouTube/Windows ainda pendente.

**Restante:** executar teste real autorizado no Linux e Windows com `ffprobe`; concluir apenas após verificar qualidade e destino. Nenhuma mídia foi baixada nesta execução.

**Definição de pronto:** critérios completos, versões de yt-dlp/ffmpeg e resultados por sistema registrados.
