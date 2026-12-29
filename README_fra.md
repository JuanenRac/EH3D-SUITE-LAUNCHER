<!-- =============================================================================
EH3D-SUITE-LAUNCHER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-SUITE-LAUNCHER banner" width="100%">
</p>

# 📖 EH3D-SUITE-LAUNCHER

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | 🇫🇷 <b>Français</b> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Le centre de l'EH3D Fabrication Suite : trouve les programmes, les lance et garde le fichier de projet

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.1.7-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Vérification d'honnêteté - ce qui fonctionne aujourd'hui :** une bibliothèque Rust et un programme en ligne de commande (`eh3d-launcher`) avec 298 tests exécutés sur un ordinateur : trouve les programmes de la suite par leurs manifestes, les lance et les relance en cas d'échec, garde les projets récents et écrit et vérifie le fichier de projet avec le SHA-256 de chaque fichier. Une fenêtre (`eh3d-launcher-gui`, compilée avec la fonctionnalité `gui`) est écrite et sa logique est testée, mais elle n'a pas été regardée sur un écran ; rien n'a été essayé sur une machine et rien n'a été vérifié sur une collection de fichiers réels.

---

> **État de sécurité :** ce programme ne commande aucune machine et n'est pas un système de sécurité. Ce qu'il produit doit être vérifié par une personne avant tout essai sur une machine ; rien ici n'a fonctionné sur du matériel réel.


## 📋 En un coup d'œil

| | |
|---|---|
| Version | `0.1.7` |
| Maturité | Fonctionnel |
| Tests | 298 |
| Pile technique | Rust |
| Sur du matériel réel | Non essayé : rien ici n'a fonctionné sur une machine |

**Aller à  :** [Présentation](#-présentation) · [Architecture](#-architecture) · [Démarrage rapide](#-démarrage-rapide) · [Tests](#-tests) · [Structure](#-structure-du-dépôt) · [Liés](#-projets-liés)

## 🚦 État du projet

Chaque ligne est une partie de ce dépôt et le feu dit où elle en est aujourd'hui. Elle est écrite d'après ce que le dépôt peut montrer (tests, compilations, exécutions), pas d'après ce qui est prévu.

🟢 Fait et vérifié · 🟡 Fonctionne, avec des limites connues · 🟠 À moitié fait ou pas encore vérifié · 🔴 Pas fait ou ne fonctionne pas

| Domaine | État | Ce que cela veut dire ici |
|---|---|---|
| Cœur | 🟡 | trouve les programmes de la suite par leurs manifestes, les lance et les relance en cas d'échec, garde les projets récents et écrit et vérifie le fichier de projet avec le SHA-256 de chaque fichier ; testé sur un ordinateur avec des entrées normales et abîmées, pas avec une collection de fichiers réels. |
| Ligne de commande | 🟡 | `eh3d-launcher` exécute les mêmes fonctions que la bibliothèque et affiche le résultat ; chaque erreur revient sous forme de message et de code de sortie non nul. |
| Tests | 🟡 | 298 tests passent (`cargo test`), avec des cas normaux, des cas limites et des entrées abîmées, et un programme simulé qui plante, est relancé, attend plus longtemps à chaque fois et finit abandonné. |
| Sécurité | 🟡 | Rust sûr et simple (`forbid(unsafe_code)`) : rien ne panique sur les fichiers reçus et une mauvaise valeur est une erreur avec sa raison ; pas de revue indépendante. |
| Fenêtre | 🟠 | Écrite (egui, `--features gui`, programme `eh3d-launcher-gui`) : les projets récents, ouvrir ou créer un projet, ajouter et retirer ses fichiers avec les vérifications de la ligne de commande, et les programmes de la suite avec un bouton pour lancer chacun ; sa logique est testée, mais elle n'a pas encore été regardée sur un écran. Elle enregistre aussi un projet en archive, affiche son historique et retire des entrées de la liste des projets récents. |
| Matériel réel | 🔴 | Non essayé : rien ici n'a été exécuté sur une machine. |
| Documentation | 🟡 | README en huit langues, le journal des modifications et les deux images dessinées depuis `docs/`. |

## 🎯 Présentation

* **Versions publiées et installation** (`src/releases.rs`, `src/install.rs`) : la vérification activée, `updates` dit quels programmes ont une nouvelle version et `install NAME --yes` en installe un. Un paquet n'est accepté qu'avec le registre signé de sa version (`eh3d-release.json` et `eh3d-release.json.sig`) et le SHA-256 qu'il donne ; chaque version va dans son propre dossier, rien n'est exécuté ni remplacé. `launch` démarre un programme installé quand aucun n'est compilé.
* **Le registre** (`src/registry.rs`) : chaque dépôt de la suite dit ce qu'il est dans son `eh3d.project.json` ; le launcher les lit, saute les abîmés avec la raison et indique quels programmes sont compilés.
* **Le lanceur** (`src/launch.rs`) : lance un programme de la suite et, s'il se termine en erreur, le relance jusqu'à deux fois avec une attente qui double ; un programme qui se termine bien est laissé tranquille.
* **Le fichier de projet** (`src/project.rs`, `.eh3dlist`) : le nom, les fichiers du travail avec leur type et SHA-256 et le zéro de travail ; à la lecture il refuse les chemins qui sortent du projet et migre le premier format. Un zéro pièce qui n'est pas formé de deux nombres est refusé et le fichier reste tel quel. **Projets récents** (`src/recent.rs`) garde les dix derniers.
* **Le projet en archive** (`src/archive.rs`, `.eh3d`) : le projet avec ses fichiers. `new-project` l'écrit, `add-layer` et `remove-layer` l'enregistrent aussitôt (un fichier d'un autre dossier est d'abord copié dans le dossier de travail `NAME_files`) et `save` réécrit ce dossier dans la seule branche `manufacturing/`, en gardant ce que l'archive dit de chaque fichier et toutes les autres branches. Un fichier modifié demande `--accept-changes`, un travail changé depuis par un autre programme n'est pas écrasé sans `--replace-job`, et `verify` et `info` disent si le dossier et l'archive contiennent le même travail. L'historique (`src/history.rs`) est conservé à côté des projets récents.
* **Fabrication locale, sans serveur** (`src/fabrication.rs`) : pour un projet `.eh3d`, ses branches de fabrication, un nouveau paquet signé pour l'usine selon le profil, la signature du projet et l'import des résultats renvoyés, avec `eh3d-launcher fabrication ...` ou la section de la fenêtre. Les étapes sont celles d'`eh3d-project` d'EH3D-COMMON et donnent les mêmes octets. Rien n'est écrit sans avoir été montré ; essayé seulement avec des projets inventés, pas avec une usine.
* **Recherche et relance :** le binaire d'un programme est trouvé par le nom `[[bin]]` de son `Cargo.toml` (`eh3d-camdebug`, `eh3d-pnp`...), et un programme que l'opérateur a arrêté volontairement (un signal) ou qui a refusé ses arguments (code de sortie 1 ou 2) n'est pas relancé : seul un plantage l'est.
* **La fenêtre** (`src/window.rs`, `src/gui.rs` ; `--features gui`, programme `eh3d-launcher-gui`) : les projets récents, ouvrir ou créer un projet, ajouter et retirer ses fichiers avec les mêmes vérifications que `add-layer`, et les programmes de la suite avec un bouton qui lance chacun avec le projet. L'état, les actions, les réglages et les mots sont du code simple avec des tests ; le dessin est mince. Écrite, pas encore vue sur un écran.
* **Versions installées et mises à jour :** `retire` (ou le bouton de la fenêtre, après une question) déplace une version installée dans le dossier `.trash` des programmes installés et ne supprime rien ; `installs` montre ce qui a été installé et retiré ; avec `updater = CHEMIN_COMPLET` dans `launcher.cfg`, `update` (ou le bouton à côté d'un programme, après une question) lance EH3D-UPDATER pour ce projet et montre ce qu'il a dit. Non essayé avec le vrai programme de mise à jour.

## 🧩 Rôle dans EH3D

EH3D-SUITE-LAUNCHER est un programme de l'EH3D Fabrication Suite. Il fonctionne comme bibliothèque, comme ligne de commande et, compilé avec la fonctionnalité `gui`, comme fenêtre (`eh3d-launcher-gui`) avec l'aspect commun aux autres programmes de la suite. Il lit et écrit des fichiers simples et peut donc s'utiliser seul ou entre les autres programmes.

## 🏛️ Architecture

<p align="center">
  <img src="images/architecture.svg" alt="Architecture de EH3D-SUITE-LAUNCHER : qui l'utilise, ce qu'il contient et de quoi il dépend" width="100%">
</p>


Comment les parties de ce dépôt s'articulent : qui l'utilise, ce qu'il contient et de quoi il dépend. L'image est dessinée depuis `docs/architecture.json` et vérifiée avec le code.

## 🖼️ Captures d'écran

<p align="center">
  <img src="images/screens/suite-launcher-01-window.png" alt="la fenêtre avec le projet d'exemple et les programmes de la suite" width="100%">
</p>

<p align="center"><em>La fenêtre avec le projet d'exemple de `examples/` et un espace de travail contenant les manifestes des programmes de la suite (aucun compilé). L'image a été écrite par le mode image (`--shot`) du programme publié.</em></p>

## ✨ Fonctionnalités

* **Une bibliothèque et une ligne de commande :** chaque commande de `eh3d-launcher` est une fonction de la bibliothèque ; un autre programme de la suite peut l'appeler sans lancer de processus.
* **Tests avec entrées abîmées :** les tests fournissent aussi des fichiers vides, du bruit, des nombres énormes et des fichiers coupés, et aucun ne doit paniquer.
* **Sans deviner :** une valeur absurde est une erreur qui dit laquelle et pourquoi, jamais un résultat qui n'en a que l'air.
* **Limite de taille des fichiers lus :** les manifestes des dépôts et la liste des projets récents ne sont lus que s'ils ne dépassent pas `max_file_mib` de `launcher.cfg` (16 Mio par défaut, de 1 à 1024), en ligne de commande et dans la fenêtre, et `launcher.cfg` lui-même jusqu'à 1 Mio ; un manifeste trop gros est ignoré avec le code `file_too_large` et son nom comme tout manifeste abîmé, `eh3d-launcher recent` se termine avec ce code pour une liste trop grosse et la fenêtre démarre avec une liste vide. Les autres codes sont `file_unreadable` et `file_not_text`.
* **Pas de code unsafe :** `#![forbid(unsafe_code)]` dans la bibliothèque et le programme.
* **Des listes et des projets plus sûrs :** le chemin d'une couche ne peut pas être `.`, un nom que Windows refuse (`CON`, `AUX`, `COM1`...) ni finir par un point ou une espace, deux couches qui ne diffèrent que par la casse n'en font qu'une, la liste des récents garde le chemin complet d'un fichier existant et deux exécutions simultanées (`recent`, `add-layer`) ne perdent pas la modification de l'autre car le fichier est verrouillé pendant qu'il change ; une couche est hachée par blocs de 64 Kio avant que la liste du projet soit verrouillée, et un programme arrêté par un signal est signalé comme tel et non comme un échec.

## 🔒 Sécurité et protection

| Menace | Défense |
|---|---|
| Un fichier abîmé, coupé ou vide | pas de panique : les tests coupent une entrée valide à chaque position et fournissent du bruit |
| Un nombre absurde (négatif, non fini, démesuré) | refusé avec une erreur qui nomme la valeur ; rien n'est arrondi en quelque chose de plausible |
| Un téléchargement qui n'est pas ce qui a été publié | le registre de la version doit porter une signature valide de la clé EH3D et nommer ce programme, cette version, ce paquet, sa taille et son SHA-256 ; s'il manque ou diffère quelque chose, rien n'est installé |
| Usage non sûr de la mémoire | Rust sûr et simple avec `forbid(unsafe_code)` |

**Ce qui n'est pas défendu :** un résultat produit sans erreur n'est pas un résultat vérifié. Rien ici ne connaît les limites d'une machine et le programme n'a pas eu de revue indépendante. Signalez une vulnérabilité en privé (voir [SECURITY.md](SECURITY.md)).

## 🔌 Interfaces

La bibliothèque est `eh3d_suite_launcher` (`use eh3d_suite_launcher::...`) ; la ligne de commande est `eh3d-launcher`. Les commandes sont celles-ci ; chacune affiche son résultat sur la sortie standard et signale une erreur sur la sortie d'erreur avec un code de sortie non nul : 1 si le travail a échoué (par exemple un fichier illisible) et 2 si la ligne de commande a été mal utilisée (une commande ou une option inconnue, ou quelque chose dont une commande a besoin et qui manque). Le réseau n'est utilisé que par `updates` et `install`, et seulement quand `launcher.cfg` dit `check_updates = on` (ou que la case de la fenêtre est cochée) ; il est désactivé par défaut. Un projet endommagé est un échec du travail (1). L'aide, les résultats et les refus existent dans les huit langues (`language` de `launcher.cfg`, ou celle du système).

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
eh3d-launcher retire NAME VERSION [--yes]        déplacer une version installée vers la corbeille (jamais supprimée)
eh3d-launcher installs                           ce qui a été installé et retiré
eh3d-launcher update NAME [--yes]                mettre à jour un programme avec EH3D-UPDATER (nécessite updater = CHEMIN_COMPLET)
eh3d-launcher fabrication list FILE.eh3d         the branches of manufacture of a project
eh3d-launcher fabrication profiles               the profiles of a package for manufacture
eh3d-launcher fabrication export FILE OUT --profile NAME [--key KEYFILE] [--yes]   a signed package for a factory
eh3d-launcher fabrication sign FILE --key KEYFILE   sign the whole project
eh3d-launcher fabrication import FILE RESULTS [--pubkey KEY.pub] [--yes]   import the results of a factory
eh3d-launcher help                               the help, also --help or -h after a command
eh3d-launcher-gui [--shot FILE.png ...]          the window (a build with --features gui)
```

## ⚙️ Configuration

Le fichier de configuration est `launcher.cfg` dans le dossier du lanceur, lu par `launch` et par la fenêtre : sa ligne `workspace = CHEMIN_COMPLET` est le dossier d'où les programmes sont lancés (seuls les programmes connus de la suite le sont), et les lignes facultatives `language`, `max_restarts`, `backoff_ms`, `window_width` et `window_height` fixent la langue de la fenêtre, combien de fois un programme qui a planté est relancé, le temps d'attente et la taille de la fenêtre. `launcher.cfg.example` liste chaque clé avec sa valeur par défaut et ses limites. En dehors de cela, ce que la personne choisit est donné en arguments de la ligne de commande (voir Interfaces) et chaque valeur par défaut est écrite dans l'aide de la commande (`eh3d-launcher help`). Les limites d'une valeur sont des constantes nommées dans le code, couvertes par des tests. Les lignes `check_updates = on` (désactivée par défaut) et `install_dir = CHEMIN_COMPLET` (par défaut : le dossier `apps` du lanceur) règlent les versions publiées. La ligne `updater = CHEMIN_COMPLET` (aucune par défaut) désigne le programme d'EH3D-UPDATER que `update` peut lancer.

## 🚀 Démarrage rapide

Il faut une chaîne d'outils Rust stable (1.95 ou plus récente). Le dépôt EH3D-COMMON doit être cloné à côté de celui-ci : les crates partagés y sont pris par chemin.

```bash
cargo build --release
cargo test
cargo run --release -- list --workspace ..
cargo run --release -- fabrication profiles
# la fenêtre (demande la fonctionnalité gui)
cargo build --release --features gui
cargo run --release --features gui --bin eh3d-launcher-gui
cargo run --release --features gui --bin eh3d-launcher-gui -- --shot screen.png --open examples/workspace --open examples/demo/demo.eh3dlist   # a picture of the window
```

Pour prendre une capture de la fenêtre sans l'ouvrir à la main, lancez-la avec `--shot FICHIER.png` (aussi `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`) : elle s'ouvre à cette taille, enregistre le PNG, ne garde aucun réglage et se ferme toute seule (code de sortie 0 si le fichier a été écrit, 1 sinon, 2 si les arguments sont erronés).

## 🧪 Tests

La suite compte 298 tests (`cargo test`, exécutés sous Windows et Linux dans le CI). Ils vérifient les cas normaux, les cas limites et les entrées abîmées : fichiers vides, bruit et fichiers coupés ne font jamais paniquer. Le CI exécute aussi `cargo fmt --check`, `cargo clippy` (aussi avec `--features gui`) avec les avertissements comme erreurs et `python -I tools/ci_validate.py`.

## 🏗️ Compilation et publication

La version se trouve dans `Cargo.toml` et `eh3d.project.json` ; chaque version a son entrée dans [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilent le programme, `test.bat` / `test.sh` lancent les tests et `run.bat` / `run.sh` l'exécutent avec un exemple. Les versions sont publiées sur GitHub.

### Téléchargements

Chaque version contient le programme en ligne de commande et la fenêtre pour Windows (64 et 32 bits), Linux (64 bits) et macOS (Apple silicon et Intel), sous la forme `<nom>-<version>-<système>.zip` (Windows) ou `.tar.gz` avec les deux programmes, la licence, le readme, l'icône et `launcher.cfg.example`. Les fichiers sont construits par GitHub Actions listés avec leur SHA-256 dans `eh3d-release.json` et signés avec la clé d'EH3D (le fichier `.sig` à côté de chacun). Pour vérifier un téléchargement, comparez son empreinte avec le fichier `.sha256` voisin (`sha256sum -c`). Chaque version a aussi un fichier `SHA256SUMS` avec le SHA-256 de tous ses fichiers (`sha256sum -c --ignore-missing SHA256SUMS`) ; les versions publiées avant l'ajout de ce fichier ne l'ont pas.

## 📂 Structure du dépôt

<p align="center">
  <img src="images/repository-structure.svg" alt="Structure du dépôt EH3D-SUITE-LAUNCHER" width="100%">
</p>

<details>
<summary>Version texte de l'arborescence</summary>

```text
EH3D-SUITE-LAUNCHER/
├── src/
│   ├── archive.rs                               un projet et ses fichiers empaquetés dans une archive .eh3d et dépaquetés
│   ├── browse.rs                                la liste des fichiers de la fenêtre d'ouverture d'un fichier
│   ├── cli_text.rs                              l'aide et les phrases de la ligne de commande dans les huit langues
│   ├── fab_cli.rs                               les commandes fabrication de la ligne de commande
│   ├── fab_text.rs                              les phrases de la fabrication locale dans les huit langues
│   ├── fab_window.rs                            la section fabrication locale de la fenêtre, sans écran
│   ├── fabrication.rs                           fabrication locale : branches, paquet par profil, signature et résultats
│   ├── gui.rs                                   la fenêtre (egui, avec la fonctionnalité gui) : dessine l'état et transmet ce que fait la personne
│   ├── gui_main.rs                              la fenêtre comme programme à part, sans console sous Windows
│   ├── history.rs                               ce qui a été fait avec les projets, le plus récent d'abord
│   ├── install.rs                               les programmes installés à partir des versions publiées, un dossier par version
│   ├── lang.rs                                  les mots de la fenêtre dans les huit langues
│   ├── launch.rs                                démarrer un programme et le redémarrer s'il échoue
│   ├── limit.rs                                 fichiers lus avec limite de taille, un code par refus
│   ├── lib.rs                                   la bibliothèque : ce que chaque commande utilise
│   ├── main.rs                                  la ligne de commande
│   ├── project.rs                               la liste du projet : ses fichiers, type et SHA-256
│   ├── recent.rs                                la liste des projets récents, le plus récent d'abord
│   ├── registry.rs                              les programmes de la suite, trouvés par leurs manifestes
│   ├── releases.rs                              les versions publiées, vérifiées avec le registre signé
│   ├── settings.rs                              les réglages de launcher.cfg : langue, relances et taille de la fenêtre
│   ├── shot.rs                                  le mode capture de la fenêtre (--shot) : ses arguments, lus et vérifiés sans écran
│   ├── sshsig.rs                                la vérification de la signature OpenSSH de la clé des versions
│   ├── store.rs                                 la partie de la fenêtre sur les versions publiées et les programmes installés
│   ├── updater.rs                               les appels à EH3D-UPDATER (seulement avec updater = CHEMIN_COMPLET)
│   └── window.rs                                l'état de la fenêtre sans écran : programmes, projets, fichiers et lancement
├── tests/
│   ├── fabrication.rs                           tests de la fabrication locale, face à eh3d-project s'il est indiqué
│   ├── launcher.rs                              tests de la bibliothèque et de la ligne de commande
│   ├── project_archive.rs                       tests du projet en archive, de l'historique et de la ligne de commande
│   ├── releases.rs                              tests des versions publiées et de l'installation, contre un serveur de cet ordinateur
│   ├── read_limit.rs                            tests de la limite de taille des fichiers lus
│   ├── shot_sample.rs                           tests des exemples dans la fenêtre d'une capture
│   └── reqs.rs                                  tests du registre des exigences
├── examples/
│   ├── workspace/                               manifestes d'exemple de programmes de la suite, à afficher dans la fenêtre d'une capture
│   └── demo/                                    une liste de projet d'exemple avec trois fichiers et leurs sommes de contrôle
├── docs/
│   ├── architecture.json                        données de l'image d'Architecture
│   ├── NOT_YET.md                               de bonnes idées hors de cette version, avec pourquoi et quand
│   ├── REQUIREMENTS.md                          le registre des exigences : état, preuve et test de chacune
│   ├── SCOPE.md                                 à quoi il sert, ce qu'il ne fera pas et ce qu'il ne décide jamais
│   ├── STATUS.md                                ce qui existe, ce qui manque et ce qui reste ouvert
│   └── structure.json                           données de l'image de Structure
├── tools/                                       contrôle de la CI et du README et outils d'images
├── images/                                      bannière et images d'Architecture et de Structure du dépôt
├── .github/                                     workflows de CI et de publication, modèles d'issues et de pull requests
├── eh3d.project.json                            manifeste : version, rôle, maturité et commande de compilation
├── Cargo.toml Cargo.lock                        le workspace et ses dépendances verrouillées
├── rust-toolchain.toml                          la toolchain Rust épinglée
├── CHANGELOG.md                                 ce qui a changé dans chaque version
├── AGENTS.md                                    les règles pour qui modifie le dépôt
├── SECURITY.md SUPPORT.md                       signaler une vulnérabilité et poser des questions
├── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   contribuer, code de conduite et licence
└── launcher.cfg.example                         tous les réglages de launcher.cfg avec leur valeur par défaut
```

</details>

## 🗺️ Feuille de route et limites connues

**Limites connues aujourd'hui**

* La fenêtre est écrite et sa logique est testée, mais elle n'a pas encore été regardée sur un écran.
* Il n'a été essayé ni sur une machine ni avec une collection de fichiers réels, et n'a pas eu de revue indépendante.
* Il ne découvre pas encore les machines sur le réseau et ne met rien à jour de lui-même (une personne demande la vérification et l'installation ; EH3D-UPDATER met à jour le serveur et ses nœuds) ; l'installation à partir de vraies versions n'a pas encore été essayée. Le projet est une archive `.eh3d` travaillée dans le dossier voisin ; aucun autre programme de la suite n'a été essayé avec une archive écrite par le lanceur, et les essais n'ont porté que sur des fichiers inventés. Un `.eh3dlist` est un fichier JSON qui ne fait que désigner les fichiers.

**Ensuite**

* Découvrir les machines de l'atelier sur le réseau et essayer l'installation des versions publiées sur chaque système.
* Regarder la fenêtre sur un écran de chaque système et ajuster ce qui est trouvé.
* L'essayer avec des fichiers réels et avec les autres programmes de la suite.

## 🌍 Langues

Le README et les textes existent en anglais, espagnol, français, italien, allemand, chinois, japonais et portugais européen.

## 🔗 Projets liés

* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): le conteneur de projet et les types partagés de la suite
* [EH3D-UPDATER](https://github.com/JuanenRac/EH3D-UPDATER): le programme de mise à jour de la suite
* [EH3D-DRILLPRO](https://github.com/JuanenRac/EH3D-DRILLPRO): le programme de perçage
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): le programme de fraisage de contour
* [EH3D-BUNGARD-GUI](https://github.com/JuanenRac/EH3D-BUNGARD-GUI): la fenêtre des machines Bungard
* [EH3D-PHOENIX-CNC](https://github.com/JuanenRac/EH3D-PHOENIX-CNC): le programme de commande de machine

## 📚 Documentation

* [Journal des modifications](CHANGELOG.md)
* [Périmètre](docs/SCOPE.md): à quoi sert le programme, ce qu'il ne fera pas et ce qu'il ne décide jamais.
* [Exigences](docs/REQUIREMENTS.md): le registre des capacités, l'état de chacune et le test qui la montre.
* [État](docs/STATUS.md): ce qui existe, ce qui manque et ce qui reste ouvert.
* [Pas encore](docs/NOT_YET.md): de bonnes idées laissées de côté dans cette version.
* [Règles pour modifier le dépôt](AGENTS.md): les règles pour qui modifie le dépôt.
* [Données d'architecture et de structure](docs/architecture.json) : les données qui servent à dessiner les deux images.

## 🤝 Contribuer et communauté

* Avant une pull request, lancez `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` et `python -I tools/ci_validate.py` : tout doit passer. Voir [CONTRIBUTING.md](CONTRIBUTING.md) et le [code de conduite](CODE_OF_CONDUCT.md).
* Le README existe en huit langues : un changement de texte se fait dans les huit fichiers, et les deux images sont dessinées depuis `docs/architecture.json` et `docs/structure.json` par `tools/make_architecture.py` et `tools/make_structure.py`.
* Signalez une vulnérabilité en privé : [SECURITY.md](SECURITY.md). Questions, idées et rapports : electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTEUR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENCE

Logiciel : GPL-3.0-or-later. Voir [LICENSE](LICENSE). Les conceptions matérielles de la suite utilisent la CERN OHL-S.
