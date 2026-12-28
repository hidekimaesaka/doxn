# doxn

App desktop em Tauri 2, TypeScript e CSS. Cole um link do YouTube, escolha um limite de qualidade se quiser e clique em **Baixar**. O padrão, **Maior disponível**, não impõe limite de resolução. O vídeo é salvo em MP4 na pasta Downloads do sistema. A barra de atividade indica que o download ou a preparação do arquivo está em andamento.

## Executar

Use Node.js 22.12+ e instale os [pré-requisitos do Tauri para seu sistema](https://v2.tauri.app/start/prerequisites/), incluindo Rust e, no Linux, WebKitGTK 4.1. Para baixar, o app precisa encontrar `yt-dlp` atualizado e `ffmpeg` no `PATH`. Para suporte completo do YouTube, siga também as orientações do [yt-dlp sobre JavaScript](https://github.com/yt-dlp/yt-dlp/wiki/EJS).

```sh
npm ci
npm run tauri dev
```

`npm run dev` abre apenas a prévia web. `npm run build` valida o TypeScript e compila a interface. Para gerar o pacote nativo, execute `npm run tauri build` no sistema de destino; as ferramentas de download não são incluídas no pacote.

## Estrutura e plano

- `index.html` e `src/ui/`: tela, estilos e chamada ao comando desktop.
- `src-tauri/src/downloads.rs`: qualidade, execução do yt-dlp, destino e retorno para a interface.
- `src-tauri/src/providers/youtube.rs`: reconhecimento e normalização de links de vídeo, Shorts e lives do YouTube.
- Próxima validação: testar um download completo em Windows e Linux, tanto na maior qualidade quanto com limite; verificar resolução, áudio e destino do arquivo.
- Próximas plataformas: adicionar TikTok, Twitter/X e Reddit em módulos próprios dentro de `providers/`, um por vez. Quando entrar o segundo, centralizar a seleção de provedor em `providers/mod.rs`, mantendo o comando e a tela comuns.
