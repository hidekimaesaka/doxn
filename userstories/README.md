# User stories — Katch

## Escopo aprovado

Desktop Windows e Linux com Tauri 2, TypeScript e CSS, sem framework de interface. Tema escuro, linhas elegantes, profundidade por ponto de fuga e transições discretas. Fluxo principal: colar link, escolher qualidade opcionalmente e baixar. **Maior disponível** é o padrão, sem limite de resolução; as demais opções são tetos, não garantia de resolução exata. Um vídeo por vez, MP4 na pasta Downloads.

O motor compartilhado é yt-dlp com ffmpeg. Cada plataforma possui módulo próprio. Não criar arquitetura de plugins, configurações avançadas, fila ou camadas sem necessidade.

## Ordem de execução

| História | Objetivo | Tasks |
| --- | --- | --- |
| [US-01](us-01-base-desktop/) | Executar a base desktop | T01 |
| [US-02](us-02-interface/) | Usar uma interface simples e elegante | T02 |
| [US-03](us-03-youtube/) | Baixar vídeos do YouTube | T03, T04 |
| [US-04](us-04-distribuicao/) | Instalar e validar nos dois sistemas | T05 |
| [US-05](us-05-tiktok/) | Baixar vídeos do TikTok | T06 |
| [US-06](us-06-twitter/) | Baixar vídeos do Twitter/X | T07 |
| [US-07](us-07-reddit/) | Baixar vídeos do Reddit | T08 |

MVP: US-01 a US-04. Expansão: US-05 a US-07, nessa ordem.

## Como trabalhar

- Cada arquivo de task é a especificação executável daquela entrega.
- Estados: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.
- A estrutura inicial já existe, mas isso não significa que foi validada nativamente.
- Marcar `DONE` apenas com critérios atendidos e evidências registradas.
- Antes de começar: ler a task, suas dependências e o código; verificar alterações locais.
- Atualizar o registro de progresso, testes e trabalho restante no próprio arquivo.
- Não implementar a próxima task automaticamente nem ampliar o escopo.
- Não fazer commit, push ou criar issues sem solicitação.
- Builds e testes nativos devem ocorrer em cada sistema; não inferir sucesso em Windows a partir do Linux.

## Evidência inicial

Linux: Rust e dependências instalados; `npm run build`, `cargo fmt --check`, `cargo test` (5 testes) e `npm run tauri build` passaram. Gerados DEB, RPM, AppImage e tar.gz Pacman. O app de desenvolvimento iniciou. Ainda não houve download real, instalação de bundle ou validação em Windows. Resultados futuros devem registrar data, sistema e comandos executados.
