# T04 — Tratar falhas sem complicar a tela

**Status:** IN_PROGRESS
**História:** Como usuário, quero saber quando o download terminou ou como resolver uma falha.
**Dependências:** T02 e T03.
**Referências:** escopo em `../README.md`; `T03-download-youtube.md`.

## Objetivo e contexto

O app já bloqueia controles durante a operação e mostra mensagens. Falta validar caminhos de falha e garantir mensagens úteis.

## Arquivos e implementação

- Revisar `src/ui/main.ts` e `src-tauri/src/downloads.rs`.
- Diferenciar link inválido, yt-dlp ausente, ffmpeg ausente, vídeo indisponível, rede e falha de escrita quando identificáveis com segurança.
- Evitar diagnóstico inventado a partir de uma mensagem ambígua; fornecer erro geral útil nesses casos.
- Garantir recuperação dos controles após falhas e conclusão.
- Conferir que a operação pesada não bloqueia a janela.
- Não apresentar sucesso se o processo falhar; manter a atividade visível até finalizar a preparação do MP4.

## Restrições e fora de escopo

Sem telemetria, atualização automática, cancelamento, fila ou progresso percentual fictício. Não expor logs extensos na interface.

## Aceite e testes

- [ ] Ausência de ferramentas produz instrução acionável.
- [ ] Link inválido é rejeitado antes de iniciar o processo.
- [ ] Falha de rede/processo restaura os controles e permite tentar novamente.
- [ ] Clique repetido não inicia operações duplicadas pela interface.
- [ ] Janela permanece responsiva e sucesso só aparece após conclusão.

Comandos: `npm run build`, `cargo test --manifest-path src-tauri/Cargo.toml`, `npm run tauri dev`. Testar dependências ausentes sem remover instalações do usuário.

## Progresso, evidências e restante

UI bloqueia controles durante a chamada, restaura-os em `finally` e anuncia ocupado/sucesso/erro. Backend traduz ausências de yt-dlp/ffmpeg, falhas de rede, vídeo indisponível, assinatura/runtime JS, formatos indisponíveis e HTTP 403/429. Erro desconhecido expõe resumo do yt-dlp e até 8 linhas de detalhe, limitado a 1800 caracteres, em seção expansível. App prioriza a instalação isolada de yt-dlp no perfil do usuário e configura Deno/EJS automaticamente quando encontrados. Testes cobrem mensagens e limite do log.

Download local de teste validou progresso em tempo real e controle de pausa, retomada e cancelamento. Build web e 6 testes Rust passam. Ainda falta teste de recuperação de erros do yt-dlp e validação Windows.

**Definição de pronto:** cenários registrados e interface recuperável em todos eles.
