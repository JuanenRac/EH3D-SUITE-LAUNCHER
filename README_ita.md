<!-- =============================================================================
EH3D-SUITE-LAUNCHER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-SUITE-LAUNCHER banner" width="100%">
</p>

# 📖 EH3D-SUITE-LAUNCHER

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | 🇮🇹 <b>Italiano</b> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Il centro della EH3D Fabrication Suite: trova i programmi, li avvia e conserva il file di progetto

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.1.7-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Verifica di onestà - cosa funziona oggi:** una libreria Rust e un programma a riga di comando (`eh3d-launcher`) con 298 test eseguiti su un computer: trova i programmi della suite dai loro manifesti, li avvia e li riavvia se falliscono, conserva i progetti recenti e scrive e verifica il file di progetto con lo SHA-256 di ogni file. Una finestra (`eh3d-launcher-gui`, compilata con la funzione `gui`) è scritta e la sua logica è testata, ma non è stata guardata su uno schermo; nulla è stato provato su una macchina e nulla è stato verificato su una raccolta di file reali.

---

> **Stato di sicurezza:** questo programma non controlla alcuna macchina e non è un sistema di sicurezza. Ciò che produce deve essere controllato da una persona prima di eseguire qualsiasi cosa su una macchina; nulla di questo ha girato su hardware reale.


## 📋 In breve

| | |
|---|---|
| Versione | `0.1.7` |
| Maturità | Funzionale |
| Test | 298 |
| Stack tecnologico | Rust |
| Su hardware reale | Non provato: nulla di questo ha girato su una macchina |

**Vai a:** [Panoramica](#-panoramica) · [Architettura](#-architettura) · [Avvio rapido](#-avvio-rapido) · [Test](#-test) · [Struttura](#-struttura-del-repository) · [Correlati](#-progetti-correlati)

## 🚦 Stato del progetto

Ogni riga è una parte di questo repository e il semaforo dice a che punto è oggi. È scritta in base a ciò che il repository può mostrare (test, compilazioni, esecuzioni), non a ciò che è previsto.

🟢 Fatto e verificato · 🟡 Funziona, con limiti noti · 🟠 Fatto a metà o non ancora verificato · 🔴 Non fatto o non funzionante

| Area | Stato | Cosa significa qui |
|---|---|---|
| Nucleo | 🟡 | trova i programmi della suite dai loro manifesti, li avvia e li riavvia se falliscono, conserva i progetti recenti e scrive e verifica il file di progetto con lo SHA-256 di ogni file; provato su un computer con input normali e danneggiati, non con una raccolta di file reali. |
| Riga di comando | 🟡 | `eh3d-launcher` esegue le stesse funzioni della libreria e stampa il risultato; ogni errore torna come messaggio e codice di uscita diverso da zero. |
| Test | 🟡 | 298 test passano (`cargo test`), con casi normali, casi limite e input danneggiati, e un programma simulato che si blocca, viene riavviato, attende di più ogni volta e infine viene abbandonato. |
| Sicurezza | 🟡 | Rust sicuro e semplice (`forbid(unsafe_code)`): nulla va in panico con i file ricevuti e un valore errato è un errore con il suo motivo; nessuna revisione indipendente. |
| Finestra | 🟠 | Scritta (egui, `--features gui`, programma `eh3d-launcher-gui`): i progetti recenti, aprire o creare un progetto, aggiungere e rimuovere i suoi file con i controlli della riga di comando e i programmi della suite con un pulsante per avviare ciascuno; la sua logica è testata, ma non è ancora stata guardata su uno schermo. Inoltre salva un progetto in archivio, ne mostra la cronologia e toglie voci dall'elenco dei recenti. |
| Hardware reale | 🔴 | Non provato: nulla di questo è stato eseguito su una macchina. |
| Documentazione | 🟡 | README in otto lingue, il changelog e le due immagini disegnate da `docs/`. |

## 🎯 Panoramica

* **Versioni pubblicate e installazione** (`src/releases.rs`, `src/install.rs`): con il controllo attivo, `updates` dice quali programmi hanno una versione nuova e `install NAME --yes` ne installa uno. Un pacchetto è accettato solo con il registro firmato della sua versione (`eh3d-release.json` e `eh3d-release.json.sig`) e con lo SHA-256 che indica; ogni versione va in una cartella propria, nulla viene eseguito né sostituito. `launch` avvia un programma installato quando non ce n'è uno compilato.
* **Il registro** (`src/registry.rs`): ogni repository della suite dice cos'è nel suo `eh3d.project.json`; il launcher li legge, salta quelli danneggiati indicando il motivo e dice quali programmi sono compilati.
* **Il lanciatore** (`src/launch.rs`): avvia un programma della suite e, se termina con errore, lo riavvia fino a due volte con un'attesa che raddoppia; un programma che termina bene viene lasciato in pace.
* **Il file di progetto** (`src/project.rs`, `.eh3dlist`): il nome, i file del lavoro con tipo e SHA-256 e lo zero di lavoro; in lettura rifiuta i percorsi che escono dal progetto e migra il primo formato. Uno zero di lavoro che non è formato da due numeri viene rifiutato e il file resta com'è. **Progetti recenti** (`src/recent.rs`) conserva gli ultimi dieci.
* **Il progetto come archivio** (`src/archive.rs`, `.eh3d`): il progetto con i suoi file. `new-project` lo scrive, `add-layer` e `remove-layer` lo salvano subito (un file di un'altra cartella viene prima copiato nella cartella di lavoro `NAME_files`) e `save` riscrive quella cartella nel solo ramo `manufacturing/`, mantenendo ciò che l'archivio dice di ogni file e tutti gli altri rami. Un file modificato richiede `--accept-changes`, un lavoro cambiato nel frattempo da un altro programma non viene sovrascritto senza `--replace-job`, e `verify` e `info` dicono se cartella e archivio contengono lo stesso lavoro. La cronologia (`src/history.rs`) è conservata accanto ai progetti recenti.
* **Fabbricazione locale, senza server** (`src/fabrication.rs`): per un progetto `.eh3d`, i suoi rami di fabbricazione, un nuovo pacchetto firmato per la fabbrica secondo il profilo, la firma del progetto e l'importazione dei risultati di ritorno, con `eh3d-launcher fabrication ...` o la sezione della finestra. I passi sono quelli di `eh3d-project` di EH3D-COMMON e danno gli stessi byte. Nulla viene scritto senza essere stato mostrato; provato solo con progetti inventati, non con una fabbrica.
* **Ricerca e riavvio:** il binario di un programma si trova dal nome `[[bin]]` del suo `Cargo.toml` (`eh3d-camdebug`, `eh3d-pnp`...), e un programma che l'operatore ha chiuso di proposito (un segnale) o che ha rifiutato i suoi argomenti (codice di uscita 1 o 2) non viene riavviato: solo un arresto anomalo.
* **La finestra** (`src/window.rs`, `src/gui.rs`; `--features gui`, programma `eh3d-launcher-gui`): i progetti recenti, aprire o creare un progetto, aggiungere e rimuovere i suoi file con gli stessi controlli di `add-layer` e i programmi della suite con un pulsante che avvia ciascuno con il progetto. Stato, azioni, impostazioni e parole sono codice semplice con test; il disegno è sottile. Scritta, non ancora vista su uno schermo.
* **Versioni installate e aggiornamenti:** `retire` (o il pulsante della finestra, dopo una domanda) sposta una versione installata nella cartella `.trash` dei programmi installati e non elimina nulla; `installs` mostra cosa è stato installato e ritirato; con `updater = PERCORSO_COMPLETO` in `launcher.cfg`, `update` (o il pulsante accanto a un programma, dopo una domanda) avvia EH3D-UPDATER per quel progetto e mostra cosa ha detto. Non provato con l'aggiornatore reale.

## 🧩 Ruolo in EH3D

EH3D-SUITE-LAUNCHER è un programma della EH3D Fabrication Suite. Funziona come libreria, come riga di comando e, compilato con la funzione `gui`, come finestra (`eh3d-launcher-gui`) con l'aspetto comune agli altri programmi della suite. Legge e scrive file semplici, quindi può essere usato da solo o tra gli altri programmi.

## 🏛️ Architettura

<p align="center">
  <img src="images/architecture.svg" alt="Architettura di EH3D-SUITE-LAUNCHER: chi lo usa, che cosa contiene e da che cosa dipende" width="100%">
</p>


Come si incastrano le parti di questo repository: chi lo usa, cosa contiene e da cosa dipende. L'immagine è disegnata da `docs/architecture.json` e verificata con il codice.

## 🖼️ Schermate

<p align="center">
  <img src="images/screens/suite-launcher-01-window.png" alt="la finestra con il progetto di esempio e i programmi della suite" width="100%">
</p>

<p align="center"><em>La finestra con il progetto di esempio di `examples/` e uno spazio di lavoro con i manifest dei programmi della suite (nessuno compilato). L'immagine è stata scritta dalla modalità immagine (`--shot`) del programma pubblicato.</em></p>

## ✨ Funzionalità

* **Libreria e riga di comando:** ogni comando di `eh3d-launcher` è una funzione della libreria, così un altro programma della suite può chiamarla senza avviare un processo.
* **Test con input danneggiati:** i test forniscono anche file vuoti, spazzatura, numeri enormi e file tagliati, e nessuno può andare in panico.
* **Nessuna ipotesi:** un valore privo di senso è un errore che dice quale e perché, mai un risultato che sembra solo giusto.
* **Limite di dimensione dei file letti:** i manifesti dei repository e l'elenco dei progetti recenti si leggono solo se non superano `max_file_mib` di `launcher.cfg` (16 MiB di default, da 1 a 1024), nella riga di comando e nella finestra, e `launcher.cfg` stesso fino a 1 MiB; un manifesto troppo grande è saltato con il codice `file_too_large` e il suo nome come ogni manifesto danneggiato, `eh3d-launcher recent` termina con quel codice per un elenco troppo grande e la finestra parte con l'elenco vuoto. Gli altri codici sono `file_unreadable` e `file_not_text`.
* **Nessun codice unsafe:** `#![forbid(unsafe_code)]` nella libreria e nel programma.
* **Elenchi e progetti più sicuri:** il percorso di un livello non può essere `.`, un nome che Windows rifiuta (`CON`, `AUX`, `COM1`...) né finire con un punto o uno spazio, due livelli che differiscono solo per le maiuscole sono uno solo, l'elenco dei recenti conserva il percorso completo di un file esistente e due esecuzioni contemporanee (`recent`, `add-layer`) non perdono la modifica dell'altra perché il file è bloccato mentre cambia; un livello viene calcolato a blocchi di 64 KiB prima di bloccare l'elenco del progetto e un programma terminato da un segnale viene indicato come tale e non come un errore.

## 🔒 Sicurezza e protezione

| Minaccia | Difesa |
|---|---|
| Un file danneggiato, tagliato o vuoto | nessun panico: i test tagliano un input valido in ogni posizione e forniscono spazzatura |
| Un numero privo di senso (negativo, non finito, assurdamente grande) | rifiutato con un errore che nomina il valore; nulla viene arrotondato in qualcosa di plausibile |
| Uno scaricamento che non è ciò che è stato pubblicato | il registro della versione deve avere una firma valida della chiave EH3D e nominare questo programma, versione, pacchetto, dimensione e SHA-256; se manca o differisce qualcosa, non si installa nulla |
| Uso non sicuro della memoria | Rust sicuro e semplice con `forbid(unsafe_code)` |

**Cosa non è difeso:** un risultato prodotto senza errori non è un risultato verificato. Nulla qui conosce i limiti di una macchina e il programma non ha avuto revisione indipendente. Segnalate una vulnerabilità in privato (vedi [SECURITY.md](SECURITY.md)).

## 🔌 Interfacce

La libreria è `eh3d_suite_launcher` (`use eh3d_suite_launcher::...`); la riga di comando è `eh3d-launcher`. I comandi sono questi; ciascuno stampa il risultato sull'output standard e segnala un errore sull'output di errore con un codice di uscita diverso da zero: 1 se il lavoro è fallito (per esempio un file che non si può leggere) e 2 se la riga di comando è stata usata male (un comando o un'opzione sconosciuti, o qualcosa che un comando richiede e manca). La rete è usata solo da `updates` e `install`, e solo quando `launcher.cfg` dice `check_updates = on` (o la casella della finestra è spuntata); è spenta in partenza. Un progetto danneggiato è un fallimento del lavoro (1). Guida, risultati e rifiuti sono nelle otto lingue (`language` di `launcher.cfg`, o quella del sistema).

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
eh3d-launcher retire NAME VERSION [--yes]        spostare una versione installata nel cestino (mai eliminata)
eh3d-launcher installs                           cosa è stato installato e ritirato
eh3d-launcher update NAME [--yes]                aggiornare un programma con EH3D-UPDATER (serve updater = PERCORSO_COMPLETO)
eh3d-launcher fabrication list FILE.eh3d         the branches of manufacture of a project
eh3d-launcher fabrication profiles               the profiles of a package for manufacture
eh3d-launcher fabrication export FILE OUT --profile NAME [--key KEYFILE] [--yes]   a signed package for a factory
eh3d-launcher fabrication sign FILE --key KEYFILE   sign the whole project
eh3d-launcher fabrication import FILE RESULTS [--pubkey KEY.pub] [--yes]   import the results of a factory
eh3d-launcher help                               the help, also --help or -h after a command
eh3d-launcher-gui [--shot FILE.png ...]          the window (a build with --features gui)
```

## ⚙️ Configurazione

Il file di configurazione è `launcher.cfg` nella cartella del launcher, letto da `launch` e dalla finestra: la sua riga `workspace = PERCORSO_COMPLETO` è la cartella da cui si avviano i programmi (solo quelli noti della suite), e le righe facoltative `language`, `max_restarts`, `backoff_ms`, `window_width` e `window_height` fissano la lingua della finestra, quante volte si riavvia un programma andato in crash, il tempo di attesa e la dimensione della finestra. `launcher.cfg.example` elenca ogni chiave con il valore predefinito e i limiti. A parte questo, ciò che la persona sceglie si passa come argomenti della riga di comando (vedi Interfacce) e ogni valore predefinito è scritto nella guida del comando (`eh3d-launcher help`). I limiti di un valore sono costanti con nome nel codice, coperte da test. Le righe `check_updates = on` (spenta in partenza) e `install_dir = PERCORSO_COMPLETO` (predefinita: la cartella `apps` del launcher) regolano le versioni pubblicate. La riga `updater = PERCORSO_COMPLETO` (nessuna per impostazione predefinita) indica il programma di EH3D-UPDATER che `update` può avviare.

## 🚀 Avvio rapido

Serve una toolchain Rust stabile (1.95 o più recente). Il repository EH3D-COMMON deve essere clonato accanto a questo: i crate condivisi vengono presi da lì tramite percorso.

```bash
cargo build --release
cargo test
cargo run --release -- list --workspace ..
cargo run --release -- fabrication profiles
# la finestra (richiede la funzione gui)
cargo build --release --features gui
cargo run --release --features gui --bin eh3d-launcher-gui
cargo run --release --features gui --bin eh3d-launcher-gui -- --shot screen.png --open examples/workspace --open examples/demo/demo.eh3dlist   # a picture of the window
```

Per fare un'immagine della finestra senza aprirla a mano, eseguila con `--shot FILE.png` (anche `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`): si apre con quella dimensione, salva il PNG, non conserva impostazioni e si chiude da sola (codice di uscita 0 se il file è stato scritto, 1 se no, 2 per argomenti errati).

## 🧪 Test

La suite ha 298 test (`cargo test`, eseguiti su Windows e Linux nella CI). Verificano i casi normali, i casi limite e gli input danneggiati: file vuoti, spazzatura e file tagliati non causano mai un panico. La CI esegue anche `cargo fmt --check`, `cargo clippy` (anche con `--features gui`) con gli avvisi come errori e `python -I tools/ci_validate.py`.

## 🏗️ Compilazione e rilascio

La versione sta in `Cargo.toml` e in `eh3d.project.json`; ogni versione ha la sua voce in [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilano il programma, `test.bat` / `test.sh` eseguono i test e `run.bat` / `run.sh` lo eseguono con un esempio. Le versioni sono pubblicate su GitHub.

### Download

Ogni versione contiene il programma a riga di comando e la finestra per Windows (64 e 32 bit), Linux (64 bit) e macOS (Apple silicon e Intel), come `<nome>-<versione>-<sistema>.zip` (Windows) o `.tar.gz` con i due programmi, la licenza, il readme, l'icona e `launcher.cfg.example`. I file sono costruiti da GitHub Actions elencati con il loro SHA-256 in `eh3d-release.json` e firmati con la chiave di EH3D (il file `.sig` accanto a ciascuno). Per verificare un download, confronta il suo hash con il file `.sha256` accanto (`sha256sum -c`). Ogni versione ha anche un file `SHA256SUMS` con lo SHA-256 di tutti i suoi file (`sha256sum -c --ignore-missing SHA256SUMS`); le versioni pubblicate prima dell'aggiunta di questo file non lo hanno.

## 📂 Struttura del repository

<p align="center">
  <img src="images/repository-structure.svg" alt="Struttura del repository EH3D-SUITE-LAUNCHER" width="100%">
</p>

<details>
<summary>Versione testuale dell'albero</summary>

```text
EH3D-SUITE-LAUNCHER/
├── src/
│   ├── archive.rs                               un progetto e i suoi file impacchettati in un archivio .eh3d e spacchettati
│   ├── browse.rs                                l'elenco dei file della finestra che apre un file
│   ├── cli_text.rs                              la guida e le frasi della riga di comando nelle otto lingue
│   ├── fab_cli.rs                               i comandi fabrication della riga di comando
│   ├── fab_text.rs                              le frasi della fabbricazione locale nelle otto lingue
│   ├── fab_window.rs                            la sezione fabbricazione locale della finestra, senza schermo
│   ├── fabrication.rs                           fabbricazione locale: rami, pacchetto per profilo, firma e risultati
│   ├── gui.rs                                   la finestra (egui, con la funzione gui): disegna lo stato e inoltra ciò che fa la persona
│   ├── gui_main.rs                              la finestra come programma a sé, senza console su Windows
│   ├── history.rs                               cosa è stato fatto con i progetti, dal più recente
│   ├── install.rs                               i programmi installati dalle versioni pubblicate, una cartella per versione
│   ├── lang.rs                                  le parole della finestra nelle otto lingue
│   ├── launch.rs                                avviare un programma e riavviarlo se fallisce
│   ├── limit.rs                                 file letti con limite di dimensione, un codice per rifiuto
│   ├── lib.rs                                   la libreria: ciò che usa ogni comando
│   ├── main.rs                                  la riga di comando
│   ├── project.rs                               la lista del progetto: i file con tipo e SHA-256
│   ├── recent.rs                                l'elenco dei progetti recenti, il più recente per primo
│   ├── registry.rs                              i programmi della suite, trovati dai loro manifesti
│   ├── releases.rs                              le versioni pubblicate, controllate con il registro firmato
│   ├── settings.rs                              le impostazioni di launcher.cfg: lingua, riavvii e dimensione della finestra
│   ├── shot.rs                                  la modalità immagine della finestra (--shot): i suoi argomenti, letti e verificati senza schermo
│   ├── sshsig.rs                                il controllo della firma OpenSSH della chiave delle versioni
│   ├── store.rs                                 la parte della finestra su versioni pubblicate e programmi installati
│   ├── updater.rs                               le chiamate a EH3D-UPDATER (solo con updater = PERCORSO_COMPLETO)
│   └── window.rs                                lo stato della finestra senza schermo: programmi, progetti, file e avvio
├── tests/
│   ├── fabrication.rs                           test della fabbricazione locale, contro eh3d-project se indicato
│   ├── launcher.rs                              test della libreria e della riga di comando
│   ├── project_archive.rs                       test del progetto in archivio, della cronologia e della riga di comando
│   ├── releases.rs                              test delle versioni pubblicate e dell'installazione, contro un server di questo computer
│   ├── read_limit.rs                            test del limite di dimensione dei file letti
│   ├── shot_sample.rs                           test degli esempi nella finestra di un'immagine
│   └── reqs.rs                                  test del registro dei requisiti
├── examples/
│   ├── workspace/                               manifesti di esempio di programmi della suite, da mostrare nella finestra di un'immagine
│   └── demo/                                    un elenco di progetto di esempio con tre file e le loro somme di controllo
├── docs/
│   ├── architecture.json                        dati dell'immagine di Architettura
│   ├── NOT_YET.md                               buone idee fuori da questa versione, con il perché e il quando
│   ├── REQUIREMENTS.md                          il registro dei requisiti: stato, evidenza e test di ciascuno
│   ├── SCOPE.md                                 a cosa serve, cosa non farà e cosa non decide mai
│   ├── STATUS.md                                cosa esiste, cosa manca e cosa è ancora aperto
│   └── structure.json                           dati dell'immagine di Struttura
├── tools/                                       controllo della CI e del README e strumenti per le immagini
├── images/                                      banner e le immagini di Architettura e Struttura del repository
├── .github/                                     workflow di CI e di rilascio, modelli di issue e pull request
├── eh3d.project.json                            manifesto: versione, ruolo, maturità e comando di compilazione
├── Cargo.toml Cargo.lock                        il workspace e le sue dipendenze bloccate
├── rust-toolchain.toml                          la toolchain Rust fissata
├── CHANGELOG.md                                 cosa è cambiato in ogni versione
├── AGENTS.md                                    le regole per chi modifica il repository
├── SECURITY.md SUPPORT.md                       come segnalare una vulnerabilità e dove chiedere
├── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   come contribuire, codice di condotta e licenza
└── launcher.cfg.example                         tutte le impostazioni di launcher.cfg con il valore predefinito
```

</details>

## 🗺️ Roadmap e limiti noti

**Limiti noti oggi**

* La finestra è scritta e la sua logica è testata, ma non è ancora stata guardata su uno schermo.
* Non è stato provato su una macchina né con una raccolta di file reali e non ha avuto revisione indipendente.
* Non scopre ancora le macchine in rete e non aggiorna nulla da solo (controllo e installazione li chiede una persona; EH3D-UPDATER aggiorna il server e i suoi nodi); l'installazione da versioni reali non è ancora stata provata. Il progetto è un archivio `.eh3d` lavorato nella cartella accanto; nessun altro programma della suite è stato provato con un archivio scritto dal launcher, ed è stato provato solo con file inventati. Un `.eh3dlist` è un file JSON che si limita a indicare i file.

**Prossimi passi**

* Scoprire le macchine dell'officina in rete e provare l'installazione dalle versioni pubblicate su ogni sistema.
* Guardare la finestra su uno schermo di ogni sistema e correggere ciò che si trova.
* Provarlo con file reali e con gli altri programmi della suite.

## 🌍 Lingue

Il README e i testi esistono in inglese, spagnolo, francese, italiano, tedesco, cinese, giapponese e portoghese europeo.

## 🔗 Progetti correlati

* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): il contenitore di progetto e i tipi condivisi della suite
* [EH3D-UPDATER](https://github.com/JuanenRac/EH3D-UPDATER): l'aggiornatore della suite
* [EH3D-DRILLPRO](https://github.com/JuanenRac/EH3D-DRILLPRO): il programma di foratura
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): il programma di fresatura del contorno
* [EH3D-BUNGARD-GUI](https://github.com/JuanenRac/EH3D-BUNGARD-GUI): la finestra delle macchine Bungard
* [EH3D-PHOENIX-CNC](https://github.com/JuanenRac/EH3D-PHOENIX-CNC): il programma di controllo della macchina

## 📚 Documentazione

* [Changelog](CHANGELOG.md)
* [Ambito](docs/SCOPE.md): a cosa serve il programma, cosa non farà e cosa non decide mai.
* [Requisiti](docs/REQUIREMENTS.md): il registro delle capacità, lo stato di ciascuna e il test che la mostra.
* [Stato](docs/STATUS.md): cosa esiste, cosa manca e cosa è ancora aperto.
* [Non ancora](docs/NOT_YET.md): buone idee lasciate fuori da questa versione.
* [Regole per modificare il repository](AGENTS.md): le regole per chi modifica il repository.
* [Dati di architettura e struttura](docs/architecture.json): i dati da cui si disegnano le due immagini.

## 🤝 Contribuire e comunità

* Prima di una pull request eseguite `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` e `python -I tools/ci_validate.py`: tutto deve passare. Vedi [CONTRIBUTING.md](CONTRIBUTING.md) e il [codice di condotta](CODE_OF_CONDUCT.md).
* Il README esiste in otto lingue: una modifica al testo si fa in tutti e otto i file, e le due immagini sono disegnate da `docs/architecture.json` e `docs/structure.json` con `tools/make_architecture.py` e `tools/make_structure.py`.
* Segnalate una vulnerabilità in privato: [SECURITY.md](SECURITY.md). Domande, idee e segnalazioni: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTORE

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENZA

Software: GPL-3.0-or-later. Vedi [LICENSE](LICENSE). I progetti hardware della suite usano la CERN OHL-S.
