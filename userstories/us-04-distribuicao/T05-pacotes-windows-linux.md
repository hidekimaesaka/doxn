# T05 — Gerar e validar pacotes para Windows e Linux

**Status:** IN_PROGRESS
**História:** Como usuário, quero instalar e abrir o Katch sem usar o servidor de desenvolvimento.
**Dependências:** T01, T02, T03 e T04.
**Referências:** escopo em `../README.md`; `../../README.md`.

## Objetivo e contexto

Validar o MVP empacotado nos dois sistemas, com limitações e dependências externas explícitas.

## Arquivos e implementação

- Revisar `src-tauri/tauri.conf.json`, ícones e instruções do `README.md`.
- Gerar pacote em cada sistema-alvo e corrigir somente problemas de distribuição.
- Testar instalação, abertura, download autorizado e desinstalação em ambiente de teste.
- Confirmar descoberta de yt-dlp e ffmpeg pelo app aberto pelo menu, não só pelo terminal.
- Documentar versões, formato gerado, pré-requisitos e ausência de assinatura quando aplicável.
- Manter ferramentas externas como dependências documentadas; empacotá-las exige decisão posterior.

## Restrições e fora de escopo

Sem publicação em lojas, assinatura paga, atualização automática ou CI obrigatória. Não declarar suporte validado sem testar naquele sistema.

## Aceite e testes

- [ ] Pacotes Windows e Linux gerados nos respectivos ambientes.
- [ ] App instalado abre sem servidor Vite.
- [ ] Download completo funciona em ambos os pacotes.
- [ ] Dependências ausentes têm instrução clara.
- [ ] README permite reproduzir instalação e build.

Comandos em cada sistema: `npm ci`, `npm run build`, `npm run tauri build`. Registrar caminho dos artefatos e testes manuais.

## Progresso, evidências e restante

Linux: build e criação de DEB/RPM/AppImage/Pacman validados. Workflow `.github/workflows/release.yml` prepara CI Windows para MSI/NSIS e publicação dos bundles. Não houve compilação Windows local nem install test de pacotes. Ferramentas yt-dlp/ffmpeg permanecem externas.

**Restante:** rodar CI de release, verificar os artefatos Windows/Linux publicados e testar abertura/download do pacote Windows e de um pacote Linux.

**Definição de pronto:** evidências dos dois sistemas registradas e limitações documentadas.
