# T08 — Adicionar Reddit como provedor separado

**Status:** TODO
**História:** Como usuário, quero baixar um vídeo hospedado no Reddit usando a mesma tela.
**Dependências:** T07.
**Referências:** escopo em `../README.md`; seleção criada em T06.

## Objetivo e contexto

Concluir as plataformas planejadas sem ampliar o fluxo além de vídeos individuais.

## Arquivos e implementação

- Criar `src-tauri/src/providers/reddit.rs` e registrar em `providers/mod.rs`.
- Definir e testar os formatos de URL de post e vídeo do Reddit aceitos.
- Reutilizar o motor comum; verificar junção das faixas de áudio e vídeo pelo ffmpeg.
- Tratar posts sem vídeo hospedado no Reddit com mensagem clara, sem rotear silenciosamente para outro site.
- Atualizar textos e documentação.
- Executar regressão dos três provedores anteriores.

## Restrições e fora de escopo

Somente vídeo público hospedado no Reddit. Sem feeds, galerias, conteúdo privado, login, cookies ou contorno de bloqueios.

## Aceite e testes

- [ ] URLs suportadas e rejeitadas possuem testes.
- [ ] Download autorizado gera MP4 com áudio quando a fonte o possui.
- [ ] Fonte sem áudio não produz falsa mensagem de falha.
- [ ] Post sem vídeo suportado produz erro compreensível.
- [ ] Provedores anteriores continuam funcionando.
- [ ] Validado no Windows e Linux; limitações documentadas.

Comandos: `cargo test --manifest-path src-tauri/Cargo.toml`, `npm run build`, `npm run tauri dev`; inspeção com `ffprobe arquivo.mp4`.

## Progresso, evidências e restante

Não implementado. Toda a entrega e validação pendentes.

**Definição de pronto:** critérios completos, matriz de regressão e documentação atualizadas.
