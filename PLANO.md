# Katch — Plano de execução

**Status:** implementação local pronta para teste; publicação e integração em `main` aguardam aprovação do usuário.

Este plano reúne as issues abertas e as quatro melhorias aprovadas em um único escopo de execução. A próxima atualização será usada para testar e estrear a tela “O que há de novo”. A ordem abaixo representa dependências de implementação e validação.

## KATCH-001 — Corrigir “Mostrar na pasta” — [#2](https://github.com/hidekimaesaka/katch/issues/2)

**Status:** IN_PROGRESS — código implementado; validação manual do usuário pendente. **Dependências:** nenhuma.

- Em `src-tauri/src/downloads.rs` e `src/ui/main.ts`, fazer a ação do histórico abrir o gerenciador de arquivos na pasta do item, sem abrir o arquivo. Exibir um erro claro se a pasta estiver inacessível.
- **Aceite:** no Windows e no Linux, a ação abre a pasta correta sem iniciar um reprodutor; uma pasta removida gera uma mensagem compreensível.
- **Arquivos:** `src-tauri/src/downloads.rs`, `src-tauri/src/settings.rs`, `src/ui/main.ts`, `src/ui/row.ts`.
- **Restrições:** só abrir arquivos existentes dentro de Downloads ou de uma pasta que a pessoa escolheu; abrir a pasta, não o arquivo.
- **Validação:** teste Rust para caminhos legados seguros; `cargo test`; validação manual Linux e Windows.
- **Progresso:** backend e UI implementados; validação manual pendente.

## KATCH-002 — Adicionar pasta padrão configurável — [#2](https://github.com/hidekimaesaka/katch/issues/2)

**Status:** IN_PROGRESS — código implementado; validação manual do usuário pendente. **Dependências:** etapa 1.

- Adicionar em Configurações um seletor nativo de pasta e a opção de restaurar Downloads. Persistir a preferência entre sessões e manter Downloads como padrão inicial.
- Validar o destino antes de iniciar cada transferência. Se estiver indisponível ou sem permissão de escrita, pedir que a pessoa escolha outra pasta; não redirecionar silenciosamente.
- Integrar a preferência ao comando de download. Preservar o caminho de cada item do histórico para que “Mostrar na pasta” funcione após mudar a preferência, inclusive com registros existentes.
- **Aceite:** testar o padrão inicial, seleção de uma pasta, persistência após reiniciar, restauração do padrão, pasta indisponível e acesso pelo histórico a downloads feitos em destinos diferentes.
- **Arquivos:** `src-tauri/src/settings.rs`, `src-tauri/src/downloads.rs`, `src-tauri/src/main.rs`, `src-tauri/Cargo.toml`, `src-tauri/capabilities/main.json`, `index.html`, `src/ui/main.ts`, `src/ui/style.css`.
- **Restrições:** sem redirecionamento silencioso; manter destinos anteriores aprovados para o histórico; seletor nativo de pasta.
- **Validação:** `cargo test`, `npm run build`; teste manual de seleção, persistência, restauração e destino indisponível.
- **Progresso:** persistência e integração ao download implementadas; validação manual pendente.

## KATCH-003 — Validar o monitoramento semanal — [#1](https://github.com/hidekimaesaka/katch/issues/1)

**Status:** DONE — execução semanal/manual validada e PR de atualização criado. **Dependências:** acesso ao GitHub Actions do repositório. Pode rodar em paralelo com as demais etapas.

- Manter `.github/workflows/update-sidecars.yml` com a checagem semanal de yt-dlp, FFmpeg e Deno. Confirmar que o workflow e a criação de PRs pelo GitHub Actions estão habilitados e registrar uma execução manual.
- Preservar a revisão manual e a distribuição pelos pacotes do Katch. O canal de feedback no app está fora do escopo.
- **Aceite:** registrar uma execução bem-sucedida e verificar o PR de versões e checksums se houver atualização. Se não houver, registrar esse resultado.
- **Evidência:** execução manual bem-sucedida em 31/12/2026; PR [#3](https://github.com/hidekimaesaka/katch/pull/3) criado para as novas versões e checksums. O PR permanece aberto para revisão e não foi mesclado.
- **Arquivos:** `.github/workflows/update-sidecars.yml`, `sidecars.json` (alteração proposta no PR #3).
- **Validação:** workflow manual bem-sucedido; script do workflow validou metadados/checksums e criou PR.
- **Progresso:** concluído para esta execução; PR aberto para revisão manual.

## KATCH-004 — Implementar fila de downloads

**Status:** IN_PROGRESS — código implementado; validação manual do usuário pendente. **Dependências:** etapa 2.

- Aceitar vários links, um por linha, e reaproveitar o fluxo atual para baixar um item por vez. Mostrar o estado por item e permitir remover itens em espera.
- Manter pausa, retomada e cancelamento para a transferência ativa. Um link inválido ou uma falha de download fica visível no respectivo item e não impede a fila de continuar. Se o destino estiver indisponível, aguardar a escolha de outro antes de seguir.
- **Aceite:** enfileirar links válidos e inválidos, remover um item em espera e confirmar que a fila prossegue depois de uma falha, sem iniciar duas transferências ao mesmo tempo.
- **Arquivos:** `index.html`, `src/ui/main.ts`, `src/ui/row.ts`, `src/ui/style.css`, `src-tauri/src/transfer.rs`.
- **Restrições:** uma transferência ativa por vez; estado e opções são capturados por item; pausar/retomar/cancelar seguem controlando o item ativo.
- **Validação:** `npm run build`, `cargo test`; validar manualmente fila, remoção, falha, retry e cancelamento.
- **Progresso:** fila serial implementada; validação manual pendente.

## KATCH-005 — Mostrar prévia do link

**Status:** IN_PROGRESS — código implementado; validação manual do usuário pendente. **Dependências:** etapa 4, para integrar a prévia ao fluxo de entrada de links.

- Mostrar título, miniatura e duração quando a plataforma fornecer esses dados. No fluxo com vários links, associar a prévia ao item selecionado. Ignorar respostas atrasadas de um link que já saiu de foco.
- **Aceite:** a prévia corresponde ao link selecionado; dados incompletos ou uma consulta malsucedida não bloqueiam o download.
- **Arquivos:** `index.html`, `src/ui/main.ts`, `src/ui/row.ts`, `src/ui/style.css`, `src-tauri/src/downloads.rs`, `src-tauri/tauri.conf.json`.
- **Restrições:** aceitar apenas provedores já suportados; limitar consulta e restringir domínios de miniaturas; falha de prévia não bloqueia a fila.
- **Validação:** `npm run build`, `cargo test`; testar cada provedor disponível e uma consulta que falhe.
- **Progresso:** comando de metadados e seletor de link implementados; validação manual pendente.

## KATCH-006 — Adicionar busca e filtros ao histórico

**Status:** IN_PROGRESS — código implementado; validação manual do usuário pendente. **Dependências:** etapa 2.

- Buscar pelo título e oferecer filtros por plataforma e formato em `src/ui/`. Manter os registros existentes acessíveis mesmo quando não tiverem algum dos campos de filtro.
- **Aceite:** busca e filtros funcionam em conjunto; limpar os filtros volta a mostrar todo o histórico; “Mostrar na pasta” funciona nos resultados, inclusive para registros antigos.
- **Arquivos:** `index.html`, `src/ui/main.ts`, `src/ui/style.css`, `src-tauri/src/downloads.rs`, `src-tauri/src/settings.rs`.
- **Restrições:** preservar histórico legado em texto e não perder registros sem metadados; continuar usando `textContent` para conteúdo do usuário.
- **Validação:** `npm run build`; testar busca, filtros combinados, limpeza dos filtros e abertura de registro legado.
- **Progresso:** modelo compatível e filtros implementados; validação manual pendente.

## KATCH-007 — Estrear “O que há de novo” na próxima atualização

**Status:** IN_PROGRESS — código e notas de `0.3.1` implementados; validação de upgrade em instaladores pendente. **Dependências:** acesso à versão instalada no app; notas finais dependem das entregas efetivamente incluídas na release.

- Exibir uma tela com as notas em português no primeiro início após uma atualização. A tela deve funcionar offline e oferecer o botão **Entendi**. Ao dispensá-la, registrar localmente que as notas daquela versão foram vistas.
- Em instalação limpa, registrar a versão inicial sem mostrar a tela. Na estreia, usar dados locais existentes para reconhecer perfis antigos. Um perfil antigo sem nenhum dado local pode ser indistinguível de uma instalação limpa; validar e registrar esse caso.
- Incluir as notas no pacote a cada release. Se estiverem ausentes, inválidas ou não corresponderem à versão instalada, permitir que o app abra normalmente. As notas da estreia devem descrever as mudanças realmente entregues.
- **Aceite:** partir de uma versão anterior e validar a atualização em Windows (NSIS) e Linux (AppImage). Confirmar que as notas corretas aparecem offline, não reaparecem após dispensar e voltam a aparecer quando uma nova versão é instalada. Cobrir também atualização manual e instalação limpa.
- **Arquivos:** `src/ui/whats-new.json`, `src/ui/main.ts`, `index.html`, `vite.config.ts`, `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/tauri.conf.json`, `scripts/validate-release-notes.mjs`, `.github/workflows/release.yml`, `release-notes/v0.3.1.md`.
- **Restrições:** notas locais/offline e com versão correspondente; perfil limpo sem modal; falhas nas notas não bloqueiam o app; nenhuma publicação até aprovação.
- **Validação:** script de notas e testes de release; o modo de desenvolvimento inclui um botão de prévia que não grava a versão como vista. Teste manual de instalação limpa e upgrade em AppImage/NSIS ainda pendente.
- **Progresso:** versão `0.3.1`, notas e tela implementadas; validação real de upgrade pendente.

## Validação e fechamento

- Rodar `npm run build` e `cargo test --manifest-path src-tauri/Cargo.toml`.
- Validar os fluxos de download, fila, prévia, destino e histórico no Windows e no Linux e executar a matriz de atualização da etapa 7.
- Registrar os resultados de validação, a execução do workflow semanal e eventuais pendências. Considerar cada entrega concluída quando seus critérios de aceite forem verificados.
- **Verificações locais já executadas:** `npm run build`, `cargo test --manifest-path src-tauri/Cargo.toml` (19 testes), `node scripts/validate-release-notes.mjs`, testes dos manifests/sidecars, `git diff --check` e `npm run tauri info`.
- **Execução manual:** Katch iniciado localmente com `npm run tauri dev` para teste interativo. A validação visual e os fluxos ponta a ponta ainda dependem da sessão do usuário.
- **Pendente:** validar a matriz Windows e o CI completo de release; validar o upgrade real em AppImage e NSIS.
- **Definição de pronto:** critérios de aceite de cada task verificados, `npm run build` e testes Rust passando, CI Windows/Linux aprovado e aprovação explícita do usuário antes de merge/publicação.

**Progresso:** as entregas de código foram implementadas na branch `feat/approved-plan-implementation`; validações automatizadas locais passaram. O usuário autorizou integração e publicação; CI e validação real de upgrade ainda pendentes.
