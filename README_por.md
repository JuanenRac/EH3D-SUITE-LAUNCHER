<!-- =============================================================================
EH3D-SUITE-LAUNCHER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-SUITE-LAUNCHER banner" width="100%">
</p>

# 📖 EH3D-SUITE-LAUNCHER

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | 🇵🇹 <b>Português</b></p>

### O centro da EH3D Fabrication Suite: encontra os programas, arranca-os e guarda o ficheiro de projeto

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.1.8-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Verificação de honestidade - o que funciona hoje:** uma biblioteca Rust e um programa de linha de comandos (`eh3d-launcher`) com 298 testes que correm num computador: encontra os programas da suíte pelos seus manifestos, arranca-os e volta a arrancá-los se falharem, guarda os projetos recentes e escreve e verifica o ficheiro de projeto com o SHA-256 de cada ficheiro. Uma janela (`eh3d-launcher-gui`, compilada com a funcionalidade `gui`) está escrita e a sua lógica está testada, mas não foi vista num ecrã; nada foi experimentado numa máquina e nada foi verificado com uma coleção de ficheiros reais.

---

> **Estado de segurança:** este programa não controla nenhuma máquina e não é um sistema de segurança. O que produz deve ser verificado por uma pessoa antes de se executar algo numa máquina; nada disto correu em hardware real.


## 📋 Num relance

| | |
|---|---|
| Versão | `0.1.8` |
| Maturidade | Funcional |
| Testes | 298 |
| Tecnologias | Rust |
| Em hardware real | Não experimentado: nada disto correu numa máquina |

**Ir para:** [Visão geral](#-visão-geral) · [Arquitetura](#-arquitetura) · [Início rápido](#-início-rápido) · [Testes](#-testes) · [Estrutura](#-estrutura-do-repositório) · [Relacionados](#-projetos-relacionados)

## 🚦 Estado do projeto

Cada linha é uma parte deste repositório e a luz diz até onde chega hoje. É escrita com o que o repositório consegue demonstrar (testes, compilações, execuções), não com o que está previsto.

🟢 Feito e verificado · 🟡 Funciona, com limites conhecidos · 🟠 Feito a meio ou ainda por verificar · 🔴 Por fazer ou a não funcionar

| Área | Estado | O que significa aqui |
|---|---|---|
| Núcleo | 🟡 | encontra os programas da suíte pelos seus manifestos, arranca-os e volta a arrancá-los se falharem, guarda os projetos recentes e escreve e verifica o ficheiro de projeto com o SHA-256 de cada ficheiro; testado num computador com entradas normais e danificadas, não com uma coleção de ficheiros reais. |
| Linha de comandos | 🟡 | `eh3d-launcher` executa as mesmas funções da biblioteca e imprime o resultado; cada erro volta como mensagem e código de saída diferente de zero. |
| Testes | 🟡 | 298 testes passam (`cargo test`), com casos normais, casos-limite e entradas danificadas, e um programa simulado que falha, é iniciado de novo, espera mais de cada vez e acaba abandonado. |
| Segurança | 🟡 | Rust seguro e simples (`forbid(unsafe_code)`): nada entra em pânico com os ficheiros recebidos e um valor mau é um erro com o seu motivo; sem revisão independente. |
| Janela | 🟠 | Escrita (egui, `--features gui`, programa `eh3d-launcher-gui`): os projetos recentes, abrir ou criar um projeto, adicionar e remover os seus ficheiros com as verificações da linha de comandos e os programas da suíte com um botão para iniciar cada um; a sua lógica está testada, mas ainda não foi vista num ecrã. Também guarda um projeto em arquivo, mostra o seu histórico e retira entradas da lista de recentes. |
| Hardware real | 🔴 | Não experimentado: nada disto foi executado numa máquina. |
| Documentação | 🟡 | README em oito idiomas, o registo de alterações e as duas imagens desenhadas a partir de `docs/`. |

## 🎯 Visão geral

* **Versões publicadas e instalação** (`src/releases.rs`, `src/install.rs`): com a verificação ligada, `updates` diz que programas têm uma versão nova e `install NAME --yes` instala um. Um pacote só é aceite com o registo assinado da sua versão (`eh3d-release.json` e `eh3d-release.json.sig`) e o SHA-256 que este indica; cada versão vai para uma pasta própria, nada é executado nem substituído. `launch` inicia um programa instalado quando não há nenhum compilado.
* **O registo** (`src/registry.rs`): cada repositório da suíte diz o que é no seu `eh3d.project.json`; o launcher lê-os, salta os danificados indicando o motivo e diz que programas estão compilados.
* **O lançador** (`src/launch.rs`): arranca um programa da suíte e, se terminar com erro, volta a arrancá-lo até duas vezes com uma espera que duplica; um programa que termina bem é deixado em paz.
* **O ficheiro de projeto** (`src/project.rs`, `.eh3dlist`): o nome, os ficheiros do trabalho com o seu tipo e SHA-256 e o zero de trabalho; ao ler recusa caminhos que saem do projeto e migra o primeiro formato. Um zero de trabalho que não sejam dois números é recusado e o ficheiro fica como está. **Projetos recentes** (`src/recent.rs`) guarda os dez últimos.
* **O projeto como arquivo** (`src/archive.rs`, `.eh3d`): o projeto com os seus ficheiros. `new-project` escreve-o, `add-layer` e `remove-layer` guardam-no de imediato (um ficheiro de outra pasta é primeiro copiado para a pasta de trabalho `NAME_files`) e `save` escreve essa pasta apenas no ramo `manufacturing/`, mantendo o que o arquivo diz de cada ficheiro e todos os outros ramos. Um ficheiro alterado pede `--accept-changes`, um trabalho alterado entretanto por outro programa não é substituído sem `--replace-job`, e `verify` e `info` dizem se a pasta e o arquivo contêm o mesmo trabalho. O histórico (`src/history.rs`) é guardado junto aos projetos recentes.
* **Fabrico local, sem servidor** (`src/fabrication.rs`): para um projeto `.eh3d`, os seus ramos de fabrico, um pacote novo e assinado para a fábrica conforme o perfil, a assinatura do projeto e a importação dos resultados devolvidos, com `eh3d-launcher fabrication ...` ou a secção da janela. Os passos são os do `eh3d-project` do EH3D-COMMON e dão os mesmos bytes. Nada é escrito sem ter sido mostrado antes; experimentado apenas com projetos inventados, não com uma fábrica.
* **Procura e reinício:** o binário de um programa encontra-se pelo nome `[[bin]]` do seu `Cargo.toml` (`eh3d-camdebug`, `eh3d-pnp`...), e um programa que o operador terminou de propósito (um sinal) ou que recusou os seus argumentos (código de saída 1 ou 2) não é reiniciado: só uma falha grave é.
* **A janela** (`src/window.rs`, `src/gui.rs`; `--features gui`, programa `eh3d-launcher-gui`): os projetos recentes, abrir ou criar um projeto, adicionar e remover os seus ficheiros com as mesmas verificações de `add-layer` e os programas da suíte com um botão que inicia cada um com o projeto. O estado, as ações, as definições e as palavras são código simples com testes; o desenho é fino. Escrita, ainda não vista num ecrã.
* **Versões instaladas e atualizações:** `retire` (ou o botão da janela, depois de uma pergunta) move uma versão instalada para a pasta `.trash` dos programas instalados e não apaga nada; `installs` mostra o que foi instalado e retirado; com `updater = CAMINHO_COMPLETO` em `launcher.cfg`, `update` (ou o botão junto a um programa, depois de uma pergunta) executa o EH3D-UPDATER para esse projeto e mostra o que ele disse. Não experimentado com o atualizador real.

## 🧩 Papel no EH3D

EH3D-SUITE-LAUNCHER é um programa da EH3D Fabrication Suite. Funciona como biblioteca, como linha de comandos e, compilado com a funcionalidade `gui`, como janela (`eh3d-launcher-gui`) com o aspeto que os outros programas da suíte partilham. Lê e escreve ficheiros simples, por isso pode ser usado sozinho ou entre os outros programas.

## 🏛️ Arquitetura

<p align="center">
  <img src="images/architecture.svg" alt="Arquitetura de EH3D-SUITE-LAUNCHER: quem o usa, o que contém e de que depende" width="100%">
</p>


Como as partes deste repositório se encaixam: quem o usa, o que contém e de que depende. A imagem é desenhada a partir de `docs/architecture.json` e verificada com o código.

## 🖼️ Capturas de ecrã

<p align="center">
  <img src="images/screens/suite-launcher-01-window.png" alt="a janela com o projeto de exemplo e os programas da suite" width="100%">
</p>

<p align="center"><em>A janela com o projeto de exemplo de `examples/` e uma área de trabalho com os manifestos dos programas da suite (nenhum compilado). A imagem foi escrita pelo modo de imagem (`--shot`) do programa publicado.</em></p>

## ✨ Funcionalidades

* **Biblioteca e linha de comandos:** cada comando de `eh3d-launcher` é uma função da biblioteca, por isso outro programa da suíte pode chamá-la sem lançar um processo.
* **Testes com entradas danificadas:** os testes também dão ficheiros vazios, lixo, números enormes e ficheiros cortados, e nenhum pode entrar em pânico.
* **Sem adivinhar:** um valor sem sentido é um erro que diz qual e porquê, nunca um resultado que apenas parece certo.
* **Limite de tamanho dos ficheiros que lê:** os manifestos dos repositórios e a lista de projetos recentes só são lidos se não forem maiores do que `max_file_mib` de `launcher.cfg` (16 MiB por predefinição, de 1 a 1024), na linha de comandos e na janela, e o próprio `launcher.cfg` até 1 MiB; um manifesto demasiado grande é ignorado com o código `file_too_large` e o seu nome como qualquer outro manifesto danificado, `eh3d-launcher recent` termina com esse código se a lista for demasiado grande e a janela arranca com a lista vazia. Os outros códigos são `file_unreadable` e `file_not_text`.
* **Sem código unsafe:** `#![forbid(unsafe_code)]` na biblioteca e no programa.
* **Listas e projetos mais seguros:** o caminho de uma camada não pode ser `.`, um nome que o Windows recusa (`CON`, `AUX`, `COM1`...) nem terminar em ponto ou espaço, duas camadas que só diferem nas maiúsculas são uma só, a lista de recentes guarda o caminho completo de um ficheiro que existe e duas execuções ao mesmo tempo (`recent`, `add-layer`) não perdem a alteração uma da outra porque o ficheiro fica bloqueado enquanto muda; uma camada é calculada em blocos de 64 KiB antes de bloquear a lista do projeto e um programa terminado por um sinal é dito como tal e não como uma falha.

## 🔒 Segurança e proteção

| Ameaça | Defesa |
|---|---|
| Um ficheiro danificado, cortado ou vazio | sem pânico: os testes cortam uma entrada válida em cada posição e dão lixo |
| Um número sem sentido (negativo, não finito, absurdamente grande) | recusado com um erro que nomeia o valor; nada é arredondado para algo plausível |
| Uma transferência que não é o que foi publicado | o registo da versão tem de ter uma assinatura válida da chave EH3D e indicar este programa, versão, pacote, tamanho e SHA-256; se faltar ou divergir algo, nada é instalado |
| Uso inseguro de memória | Rust seguro e simples com `forbid(unsafe_code)` |

**O que não é defendido:** um resultado produzido sem erros não é um resultado verificado. Nada aqui conhece os limites de uma máquina e o programa não teve revisão independente. Comunique uma vulnerabilidade em privado (ver [SECURITY.md](SECURITY.md)).

## 🔌 Interfaces

A biblioteca é `eh3d_suite_launcher` (`use eh3d_suite_launcher::...`); a linha de comandos é `eh3d-launcher`. Os comandos são estes; cada um imprime o resultado na saída padrão e comunica um erro na saída de erros com um código de saída diferente de zero: 1 se o trabalho falhou (por exemplo um ficheiro que não se consegue ler) e 2 se a linha de comandos foi mal utilizada (um comando ou uma opção desconhecidos, ou algo de que um comando precisa e que falta). A rede só é usada por `updates` e `install`, e apenas quando o `launcher.cfg` diz `check_updates = on` (ou a caixa da janela está marcada); está desligada de origem. Um projeto danificado é uma falha do trabalho (1). A ajuda, os resultados e as recusas saem nos oito idiomas (`language` do `launcher.cfg`, ou o do sistema).

```text
eh3d-launcher list [--workspace DIR] [--all]     the programs found (--all also lists firmware, services and apps)
eh3d-launcher launch NAME [-- ARGS...]           start a program of the suite, again up to 2 times if it crashes
eh3d-launcher new-project FILE.eh3d NAME         a new project: an archive with its files (FILE.eh3dlist writes a plain list)
eh3d-launcher add-layer PROJECT LAYER            add a file (an archive copies a file of another folder and is saved)
eh3d-launcher remove-layer PROJECT LAYER         take a file out of the project (the file itself is not deleted)
eh3d-launcher verify PROJECT                     check that the files are there and unchanged (and saved, for an archive)
eh3d-launcher info PROJECT                       the name, the files and the work zero
eh3d-launcher open FILE.eh3d                     work on an archive: its files are unpacked beside it into NAME_files the first time
eh3d-launcher save FILE.eh3d [--accept-changes] [--replace-job]   write NAME_files back into the archive
eh3d-launcher pack LIST.eh3dlist ARCHIVE.eh3d    put a project list and its files into a new archive
eh3d-launcher unpack ARCHIVE.eh3d DIR            write the files of an archive into DIR with project.eh3dlist (nothing is overwritten)
eh3d-launcher recent [add FILE | remove FILE | clear]   show or change the recent projects
eh3d-launcher history [PROJECT]                  what was done with the projects, the newest first
eh3d-launcher updates                            the published versions of the programs (needs check_updates = on)
eh3d-launcher installed                          the programs installed from the releases
eh3d-launcher install NAME [--yes]               install the latest release, checked against its signed record
eh3d-launcher retire NAME VERSION [--yes]        mover uma versão instalada para a reciclagem (nunca é apagada)
eh3d-launcher installs                           o que foi instalado e retirado
eh3d-launcher update NAME [--yes]                atualizar um programa com o EH3D-UPDATER (precisa de updater = CAMINHO_COMPLETO)
eh3d-launcher fabrication list FILE.eh3d         the branches of manufacture of a project
eh3d-launcher fabrication profiles               the profiles of a package for manufacture
eh3d-launcher fabrication export FILE OUT --profile NAME [--key KEYFILE] [--yes]   a signed package for a factory
eh3d-launcher fabrication sign FILE --key KEYFILE   sign the whole project
eh3d-launcher fabrication import FILE RESULTS [--pubkey KEY.pub] [--yes]   import the results of a factory
eh3d-launcher help                               the help, also --help or -h after a command
eh3d-launcher-gui [--shot FILE.png ...]          the window (a build with --features gui)
```

## ⚙️ Configuração

O ficheiro de configuração é `launcher.cfg`, na pasta do lançador, lido por `launch` e pela janela: a sua linha `workspace = CAMINHO_COMPLETO` é a pasta de onde se iniciam os programas (só os programas conhecidos da suíte), e as linhas opcionais `language`, `max_restarts`, `backoff_ms`, `window_width` e `window_height` fixam o idioma da janela, quantas vezes se volta a iniciar um programa que falhou, o tempo de espera e o tamanho da janela. `launcher.cfg.example` lista cada chave com o valor por omissão e os limites. Para além disso, o que a pessoa escolhe é dado como argumentos da linha de comandos (ver Interfaces) e cada valor por omissão está escrito na ajuda do comando (`eh3d-launcher help`). Os limites de um valor são constantes com nome no código, cobertas por testes. As linhas `check_updates = on` (desligada de origem) e `install_dir = CAMINHO_COMPLETO` (por omissão: a pasta `apps` do lançador) governam as versões publicadas. A linha `updater = CAMINHO_COMPLETO` (nenhuma por omissão) indica o programa do EH3D-UPDATER que `update` pode executar.

## 🚀 Início rápido

Precisa de uma cadeia de ferramentas Rust estável (1.95 ou mais recente). O repositório EH3D-COMMON tem de estar clonado ao lado deste: os crates partilhados são lidos de lá por caminho.

```bash
cargo build --release
cargo test
cargo run --release -- list --workspace ..
cargo run --release -- fabrication profiles
# a janela (precisa da funcionalidade gui)
cargo build --release --features gui
cargo run --release --features gui --bin eh3d-launcher-gui
cargo run --release --features gui --bin eh3d-launcher-gui -- --shot screen.png --open examples/workspace --open examples/demo/demo.eh3dlist   # a picture of the window
```

Para tirar uma captura da janela sem a abrir à mão, execute-o com `--shot FICHEIRO.png` (também `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`): abre-se com esse tamanho, guarda o PNG, não guarda definições e fecha-se sozinho (código de saída 0 se o ficheiro foi escrito, 1 se não, 2 se os argumentos estiverem errados).

## 🧪 Testes

O conjunto tem 298 testes (`cargo test`, executados em Windows e Linux no CI). Verificam os casos normais, os casos-limite e as entradas danificadas: ficheiros vazios, lixo e ficheiros cortados nunca provocam pânico. O CI executa ainda `cargo fmt --check`, `cargo clippy` (também com `--features gui`) com avisos como erros e `python -I tools/ci_validate.py`.

## 🏗️ Compilação e publicação

A versão está em `Cargo.toml` e em `eh3d.project.json`; cada versão tem a sua entrada em [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilam o programa, `test.bat` / `test.sh` executam os testes e `run.bat` / `run.sh` executam-no com um exemplo. As versões são publicadas no GitHub.

### Transferências

Cada versão traz o programa de linha de comandos e a janela para Windows (64 e 32 bits), Linux (64 bits) e macOS (Apple silicon e Intel), como `<nome>-<versão>-<sistema>.zip` (Windows) ou `.tar.gz` com os dois programas, a licença, o readme, o ícone e `launcher.cfg.example`. Os ficheiros são construídos pelo GitHub Actions listados com o seu SHA-256 em `eh3d-release.json` e assinados com a chave da EH3D (o ficheiro `.sig` ao lado de cada um). Para verificar uma transferência, compare o seu hash com o ficheiro `.sha256` ao lado (`sha256sum -c`). Cada versão tem também um ficheiro `SHA256SUMS` com o SHA-256 de todos os seus ficheiros (`sha256sum -c --ignore-missing SHA256SUMS`); as versões publicadas antes de este ficheiro ser acrescentado não o têm.

## 📂 Estrutura do repositório

<p align="center">
  <img src="images/repository-structure.svg" alt="Estrutura do repositório EH3D-SUITE-LAUNCHER" width="100%">
</p>

<details>
<summary>Versão em texto da árvore</summary>

```text
EH3D-SUITE-LAUNCHER/
├── src/
│   ├── archive.rs                               um projeto e os seus ficheiros empacotados num arquivo .eh3d e desempacotados
│   ├── browse.rs                                a lista de ficheiros da janela que abre um ficheiro
│   ├── cli_text.rs                              a ajuda e as frases da linha de comandos nos oito idiomas
│   ├── fab_cli.rs                               os comandos fabrication da linha de comandos
│   ├── fab_text.rs                              as frases do fabrico local nos oito idiomas
│   ├── fab_window.rs                            a secção de fabrico local da janela, sem ecrã
│   ├── fabrication.rs                           fabrico local: ramos, pacote por perfil, assinatura e resultados
│   ├── gui.rs                                   a janela (egui, com a funcionalidade gui): desenha o estado e transmite o que a pessoa faz
│   ├── gui_main.rs                              a janela como programa à parte, sem consola no Windows
│   ├── history.rs                               o que foi feito com os projetos, o mais recente primeiro
│   ├── install.rs                               os programas instalados a partir das versões publicadas, uma pasta por versão
│   ├── lang.rs                                  as palavras da janela nos oito idiomas
│   ├── launch.rs                                arrancar um programa e voltar a arrancá-lo se falhar
│   ├── limit.rs                                 ficheiros lidos com limite de tamanho, um código por recusa
│   ├── lib.rs                                   a biblioteca: o que cada comando usa
│   ├── main.rs                                  a linha de comandos
│   ├── project.rs                               a lista do projeto: os ficheiros com tipo e SHA-256
│   ├── recent.rs                                a lista de projetos recentes, o mais novo primeiro
│   ├── registry.rs                              os programas da suite, encontrados pelos manifestos
│   ├── releases.rs                              as versões publicadas, verificadas com o registo assinado
│   ├── settings.rs                              as definições de launcher.cfg: idioma, reinícios e tamanho da janela
│   ├── shot.rs                                  o modo de captura da janela (--shot): os seus argumentos, lidos e verificados sem ecrã
│   ├── sshsig.rs                                a verificação da assinatura OpenSSH da chave das versões
│   ├── store.rs                                 a parte da janela sobre versões publicadas e programas instalados
│   ├── updater.rs                               as chamadas ao EH3D-UPDATER (só com updater = CAMINHO_COMPLETO)
│   └── window.rs                                o estado da janela sem ecrã: programas, projetos, ficheiros e arranque
├── tests/
│   ├── fabrication.rs                           testes do fabrico local, contra o eh3d-project quando indicado
│   ├── launcher.rs                              testes da biblioteca e da linha de comandos
│   ├── project_archive.rs                       testes do projeto em arquivo, do histórico e da linha de comandos
│   ├── releases.rs                              testes das versões publicadas e da instalação, contra um servidor deste computador
│   ├── read_limit.rs                            testes do limite de tamanho dos ficheiros lidos
│   ├── shot_sample.rs                           testes dos exemplos na janela de uma captura
│   └── reqs.rs                                  testes do registo de requisitos
├── examples/
│   ├── workspace/                               manifestos de exemplo de programas da suite, para mostrar na janela de uma captura
│   └── demo/                                    uma lista de projeto de exemplo com três ficheiros e as suas somas de verificação
├── docs/
│   ├── architecture.json                        dados da imagem de Arquitetura
│   ├── NOT_YET.md                               boas ideias fora desta versão, com o porquê e o quando
│   ├── REQUIREMENTS.md                          o registo de requisitos: estado, evidência e teste de cada um
│   ├── SCOPE.md                                 para que serve, o que não fará e o que nunca decide
│   ├── STATUS.md                                o que existe, o que falta e o que continua em aberto
│   └── structure.json                           dados da imagem de Estrutura
├── tools/                                       verificação da CI e do README e ferramentas de imagens
├── images/                                      banner e as imagens de Arquitetura e Estrutura do repositório
├── .github/                                     fluxos de CI e de publicação, modelos de issues e pull requests
├── eh3d.project.json                            manifesto: versão, papel, maturidade e comando de compilação
├── Cargo.toml Cargo.lock                        o workspace e as suas dependências fixadas
├── rust-toolchain.toml                          a toolchain de Rust fixada
├── CHANGELOG.md                                 o que mudou em cada versão
├── AGENTS.md                                    as regras para quem altera o repositório
├── SECURITY.md SUPPORT.md                       como comunicar uma vulnerabilidade e onde perguntar
├── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   como contribuir, o código de conduta e a licença
└── launcher.cfg.example                         todas as definições de launcher.cfg com o valor predefinido
```

</details>

## 🗺️ Roteiro e limites conhecidos

**Limites conhecidos hoje**

* A janela está escrita e a sua lógica está testada, mas ainda não foi vista num ecrã.
* Não foi experimentado numa máquina nem com uma coleção de ficheiros reais e não teve revisão independente.
* Ainda não descobre máquinas na rede nem atualiza nada sozinho (verificar e instalar é pedido por uma pessoa; o EH3D-UPDATER atualiza o servidor e os seus nós); a instalação a partir de versões reais ainda não foi experimentada. O projeto é um arquivo `.eh3d` trabalhado na pasta ao lado; nenhum outro programa da suíte foi experimentado com um arquivo escrito pelo lançador, e só foi experimentado com ficheiros inventados. Um `.eh3dlist` é um ficheiro JSON que apenas aponta para os ficheiros.

**A seguir**

* Descobrir as máquinas da oficina na rede e experimentar a instalação das versões publicadas em cada sistema.
* Ver a janela num ecrã de cada sistema e ajustar o que se encontrar.
* Experimentá-lo com ficheiros reais e com os outros programas da suíte.

## 🌍 Idiomas

O README e os textos existem em inglês, espanhol, francês, italiano, alemão, chinês, japonês e português europeu.

## 🔗 Projetos relacionados

* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): o contentor de projeto e os tipos partilhados da suíte
* [EH3D-UPDATER](https://github.com/JuanenRac/EH3D-UPDATER): o atualizador da suíte
* [EH3D-DRILLPRO](https://github.com/JuanenRac/EH3D-DRILLPRO): o programa de furação
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): o programa de fresagem de contorno
* [EH3D-BUNGARD-GUI](https://github.com/JuanenRac/EH3D-BUNGARD-GUI): a janela das máquinas Bungard
* [EH3D-PHOENIX-CNC](https://github.com/JuanenRac/EH3D-PHOENIX-CNC): o programa de controlo de máquina

## 📚 Documentação

* [Registo de alterações](CHANGELOG.md)
* [Âmbito](docs/SCOPE.md): para que serve o programa, o que não fará e o que nunca decide.
* [Requisitos](docs/REQUIREMENTS.md): o registo das capacidades, o estado de cada uma e o teste que a mostra.
* [Estado](docs/STATUS.md): o que existe, o que falta e o que continua em aberto.
* [Ainda não](docs/NOT_YET.md): boas ideias que ficam fora desta versão.
* [Regras para alterar o repositório](AGENTS.md): as regras para quem altera o repositório.
* [Dados de arquitetura e estrutura](docs/architecture.json): os dados a partir dos quais as duas imagens são desenhadas.

## 🤝 Contribuir e comunidade

* Antes de um pull request execute `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` e `python -I tools/ci_validate.py`: tudo tem de passar. Veja [CONTRIBUTING.md](CONTRIBUTING.md) e o [código de conduta](CODE_OF_CONDUCT.md).
* O README existe em oito idiomas: uma alteração ao texto faz-se nos oito ficheiros, e as duas imagens são desenhadas a partir de `docs/architecture.json` e `docs/structure.json` por `tools/make_architecture.py` e `tools/make_structure.py`.
* Comunique uma vulnerabilidade em privado: [SECURITY.md](SECURITY.md). Perguntas, ideias e relatos: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENÇA

Software: GPL-3.0-or-later. Ver [LICENSE](LICENSE). Os projetos de hardware da suite usam a CERN OHL-S.
