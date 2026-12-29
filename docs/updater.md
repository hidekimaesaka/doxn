# Atualizações do Katch

O Katch consulta `latest.json` no GitHub Releases ao iniciar. O updater oficial do Tauri valida a assinatura e a versão assinada antes de instalar; a splash exibe somente o progresso informado pelo download. A consulta tem limite de 12 segundos e o download, de 600 segundos, considerando o tamanho das ferramentas incluídas. Em erro de consulta, download ou assinatura, o aplicativo abre a versão instalada sem tentar instalar o arquivo.

O fluxo automático é restrito a **AppImage no Linux e NSIS no Windows**. Pacotes DEB/RPM e instalações MSI devem ser atualizados pelo instalador ou gerenciador de pacotes. A detecção do NSIS usa a presença de `uninstall.exe` ao lado do executável; se não puder ser identificada, a atualização é ignorada. O instalador NSIS pode apresentar a interface passiva e tratar o reinício por conta própria. O identificador do app não muda, preservando o perfil local.

## Chaves e configuração inicial

1. Em uma máquina segura, gere o par com o CLI oficial:

   ```sh
   npm run tauri -- signer generate -w ~/.tauri/katch-updater.key
   ```

2. Guarde a **chave privada e sua senha** em um cofre seguro, com backup. Nunca as envie ao repositório, ao chat ou aos logs. A perda da chave impede atualizar as instalações já distribuídas com sua chave pública; a rotação exige planejamento específico.
3. No GitHub, em **Settings → Secrets and variables → Actions**, adicione os secrets `TAURI_SIGNING_PRIVATE_KEY` (conteúdo integral do arquivo privado, não o caminho local) e `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` (a senha, quando houver).
4. Na aba **Variables**, configure `KATCH_UPDATER_PUBLIC_KEY` com o conteúdo integral do arquivo `.pub` gerado. A chave pública não é secreta. Confirme que ela corresponde à chave privada e mantenha-a estável entre versões.

O CI falha se a chave pública ou privada não estiver configurada. Ele incorpora a chave pública na compilação e assina os instaladores. Uma compilação local sem `KATCH_UPDATER_PUBLIC_KEY` abre normalmente, mas **não verifica nem instala atualizações**. Nenhuma chave é criada ou distribuída automaticamente pelo projeto.

## Publicar

1. Atualize a mesma versão SemVer em `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` e na versão exibida pela interface; atualize `Cargo.lock` com `cargo test --manifest-path src-tauri/Cargo.toml`.
2. Execute `npm ci`, `npm run prepare:sidecars`, `npm run build`, `node --test scripts/create-update-manifest.test.mjs scripts/sidecar-metadata.test.mjs` e `cargo test --manifest-path src-tauri/Cargo.toml`.
3. Faça commit e envie uma tag correspondente, por exemplo `v0.3.0`. A tag deve corresponder à versão de `package.json`.
4. O workflow combina `src-tauri/tauri.updater.conf.json` com a chave pública em uma configuração gerada e ignorada pelo Git, compila em Windows e Linux, assina os artefatos, gera `latest.json` com as assinaturas e publica a release com NSIS, MSI, DEB e AppImage. Confira o resultado no GitHub Actions e os arquivos e assinaturas na release. O manifesto automático referencia **somente NSIS e AppImage**.

A release anterior `v0.2.0` não contém este updater ou sua chave e não pode se atualizar sozinha: é necessário instalar manualmente uma primeira versão compatível. A chave pública precisa estar definida **antes** da primeira distribuição com updater.

## Testes

Os testes locais sem assinatura de produção são `cargo test --manifest-path src-tauri/Cargo.toml`, `node --test scripts/create-update-manifest.test.mjs` e `npm run build`. Execute o aplicativo sem chave para verificar a inicialização de fallback. Logs ficam no diretório de logs da aplicação e no stdout quando disponível.

Em 29/12/2026, no Linux, foi usado um servidor local, uma chave descartável e um perfil isolado para exercitar: versão atualizada, servidor indisponível, conexão recusada, consulta sem resposta até o timeout, download interrompido, artefato adulterado e versão assinada divergente. Em todos os casos a janela principal abriu e a instalação de teste permaneceu intacta. Uma atualização válida substituiu apenas um executável ELF descartável, iniciou o novo executável e preservou um arquivo sentinela de dados. Esses testes não substituem a validação em instalações de produção.

Também foi gerado e assinado um AppImage real de teste `0.3.1` com chave descartável. Uma compilação debug `0.3.0`, com endpoint local, atualizou uma cópia isolada de um AppImage anterior, reiniciou no novo AppImage e abriu a janela principal; o arquivo sentinela do perfil permaneceu intacto. O endpoint HTTP local só é permitido em debug: esse teste não valida o transporte de produção pelo GitHub nem a instalação NSIS no Windows.

Para ensaios de ponta a ponta, use cópias descartáveis do AppImage e da instalação NSIS, perfil de usuário isolado e uma chave de teste própria. É necessário distribuir uma versão anterior com essa chave incorporada e uma release posterior assinada pela mesma chave. Teste sem rede, servidor indisponível, interrupção do download, assinatura adulterada, reinício e preservação de dados. Não use a chave de produção em testes descartáveis.

**Somente em builds Rust de debug**, `KATCH_TEST_UPDATE_ORIGIN=http://127.0.0.1:PORTA/` troca o endpoint para `latest.json` nessa origem local e permite artefatos na mesma origem. Builds de release ignoram essa variável e aceitam apenas URLs HTTPS de releases deste repositório. A assinatura e a versão assinada continuam obrigatórias no teste. Para testar AppImage, o ambiente precisa apontar `APPIMAGE` para uma **cópia descartável e gravável**, pois a instalação pode substituí-la; nunca aponte para a instalação pessoal. Uma instalação real e o reinício ainda precisam ser exercitados nos sistemas-alvo.
