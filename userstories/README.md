# User stories — Katch

## Escopo aprovado

Desktop Windows e Linux com Tauri 2, TypeScript e CSS, sem framework de interface. Tema escuro, linhas elegantes, profundidade por ponto de fuga e transições discretas. Fluxo principal: colar link, escolher qualidade opcionalmente e baixar. **Maior disponível** é o padrão, sem limite de resolução; as demais opções são tetos, não garantia de resolução exata. Um vídeo por vez, MP4 na pasta Downloads.

O motor compartilhado é yt-dlp com ffmpeg. Cada plataforma possui módulo próprio. Não criar arquitetura de plugins, configurações avançadas, fila ou camadas sem necessidade.

## Ordem de execução

| História | Objetivo | Tasks |
| --- | --- | --- |
| US-01 — concluída | Executar a base desktop | T01 |
| US-02 — concluída | Usar uma interface simples e elegante | T02 |
| US-03 — concluída | Baixar vídeos do YouTube | T03, T04 |
| US-04 — encerrada | Instalar e validar nos dois sistemas | T05 |
| US-05 — concluída | Baixar vídeos do TikTok | T06 |
| US-06 — concluída | Baixar vídeos do Twitter/X | T07 |
| US-07 — cancelada | Reddit removido do escopo a pedido do usuário | T08 |

MVP: US-01 a US-04. Plataformas adicionais: US-05 e US-06. A US-07 foi cancelada.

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

US-01: em 29/12/2026, `npm ci`, `npm run build`, `npm run tauri info` e `cargo test` (6 testes) passaram no Linux. Em execução anterior, o app de desenvolvimento iniciou e o build nativo gerou DEB, RPM, AppImage e tar.gz Pacman. A validação da base no Windows foi informada pelo usuário, sem detalhes dos comandos. A instalação dos pacotes e o download real em ambos os sistemas permanecem para validação nas histórias correspondentes.

US-02: em 29/12/2026, o build web passou após a atualização visual e o ajuste de foco. O usuário confirmou a interface no Windows e no Linux, incluindo os pontos solicitados de tamanho da janela, teclado e estados de download.

US-03: em 29/12/2026, o build web, a verificação de formatação Rust e 7 testes Rust passaram no Linux. O usuário confirmou os testes de download autorizado no Windows e Linux, incluindo MP4, áudio, resolução, destino e recuperação após falha pela interface. Versões e resultados detalhados desses testes manuais não foram informados.

US-04: encerrada a pedido do usuário após confirmação de validação no Windows. O usuário também confirmou o teste do pacote 0.2.0 no Kubuntu; detalhes da desinstalação não foram informados. O workflow da versão 0.2.0 foi concluído e publicou os artefatos para Windows e Linux.

US-05: em 29/12/2026, build web, formatação e 14 testes Rust passaram no Linux, incluindo regressões de YouTube e Twitter/X. O usuário confirmou a validação solicitada de downloads autorizados do TikTok no Windows e Linux, com links normais e curtos e reprodução com áudio quando disponível. Resultados detalhados não foram informados.

US-06: o usuário confirmou a validação das plataformas restantes; os detalhes dos testes de Twitter/X não foram informados. A US-07 foi cancelada e sua implementação removida a pedido do usuário.
