# T07 — Adicionar Twitter/X como provedor separado

**Status:** TODO
**História:** Como usuário, quero baixar o vídeo de uma publicação do Twitter/X pela mesma tela.
**Dependências:** T06.
**Referências:** escopo em `../README.md`; seleção criada em T06.

## Objetivo e contexto

Adicionar suporte sem duplicar o fluxo de download nem criar opções específicas desnecessárias.

## Arquivos e implementação

- Criar `src-tauri/src/providers/twitter.rs` e registrar em `providers/mod.rs`.
- Validar links de publicação em domínios explicitamente aceitos de twitter.com e x.com.
- Definir e documentar comportamento determinístico para publicação com múltiplos vídeos, mantendo um arquivo por operação.
- Reutilizar qualidade, execução, destino e estados existentes.
- Atualizar textos da interface e README.
- Adicionar testes de URL e regressão dos provedores anteriores.

## Restrições e fora de escopo

Somente vídeos públicos disponíveis sem autenticação. Sem timelines, imagens, conteúdo privado, cookies ou contorno de restrições de acesso.

## Aceite e testes

- [ ] Domínios antigos e novos suportados têm testes.
- [ ] URL inválida é rejeitada sem executar yt-dlp.
- [ ] Um vídeo autorizado é salvo com áudio quando disponível.
- [ ] Múltiplos vídeos têm comportamento explícito e testado.
- [ ] Provedores anteriores passam na regressão.
- [ ] Validado no Windows e Linux; limitações registradas.

Comandos: `cargo test --manifest-path src-tauri/Cargo.toml`, `npm run build`, `npm run tauri dev`; inspeção com `ffprobe arquivo.mp4`.

## Progresso, evidências e restante

Não implementado. Toda a entrega e validação pendentes.

**Definição de pronto:** critérios e regressões completos, comportamento documentado.
