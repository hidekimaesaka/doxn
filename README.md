# Katch

![Tela inicial do Katch, com campo de URL, opções de formato e a Kali](docs/katch-tela-inicial.png)

App desktop em Tauri 2, TypeScript e CSS. Pré-visualize links do YouTube, TikTok ou de publicações públicas do Twitter/X e adicione um ou vários à fila para salvar em MP4 na pasta escolhida. O padrão de qualidade, **Maior disponível**, não impõe limite de resolução. O modo Áudio oferece M4A e MP3; Personalizado também permite vídeo MKV.

> [!IMPORTANT]
> **O Katch é mantido ativamente e tem atualização automática!**
>
> Para receber novas versões automaticamente, escolha **AppImage no Linux** ou o instalador **`.exe` (NSIS) no Windows**. O instalador **`.msi` não tem atualização automática**.

[![Baixar para Windows](https://img.shields.io/badge/Baixar-Windows%20%28NSIS%29-0078D4?style=for-the-badge&logo=windows)](https://github.com/hidekimaesaka/katch/releases/latest)
[![Baixar AppImage](https://img.shields.io/badge/Baixar-Linux%20AppImage-FCC624?style=for-the-badge&logo=linux&logoColor=black)](https://github.com/hidekimaesaka/katch/releases/latest)
[![Baixar DEB](https://img.shields.io/badge/Baixar-Linux%20DEB-A81D33?style=for-the-badge&logo=debian)](https://github.com/hidekimaesaka/katch/releases/latest)

Os botões levam à última release: escolha o arquivo correspondente ao seu sistema. No Windows, baixe **`katch_<versão>_x64-setup.exe`**, e não o `.msi`, para ter auto-update. O `.deb` é atualizado manualmente. A versão 0.2.0 não possui updater e precisa ser atualizada manualmente para uma versão compatível pela primeira vez.

## Como funcionam as atualizações

1. **Publicação:** uma tag de versão inicia o GitHub Actions, que compila os pacotes Linux e Windows, assina os artefatos de atualização e publica a release com o manifesto `latest.json`.
2. **Verificação:** ao iniciar em uma instalação AppImage ou NSIS compatível, o Katch consulta o manifesto da última release no GitHub e procura uma versão mais recente.
3. **Segurança e instalação:** o aplicativo aceita URLs de download apenas das releases HTTPS deste repositório. O updater do Tauri verifica a assinatura com a chave pública incorporada e valida a versão assinada antes de instalar. Após a instalação, o aplicativo reinicia.
4. **Falhas:** se não houver atualização ou se a consulta, o download ou a verificação falhar, o Katch abre a versão já instalada.

As ferramentas incluídas — yt-dlp, FFmpeg, FFprobe e Deno — acompanham as releases do Katch, em vez de serem substituídas separadamente em segundo plano. Um workflow semanal propõe novas versões por pull request; elas chegam aos usuários após revisão e publicação de uma nova release. DEB/RPM e MSI exigem atualização manual. Consulte [a documentação do updater](docs/updater.md) para detalhes e limitações.

No Twitter/X, são aceitos links HTTPS de publicações em `twitter.com`, `x.com` e suas variantes `www` e `mobile`, no formato `/usuario/status/ID`, inclusive links de vídeo específico terminados em `/video/N`. Sem vídeo especificado, se a publicação contiver mais de um, o aplicativo solicita somente a primeira entrada retornada pelo yt-dlp. Apenas publicações públicas acessíveis sem autenticação são suportadas; alterações ou restrições da plataforma podem impedir o download.

No TikTok, são aceitos links HTTPS individuais no formato `tiktok.com/@usuario/video/ID` e links curtos `vm.tiktok.com`, `vt.tiktok.com` e `tiktok.com/t/`. O aplicativo aceita apenas vídeos públicos disponíveis sem autenticação; perfis, lives e carrosséis não são suportados. A disponibilidade depende do TikTok e da versão do yt-dlp.

A fila executa uma transferência por vez. Porcentagem, velocidade e ETA referem-se à faixa que o yt-dlp está baixando e só aparecem quando informados. Pausar mantém os arquivos parciais; Retomar tenta continuar do mesmo ponto, mas a origem pode exigir reinício. Cancelar ou fechar a janela encerra a operação e descarta os temporários dessa transferência. O histórico de conclusões, os filtros do histórico e a qualidade padrão ficam no perfil local do aplicativo; o destino configurado fica nas configurações locais do Katch.

## Executar

Os instaladores do Katch incluem yt-dlp, FFmpeg, FFprobe e Deno: não é necessário instalá-los ou configurá-los separadamente. Os arquivos de licença e avisos das ferramentas acompanham o aplicativo. O acesso aos sites e, quando necessário, aos componentes oficiais EJS do yt-dlp continua exigindo internet; disponibilidade e restrições das plataformas podem mudar.

Para desenvolver ou compilar, use Node.js 22.12+ e instale os [pré-requisitos do Tauri para seu sistema](https://v2.tauri.app/start/prerequisites/), incluindo Rust e, no Linux, WebKitGTK 4.1. O build baixa as versões fixadas em `sidecars.json`, verifica seus checksums SHA-256 e prepara os executáveis para o alvo x86_64 de Linux ou Windows.

No Ubuntu/Debian, instale os pacotes nativos necessários com:

```sh
sudo apt update
sudo apt install build-essential curl wget file libssl-dev libayatana-appindicator3-dev librsvg2-dev patchelf libwebkit2gtk-4.1-dev unzip xz-utils
```

```sh
npm ci
npm run tauri dev
```

Para casos avançados, `KATCH_YT_DLP` e `KATCH_DENO` continuam permitindo substituir os executáveis incluídos (os nomes antigos `DOXN_YT_DLP` e `DOXN_DENO` também são aceitos). Não configure essas variáveis para usar as versões que acompanham o Katch.

`npm run dev` abre apenas a prévia web. `npm run build` valida o TypeScript e compila a interface. `cargo test --manifest-path src-tauri/Cargo.toml` executa os testes Rust. `npm run tauri build` gera o pacote nativo; no Linux há DEB, RPM, AppImage e tar.gz para Pacman. O workflow de release constrói DEB/AppImage no Linux e MSI/NSIS no Windows e publica os artefatos no GitHub Releases.

Para que o workflow proponha atualizações das ferramentas, habilite a criação de pull requests por GitHub Actions nas configurações do repositório. Antes de redistribuir, revise as licenças e a disponibilidade do código-fonte correspondente das ferramentas e bibliotecas incluídas, especialmente o FFmpeg GPL.

## Estrutura e plano

O plano detalhado, dividido em histórias e tasks, está em [`userstories/`](userstories/README.md).

- `index.html` e `src/ui/`: tela, estilos e chamada ao comando desktop.
- `src-tauri/src/downloads.rs`: qualidade, execução do yt-dlp, destino e retorno para a interface.
- `src-tauri/src/providers/youtube.rs`: reconhecimento e normalização de links de vídeo, Shorts e lives do YouTube.
- `src-tauri/src/providers/tiktok.rs` e `src-tauri/src/providers/twitter.rs`: validação de links das respectivas plataformas.
- Base desktop: no Linux, `npm ci`, `npm run build`, `npm run tauri info` e `cargo test --manifest-path src-tauri/Cargo.toml` passaram em 29/12/2026 (6 testes); anteriormente, o app de desenvolvimento iniciou e `npm run tauri build` gerou DEB, RPM, AppImage e tar.gz Pacman. A validação no Windows foi informada pelo usuário.
- Downloads de ponta a ponta no Windows e Linux, a validação no Windows e o teste do pacote no Kubuntu foram confirmados pelo usuário. Os detalhes da validação e da desinstalação não foram informados.
