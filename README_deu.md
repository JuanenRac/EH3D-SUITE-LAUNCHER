<!-- =============================================================================
EH3D-SUITE-LAUNCHER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-SUITE-LAUNCHER banner" width="100%">
</p>

# 📖 EH3D-SUITE-LAUNCHER

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | 🇩🇪 <b>Deutsch</b> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Die Zentrale der EH3D Fabrication Suite: findet die Programme, startet sie und führt die Projektdatei

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.1.7-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Ehrlichkeitscheck - was heute wirklich läuft:** eine Rust-Bibliothek und ein Kommandozeilenprogramm (`eh3d-launcher`) mit 298 Tests, die auf einem Computer laufen: findet die Programme der Suite über ihre Manifeste, startet sie und startet sie bei Fehlern neu, führt die zuletzt verwendeten Projekte und schreibt und prüft die Projektdatei mit dem SHA-256 jeder Datei. Ein Fenster (`eh3d-launcher-gui`, mit dem Feature `gui` gebaut) ist geschrieben und seine Logik getestet, aber es wurde nicht auf einem Bildschirm angesehen; nichts wurde an einer Maschine ausprobiert und nichts an einer Sammlung echter Dateien geprüft.

---

> **Sicherheitsstatus:** Dieses Programm steuert keine Maschine und ist kein Sicherheitssystem. Was es erzeugt, muss ein Mensch prüfen, bevor etwas an einer Maschine läuft; nichts davon lief auf echter Hardware.


## 📋 Auf einen Blick

| | |
|---|---|
| Version | `0.1.7` |
| Reifegrad | Funktionsfähig |
| Tests | 298 |
| Technologie-Stack | Rust |
| Auf echter Hardware | Nicht erprobt: nichts davon lief an einer Maschine |

**Springe zu:** [Überblick](#-überblick) · [Architektur](#-architektur) · [Schnellstart](#-schnellstart) · [Tests](#-tests) · [Struktur](#-struktur-des-repositorys) · [Verwandte](#-verwandte-projekte)

## 🚦 Projektstatus

Jede Zeile ist ein Teil dieses Repositorys, und die Ampel sagt, wie weit er heute ist. Sie beruht auf dem, was das Repository zeigen kann (Tests, Builds, Läufe), nicht auf dem, was geplant ist.

🟢 Fertig und überprüft · 🟡 Funktioniert, mit bekannten Grenzen · 🟠 Teilweise fertig oder noch nicht überprüft · 🔴 Nicht gemacht oder funktioniert nicht

| Bereich | Stand | Was das hier bedeutet |
|---|---|---|
| Kern | 🟡 | findet die Programme der Suite über ihre Manifeste, startet sie und startet sie bei Fehlern neu, führt die zuletzt verwendeten Projekte und schreibt und prüft die Projektdatei mit dem SHA-256 jeder Datei; am Computer mit normalen und beschädigten Eingaben getestet, nicht mit einer Sammlung echter Dateien. |
| Kommandozeile | 🟡 | `eh3d-launcher` führt dieselben Funktionen wie die Bibliothek aus und gibt das Ergebnis aus; jeder Fehler kommt als Meldung mit einem Exit-Code ungleich null zurück. |
| Tests | 🟡 | 298 Tests bestehen (`cargo test`), mit Normalfällen, Grenzfällen und beschädigten Eingaben sowie einem simulierten Programm, das abstürzt, neu gestartet wird, jedes Mal länger wartet und aufgegeben wird. |
| Sicherheit | 🟡 | Reines sicheres Rust (`forbid(unsafe_code)`): nichts gerät bei den übergebenen Dateien in Panik und ein schlechter Wert ist ein Fehler mit Begründung; keine unabhängige Prüfung. |
| Fenster | 🟠 | Geschrieben (egui, `--features gui`, Programm `eh3d-launcher-gui`): die letzten Projekte, Projekt öffnen oder anlegen, seine Dateien mit den Prüfungen der Kommandozeile hinzufügen und entfernen, und die Programme der Suite mit einer Schaltfläche zum Starten jedes Programms; seine Logik ist getestet, aber es wurde noch nicht auf einem Bildschirm angesehen. Außerdem speichert es ein Archivprojekt, zeigt seinen Verlauf und entfernt Einträge aus der Liste der letzten Projekte. |
| Echte Hardware | 🔴 | Nicht erprobt: nichts davon wurde an einer Maschine ausgeführt. |
| Dokumentation | 🟡 | README in acht Sprachen, das Changelog und die zwei aus `docs/` gezeichneten Bilder. |

## 🎯 Überblick

* **Veröffentlichte Versionen und Installation** (`src/releases.rs`, `src/install.rs`): Bei eingeschalteter Prüfung sagt `updates`, welche Programme eine neue Version haben, und `install NAME --yes` installiert eines. Ein Paket wird nur mit dem signierten Verzeichnis seiner Version (`eh3d-release.json` und `eh3d-release.json.sig`) und dem darin genannten SHA-256 angenommen; jede Version bekommt einen eigenen Ordner, nichts wird ausgeführt und nichts ersetzt. `launch` startet ein installiertes Programm, wenn keines gebaut ist.
* **Das Register** (`src/registry.rs`): Jedes Repository der Suite sagt in seiner `eh3d.project.json`, was es ist; der Launcher liest sie, überspringt beschädigte mit Begründung und meldet, welche Programme gebaut sind.
* **Der Starter** (`src/launch.rs`): startet ein Programm der Suite und startet es bei einem Fehler bis zu zweimal neu, mit sich verdoppelnder Wartezeit; ein Programm, das gut endet, wird in Ruhe gelassen.
* **Die Projektdatei** (`src/project.rs`, `.eh3dlist`): Name, die Dateien des Auftrags mit Art und SHA-256 und der Arbeitsnullpunkt; beim Lesen werden Pfade, die das Projekt verlassen, abgelehnt und das erste Format migriert. Ein Werkstücknullpunkt, der nicht aus zwei Zahlen besteht, wird abgelehnt und die Datei bleibt, wie sie ist. **Zuletzt verwendet** (`src/recent.rs`) merkt sich die letzten zehn.
* **Das Projekt als Archiv** (`src/archive.rs`, `.eh3d`): das Projekt mit seinen Dateien. `new-project` schreibt es, `add-layer` und `remove-layer` speichern sofort (eine Datei aus einem anderen Ordner wird zuerst in den Arbeitsordner `NAME_files` kopiert), und `save` schreibt diesen Ordner nur in den Zweig `manufacturing/` zurück; was das Archiv über jede Datei sagt, und alle anderen Zweige, bleiben erhalten. Eine geänderte Datei braucht `--accept-changes`, ein inzwischen von einem anderen Programm geänderter Auftrag wird ohne `--replace-job` nicht überschrieben, und `verify` und `info` sagen, ob Ordner und Archiv denselben Auftrag enthalten. Der Verlauf (`src/history.rs`) liegt neben den letzten Projekten.
* **Lokale Fertigung ohne Server** (`src/fabrication.rs`): für ein `.eh3d`-Projekt seine Fertigungszweige, ein neues signiertes Paket für die Fertigung je nach Profil, die Signatur des Projekts und der Import der zurückkommenden Ergebnisse, mit `eh3d-launcher fabrication ...` oder dem Abschnitt im Fenster. Die Schritte sind die von `eh3d-project` aus EH3D-COMMON und ergeben dieselben Bytes. Nichts wird geschrieben, ohne vorher angezeigt zu werden; nur mit erfundenen Projekten erprobt, nicht mit einer Fertigung.
* **Finden und Neustart:** Die Programmdatei wird über den `[[bin]]`-Namen der `Cargo.toml` gefunden (`eh3d-camdebug`, `eh3d-pnp` ...); ein Programm, das der Bediener absichtlich beendet hat (Signal) oder das seine Argumente abgelehnt hat (Exit-Code 1 oder 2), wird nicht neu gestartet: nur ein Absturz.
* **Das Fenster** (`src/window.rs`, `src/gui.rs`; `--features gui`, Programm `eh3d-launcher-gui`): die letzten Projekte, Projekt öffnen oder anlegen, seine Dateien mit denselben Prüfungen wie `add-layer` hinzufügen und entfernen, und die Programme der Suite mit einer Schaltfläche, die jedes mit dem Projekt startet. Zustand, Aktionen, Einstellungen und Wörter sind einfacher Code mit Tests; das Zeichnen ist dünn. Geschrieben, noch nicht auf einem Bildschirm gesehen.
* **Installierte Versionen und Aktualisierungen:** `retire` (oder die Schaltfläche im Fenster, nach einer Rückfrage) verschiebt eine installierte Version in den Ordner `.trash` der installierten Programme und löscht nichts; `installs` zeigt, was installiert und ausgemustert wurde; mit `updater = VOLLSTÄNDIGER_PFAD` in `launcher.cfg` startet `update` (oder die Schaltfläche neben einem Programm, nach einer Rückfrage) EH3D-UPDATER für dieses Projekt und zeigt, was er gemeldet hat. Nicht mit dem echten Updater erprobt.

## 🧩 Rolle in EH3D

EH3D-SUITE-LAUNCHER ist ein Programm der EH3D Fabrication Suite. Es arbeitet als Bibliothek, als Kommandozeile und, mit dem Feature `gui` gebaut, als Fenster (`eh3d-launcher-gui`) im gemeinsamen Aussehen der Suite. Es liest und schreibt einfache Dateien und lässt sich allein oder zwischen den anderen Programmen nutzen.

## 🏛️ Architektur

<p align="center">
  <img src="images/architecture.svg" alt="Architektur von EH3D-SUITE-LAUNCHER: wer es nutzt, was es enthält und wovon es abhängt" width="100%">
</p>


Wie die Teile dieses Repositorys zusammenpassen: wer es nutzt, was es enthält und wovon es abhängt. Das Bild wird aus `docs/architecture.json` gezeichnet und gegen den Code geprüft.

## 🖼️ Screenshots

<p align="center">
  <img src="images/screens/suite-launcher-01-window.png" alt="das Fenster mit dem Beispielprojekt und den Programmen der Suite" width="100%">
</p>

<p align="center"><em>Das Fenster mit dem Beispielprojekt aus `examples/` und einem Arbeitsbereich mit den Manifesten der Programme der Suite (keines gebaut). Das Bild wurde vom Bildmodus (`--shot`) des veröffentlichten Programms geschrieben.</em></p>

## ✨ Funktionen

* **Bibliothek und Kommandozeile:** Jeder Befehl von `eh3d-launcher` ist eine Funktion der Bibliothek, sodass ein anderes Programm der Suite ihn ohne Prozessstart aufrufen kann.
* **Tests mit beschädigten Eingaben:** Die Tests füttern auch leere Dateien, Datenmüll, riesige Zahlen und abgeschnittene Dateien; keiner darf in Panik geraten.
* **Kein Raten:** Ein unsinniger Wert ist ein Fehler, der sagt welcher und warum, nie ein Ergebnis, das nur richtig aussieht.
* **Größenlimit für gelesene Dateien:** Die Manifeste der Repositories und die Liste der letzten Projekte werden in der Kommandozeile und im Fenster nur gelesen, wenn sie nicht größer sind als `max_file_mib` in `launcher.cfg` (standardmäßig 16 MiB, 1 bis 1024), `launcher.cfg` selbst bis 1 MiB; ein zu großes Manifest wird wie jedes beschädigte Manifest mit dem Code `file_too_large` und seinem Namen übersprungen, `eh3d-launcher recent` endet bei einer zu großen Liste mit diesem Code und das Fenster startet mit leerer Liste. Die anderen Codes sind `file_unreadable` und `file_not_text`.
* **Kein unsafe-Code:** `#![forbid(unsafe_code)]` in Bibliothek und Programm.
* **Sicherere Listen und Projekte:** ein Ebenenpfad darf nicht `.` sein, kein von Windows abgelehnter Name (`CON`, `AUX`, `COM1` ...) und nicht auf Punkt oder Leerzeichen enden, zwei Ebenen, die sich nur in der Groß-/Kleinschreibung unterscheiden, sind eine, die Liste der zuletzt verwendeten Projekte behält den vollständigen Pfad einer vorhandenen Datei, und zwei gleichzeitige Läufe (`recent`, `add-layer`) verlieren die Änderung des anderen nicht, weil die Datei während der Änderung gesperrt ist; eine Ebene wird in Blöcken zu 64 KiB gehasht, bevor die Projektliste gesperrt wird, und ein durch ein Signal beendetes Programm wird als solches gemeldet und nicht als Fehler.

## 🔒 Sicherheit und Schutz

| Bedrohung | Schutz |
|---|---|
| Eine beschädigte, abgeschnittene oder leere Datei | keine Panik: die Tests schneiden gültige Eingaben an jeder Stelle ab und füttern Datenmüll |
| Eine unsinnige Zahl (negativ, nicht endlich, absurd groß) | wird mit einem Fehler abgelehnt, der den Wert nennt; nichts wird zu etwas Plausiblem gerundet |
| Ein Download, der nicht das Veröffentlichte ist | das Verzeichnis der Version muss eine gültige Signatur des EH3D-Schlüssels tragen und dieses Programm, Version, Paket, Größe und SHA-256 nennen; fehlt etwas oder weicht es ab, wird nichts installiert |
| Unsichere Speichernutzung | reines sicheres Rust mit `forbid(unsafe_code)` |

**Was nicht abgesichert ist:** Ein fehlerfrei erzeugtes Ergebnis ist kein geprüftes Ergebnis. Nichts hier kennt die Grenzen einer Maschine, und das Programm hatte keine unabhängige Prüfung. Eine Schwachstelle bitte privat melden (siehe [SECURITY.md](SECURITY.md)).

## 🔌 Schnittstellen

Die Bibliothek ist `eh3d_suite_launcher` (`use eh3d_suite_launcher::...`); die Kommandozeile ist `eh3d-launcher`. Die Befehle sind diese; jeder gibt sein Ergebnis auf der Standardausgabe aus und meldet einen Fehler auf der Fehlerausgabe mit einem Exit-Code ungleich null: 1 bei einem Scheitern der Arbeit (zum Beispiel eine Datei, die nicht gelesen werden kann) und 2, wenn die Befehlszeile falsch benutzt wurde (ein unbekannter Befehl oder eine unbekannte Option oder etwas, das ein Befehl braucht und fehlt). Das Netz nutzen nur `updates` und `install`, und nur wenn in `launcher.cfg` `check_updates = on` steht (oder das Kästchen im Fenster gesetzt ist); standardmäßig ist es aus. Ein beschädigtes Projekt ist ein Fehlschlag der Arbeit (1). Hilfe, Ergebnisse und Ablehnungen erscheinen in den acht Sprachen (`language` in `launcher.cfg`, sonst die des Systems).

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
eh3d-launcher retire NAME VERSION [--yes]        eine installierte Version in den Papierkorbordner verschieben (nie gelöscht)
eh3d-launcher installs                           was installiert und ausgemustert wurde
eh3d-launcher update NAME [--yes]                ein Programm mit EH3D-UPDATER aktualisieren (braucht updater = VOLLSTÄNDIGER_PFAD)
eh3d-launcher fabrication list FILE.eh3d         the branches of manufacture of a project
eh3d-launcher fabrication profiles               the profiles of a package for manufacture
eh3d-launcher fabrication export FILE OUT --profile NAME [--key KEYFILE] [--yes]   a signed package for a factory
eh3d-launcher fabrication sign FILE --key KEYFILE   sign the whole project
eh3d-launcher fabrication import FILE RESULTS [--pubkey KEY.pub] [--yes]   import the results of a factory
eh3d-launcher help                               the help, also --help or -h after a command
eh3d-launcher-gui [--shot FILE.png ...]          the window (a build with --features gui)
```

## ⚙️ Konfiguration

Die Konfigurationsdatei ist `launcher.cfg` im Ordner des Launchers, von `launch` und vom Fenster gelesen: Ihre Zeile `workspace = VOLLSTÄNDIGER_PFAD` ist der Ordner, aus dem Programme gestartet werden (nur bekannte Programme der Suite), und die optionalen Zeilen `language`, `max_restarts`, `backoff_ms`, `window_width` und `window_height` legen die Sprache des Fensters fest, wie oft ein abgestürztes Programm neu gestartet wird, die Wartezeit und die Größe des Fensters. `launcher.cfg.example` listet jeden Schlüssel mit Standardwert und Grenzen auf. Davon abgesehen: Was die Person wählt, wird als Argument der Kommandozeile angegeben (siehe Schnittstellen), und jeder Standardwert steht in der Hilfe des Befehls (`eh3d-launcher help`). Die Grenzen eines Werts sind benannte Konstanten im Code und durch Tests abgedeckt. Die Zeilen `check_updates = on` (standardmäßig aus) und `install_dir = VOLLSTÄNDIGER_PFAD` (Standard: der Ordner `apps` des Launchers) regeln die veröffentlichten Versionen. Die Zeile `updater = VOLLSTÄNDIGER_PFAD` (standardmäßig keine) nennt das Programm von EH3D-UPDATER, das `update` starten darf.

## 🚀 Schnellstart

Sie brauchen eine stabile Rust-Toolchain (1.95 oder neuer). Das Repository EH3D-COMMON muss neben diesem geklont sein: die gemeinsamen Crates werden von dort über den Pfad bezogen.

```bash
cargo build --release
cargo test
cargo run --release -- list --workspace ..
cargo run --release -- fabrication profiles
# das Fenster (braucht das Feature gui)
cargo build --release --features gui
cargo run --release --features gui --bin eh3d-launcher-gui
cargo run --release --features gui --bin eh3d-launcher-gui -- --shot screen.png --open examples/workspace --open examples/demo/demo.eh3dlist   # a picture of the window
```

Um ein Bild des Fensters aufzunehmen, ohne es von Hand zu öffnen, starten Sie es mit `--shot DATEI.png` (auch `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`): Es öffnet sich in dieser Größe, speichert das PNG, behält keine Einstellungen und schließt sich selbst (Exit-Code 0, wenn die Datei geschrieben wurde, 1, wenn nicht, 2 bei falschen Argumenten).

## 🧪 Tests

Die Suite hat 298 Tests (`cargo test`, in der CI unter Windows und Linux). Sie prüfen Normalfälle, Grenzfälle und beschädigte Eingaben: leere Dateien, Datenmüll und abgeschnittene Dateien lösen nie eine Panik aus. Die CI führt außerdem `cargo fmt --check`, `cargo clippy` (auch mit `--features gui`) mit Warnungen als Fehlern und `python -I tools/ci_validate.py` aus.

## 🏗️ Build und Veröffentlichung

Die Version steht in `Cargo.toml` und in `eh3d.project.json`; jede Version hat ihren Eintrag in [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` bauen das Programm, `test.bat` / `test.sh` führen die Tests aus und `run.bat` / `run.sh` starten es mit einem Beispiel. Releases erscheinen auf GitHub.

### Downloads

Jedes Release enthält das Kommandozeilenprogramm und das Fenster für Windows (64 und 32 Bit), Linux (64 Bit) und macOS (Apple Silicon und Intel) als `<Name>-<Version>-<System>.zip` (Windows) oder `.tar.gz` mit den beiden Programmen, der Lizenz, der Readme, dem Symbol und `launcher.cfg.example`. Die Dateien werden von GitHub Actions gebaut stehen mit ihrem SHA-256 in `eh3d-release.json` und sind mit dem EH3D-Schlüssel signiert (die `.sig`-Datei neben jeder). Um einen Download zu prüfen, vergleichen Sie seinen Hash mit der danebenliegenden `.sha256`-Datei (`sha256sum -c`). Jede Version hat außerdem eine Datei `SHA256SUMS` mit dem SHA-256 aller ihrer Dateien (`sha256sum -c --ignore-missing SHA256SUMS`); Versionen, die vor der Einführung dieser Datei veröffentlicht wurden, haben sie nicht.

## 📂 Struktur des Repositorys

<p align="center">
  <img src="images/repository-structure.svg" alt="Struktur des Repositorys EH3D-SUITE-LAUNCHER" width="100%">
</p>

<details>
<summary>Textversion des Baums</summary>

```text
EH3D-SUITE-LAUNCHER/
├── src/
│   ├── archive.rs                               ein Projekt und seine Dateien in einem .eh3d-Archiv gepackt und entpackt
│   ├── browse.rs                                die Dateiliste des Fensters zum Öffnen einer Datei
│   ├── cli_text.rs                              Hilfe und Sätze der Befehlszeile in den acht Sprachen
│   ├── fab_cli.rs                               die fabrication-Befehle der Befehlszeile
│   ├── fab_text.rs                              die Sätze der lokalen Fertigung in den acht Sprachen
│   ├── fab_window.rs                            der Abschnitt lokale Fertigung des Fensters, ohne Bildschirm
│   ├── fabrication.rs                           lokale Fertigung: Zweige, Paket je Profil, Signatur und Ergebnisse
│   ├── gui.rs                                   das Fenster (egui, mit dem Feature gui): zeichnet den Zustand und gibt weiter, was die Person tut
│   ├── gui_main.rs                              das Fenster als eigenes Programm, unter Windows ohne Konsole
│   ├── history.rs                               was mit den Projekten geschah, das Neueste zuerst
│   ├── install.rs                               die aus den Veröffentlichungen installierten Programme, ein Ordner je Version
│   ├── lang.rs                                  die Wörter des Fensters in den acht Sprachen
│   ├── launch.rs                                ein Programm starten und bei Fehlern neu starten
│   ├── limit.rs                                 Dateien mit Größenlimit lesen, ein Code je Ablehnung
│   ├── lib.rs                                   die Bibliothek: was jeder Befehl nutzt
│   ├── main.rs                                  die Kommandozeile
│   ├── project.rs                               die Projektliste: ihre Dateien mit Art und SHA-256
│   ├── recent.rs                                die Liste der letzten Projekte, das neueste zuerst
│   ├── registry.rs                              die Programme der Suite, über ihre Manifeste gefunden
│   ├── releases.rs                              die veröffentlichten Versionen, geprüft mit dem signierten Verzeichnis
│   ├── settings.rs                              die Einstellungen aus launcher.cfg: Sprache, Neustarts und Fenstergröße
│   ├── shot.rs                                  der Bildmodus des Fensters (--shot): seine Argumente, ohne Bildschirm gelesen und geprüft
│   ├── sshsig.rs                                die Prüfung der OpenSSH-Signatur des Veröffentlichungsschlüssels
│   ├── store.rs                                 der Teil des Fensters zu veröffentlichten Versionen und installierten Programmen
│   ├── updater.rs                               die Aufrufe von EH3D-UPDATER (nur mit updater = VOLLSTÄNDIGER_PFAD)
│   └── window.rs                                der Zustand des Fensters ohne Bildschirm: Programme, Projekte, Dateien und Start
├── tests/
│   ├── fabrication.rs                           Tests der lokalen Fertigung, gegen eh3d-project falls angegeben
│   ├── launcher.rs                              Tests von Bibliothek und Kommandozeile
│   ├── project_archive.rs                       Tests von Archivprojekt, Verlauf und Befehlszeile
│   ├── releases.rs                              Tests der veröffentlichten Versionen und der Installation gegen einen Server dieses Rechners
│   ├── read_limit.rs                            Tests des Größenlimits der gelesenen Dateien
│   ├── shot_sample.rs                           Tests der Beispiele im Fenster eines Bildes
│   └── reqs.rs                                  Tests des Anforderungsregisters
├── examples/
│   ├── workspace/                               Beispiel-Manifeste von Programmen der Suite, für das Fenster eines Bildes
│   └── demo/                                    eine Beispiel-Projektliste mit drei Dateien und ihren Prüfsummen
├── docs/
│   ├── architecture.json                        Daten des Architektur-Bildes
│   ├── NOT_YET.md                               gute Ideen außerhalb dieser Version, mit Grund und Zeitpunkt
│   ├── REQUIREMENTS.md                          das Register der Anforderungen: Stand, Nachweis und Test jeder einzelnen
│   ├── SCOPE.md                                 wofür es da ist, was es nicht tut und was es nie entscheidet
│   ├── STATUS.md                                was es gibt, was fehlt und was offen ist
│   └── structure.json                           Daten des Struktur-Bildes
├── tools/                                       CI-Prüfung, README-Prüfung und die Bildwerkzeuge
├── images/                                      Banner und die Bilder von Architektur und Repository-Struktur
├── .github/                                     CI- und Release-Workflows, Vorlagen für Issues und Pull Requests
├── eh3d.project.json                            Manifest: Version, Rolle, Reifegrad und Build-Befehl
├── Cargo.toml Cargo.lock                        der Workspace und seine festgelegten Abhängigkeiten
├── rust-toolchain.toml                          die festgelegte Rust-Toolchain
├── CHANGELOG.md                                 was sich in jeder Version geändert hat
├── AGENTS.md                                    die Regeln für alle, die das Repository ändern
├── SECURITY.md SUPPORT.md                       Schwachstellen melden und Fragen stellen
├── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   Mitwirken, Verhaltenskodex und Lizenz
└── launcher.cfg.example                         alle Einstellungen von launcher.cfg mit ihrem Standardwert
```

</details>

## 🗺️ Roadmap und bekannte Grenzen

**Bekannte Grenzen heute**

* Das Fenster ist geschrieben und seine Logik getestet, wurde aber noch nicht auf einem Bildschirm angesehen.
* Es wurde weder an einer Maschine noch mit einer Sammlung echter Dateien erprobt und hatte keine unabhängige Prüfung.
* Er findet noch keine Maschinen im Netz und aktualisiert nichts von selbst (Prüfen und Installieren verlangt eine Person; EH3D-UPDATER aktualisiert den Server und seine Knoten); die Installation aus echten Versionen ist noch nicht erprobt. Das Projekt ist ein `.eh3d`-Archiv, an dem im Ordner daneben gearbeitet wird; kein anderes Programm der Suite wurde mit einem vom Launcher geschriebenen Archiv erprobt, und erprobt wurde nur mit erfundenen Dateien. Eine `.eh3dlist` ist eine JSON-Datei, die nur auf die Dateien zeigt.

**Als Nächstes**

* Die Maschinen der Werkstatt im Netz finden und die Installation aus den veröffentlichten Versionen auf jedem System erproben.
* Das Fenster auf einem Bildschirm jedes Systems ansehen und das Gefundene anpassen.
* Mit echten Dateien und den anderen Programmen der Suite ausprobieren.

## 🌍 Sprachen

README und Texte gibt es auf Englisch, Spanisch, Französisch, Italienisch, Deutsch, Chinesisch, Japanisch und europäischem Portugiesisch.

## 🔗 Verwandte Projekte

* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): der Projektcontainer und die gemeinsamen Typen der Suite
* [EH3D-UPDATER](https://github.com/JuanenRac/EH3D-UPDATER): der Updater der Suite
* [EH3D-DRILLPRO](https://github.com/JuanenRac/EH3D-DRILLPRO): das Bohrprogramm
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): das Konturfräsprogramm
* [EH3D-BUNGARD-GUI](https://github.com/JuanenRac/EH3D-BUNGARD-GUI): das Fenster der Bungard-Maschinen
* [EH3D-PHOENIX-CNC](https://github.com/JuanenRac/EH3D-PHOENIX-CNC): das Maschinensteuerungsprogramm

## 📚 Dokumentation

* [Changelog](CHANGELOG.md)
* [Umfang](docs/SCOPE.md): wofür das Programm da ist, was es nicht tut und was es nie entscheidet.
* [Anforderungen](docs/REQUIREMENTS.md): das Register der Fähigkeiten, der Stand jeder einzelnen und der Test, der sie zeigt.
* [Stand](docs/STATUS.md): was es gibt, was fehlt und was noch offen ist.
* [Noch nicht](docs/NOT_YET.md): gute Ideen, die in dieser Version fehlen.
* [Regeln für Änderungen am Repository](AGENTS.md): die Regeln für alle, die das Repository ändern.
* [Architektur- und Strukturdaten](docs/architecture.json): die Daten, aus denen die beiden Bilder gezeichnet werden.

## 🤝 Mitwirken und Community

* Vor einem Pull Request `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` und `python -I tools/ci_validate.py` ausführen: alles muss bestehen. Siehe [CONTRIBUTING.md](CONTRIBUTING.md) und den [Verhaltenskodex](CODE_OF_CONDUCT.md).
* Die README gibt es in acht Sprachen: Eine Textänderung erfolgt in allen acht Dateien, und die zwei Bilder werden aus `docs/architecture.json` und `docs/structure.json` mit `tools/make_architecture.py` und `tools/make_structure.py` gezeichnet.
* Eine Schwachstelle privat melden: [SECURITY.md](SECURITY.md). Fragen, Ideen und Berichte: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LIZENZ

Software: GPL-3.0-or-later. Siehe [LICENSE](LICENSE). Die Hardware-Entwürfe der Suite verwenden die CERN OHL-S.
