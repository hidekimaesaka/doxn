# Ferramentas de terceiros incluídas no Katch

O Katch distribui executáveis separados dos seguintes projetos. As versões e os
endereços exatos estão no arquivo `sidecars.json` incluído nesta pasta.

- yt-dlp: https://github.com/yt-dlp/yt-dlp — licença em `yt-dlp-LICENSE.txt`;
  avisos de componentes de terceiros em `yt-dlp-THIRD_PARTY_LICENSES.txt`:
  https://github.com/yt-dlp/yt-dlp/blob/master/THIRD_PARTY_LICENSES.txt.
- Deno: https://github.com/denoland/deno — licença em `Deno-LICENSE.md`;
  informações adicionais: https://github.com/denoland/deno/blob/main/LICENSE.md.
- FFmpeg e FFprobe: binários GPL de https://github.com/FFmpeg-Builds/FFmpeg-Builds,
  compilados com `--enable-gpl --enable-version3`; licença em
  `FFmpeg-GPL-3.txt`. Código e instruções de compilação:
  https://github.com/FFmpeg-Builds/FFmpeg-Builds e https://github.com/FFmpeg/FFmpeg.
  A opção `-buildconf` do executável informa as bibliotecas e opções de compilação.

Cada projeto e seus componentes podem incluir avisos e obrigações adicionais.
