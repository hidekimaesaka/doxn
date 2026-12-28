# T02 — Refinar a interface escura

**Status:** IN_PROGRESS
**História:** Como usuário, quero colar um link e entender o estado do download sem navegar por menus.
**Dependências:** T01 para validação desktop.
**Referências:** escopo em `../README.md`.

## Objetivo e contexto

Refinar a tela existente, preservando tema escuro, linhas finas, ponto de fuga e transições discretas. A profundidade deve orientar o olhar, não competir com a ação.

## Arquivos e implementação

- Trabalhar em `index.html`, `src/ui/main.ts` e `src/ui/style.css`.
- Manter campo de link, botão Baixar e seletor de qualidade na mesma tela.
- Manter “Maior disponível” selecionado inicialmente, seguido dos tetos já previstos.
- Revisar estados inicial, ocupado, sucesso e erro; preservar o link após falhas.
- Garantir navegação por teclado, foco visível, rótulos, status acessível e movimento reduzido.
- Testar janela mínima e normal nos dois sistemas, sem depender de fontes externas.

## Restrições e fora de escopo

Sem framework, menu de configurações, fila ou geração de imagens. Não inventar porcentagem de progresso: manter indicador indeterminado enquanto não houver medição real.

## Aceite e testes

- [ ] Fluxo principal exige apenas link e clique; qualidade é opcional.
- [ ] Nenhum controle fica cortado no tamanho mínimo configurado.
- [ ] Estados são compreensíveis sem depender apenas de cor.
- [ ] Teclado, foco e preferência de movimento reduzido funcionam.
- [ ] Tema, perspectiva e transições conferidos no Windows e Linux.

Comandos: `npm run build`, `npm run dev`, `npm run tauri dev`. Registrar verificações visuais e de teclado.

## Progresso, evidências e restante

Interface reconstruída a partir de `image.png`: logotipo da referência, JetBrains Mono local, lista com métricas por faixa vindas do yt-dlp e mascote animado somente durante a transferência. Histórico local e qualidade padrão são acessíveis pela sidebar.

Linux, 28/12/2026: capturas do executável Tauri/WebKitGTK em 1024×600, 1280×720, 1366×768 e 1920×1080. Corrigida sobreposição entre controles e lista em 1024×600. Com um vídeo sintético servido por HTTP local, observados análise, metadados, porcentagem, velocidade, ETA, pausa, retomada e conclusão. Em outra execução, cancelamento confirmado na janela. O teste usou o yt-dlp real e um perfil isolado, sem requisição de mídia ao YouTube. Seis testes Rust e build dos pacotes Linux passaram.

**Restante:** revisão no Windows e teste completo de navegação por teclado.

**Definição de pronto:** critérios atendidos e resultados manuais registrados por sistema.
