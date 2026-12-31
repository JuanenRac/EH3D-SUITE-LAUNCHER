<!-- =============================================================================
EH3D-SUITE-LAUNCHER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-SUITE-LAUNCHER banner" width="100%">
</p>

# 📖 EH3D-SUITE-LAUNCHER

<p align="center"><a href="README.md">🇺🇸 English</a> | 🇪🇸 <b>Español</b> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### El centro de la EH3D Fabrication Suite: encuentra los programas, los arranca y guarda el archivo de proyecto

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.1.8-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Comprobación de honestidad - lo que funciona hoy:** una biblioteca Rust y un programa de línea de comandos (`eh3d-launcher`) con 298 pruebas que se ejecutan en un ordenador: encuentra los programas de la suite por sus manifiestos, los arranca y los vuelve a arrancar si fallan, guarda los proyectos recientes y escribe y comprueba el archivo de proyecto con el SHA-256 de cada archivo. Una ventana (`eh3d-launcher-gui`, compilada con la característica `gui`) está escrita y su lógica está probada, pero no se ha mirado en una pantalla; nada se ha probado en una máquina y nada se ha comprobado con una colección de archivos reales.

---

> **Estado de seguridad:** este programa no controla ninguna máquina y no es un sistema de seguridad. Lo que produce debe revisarlo una persona antes de ejecutar nada en una máquina; nada de esto se ha ejecutado en hardware real.


## 📋 De un vistazo

| | |
|---|---|
| Versión | `0.1.8` |
| Madurez | Funcional |
| Pruebas | 298 |
| Pila tecnológica | Rust |
| En hardware real | No probado: nada de esto se ha ejecutado en una máquina |

**Ir a:** [Resumen](#-resumen) · [Arquitectura](#-arquitectura) · [Inicio rápido](#-inicio-rápido) · [Pruebas](#-pruebas) · [Estructura](#-estructura-del-repositorio) · [Relacionados](#-proyectos-relacionados)

## 🚦 Estado del proyecto

Cada línea es una parte de este repositorio y la luz dice hasta dónde llega hoy. Se escribe con lo que el repositorio puede demostrar (pruebas, compilaciones, ejecuciones), no con lo previsto.

🟢 Hecho y verificado · 🟡 Funciona, con límites conocidos · 🟠 Hecho a medias o sin verificar · 🔴 Sin hacer o sin funcionar

| Área | Estado | Qué significa aquí |
|---|---|---|
| Núcleo | 🟡 | encuentra los programas de la suite por sus manifiestos, los arranca y los vuelve a arrancar si fallan, guarda los proyectos recientes y escribe y comprueba el archivo de proyecto con el SHA-256 de cada archivo; probado en un ordenador con entradas normales y dañadas, no con una colección de archivos reales. |
| Línea de comandos | 🟡 | `eh3d-launcher` ejecuta las mismas funciones que la biblioteca e imprime el resultado; cada error vuelve como mensaje y un código de salida distinto de cero. |
| Pruebas | 🟡 | 298 pruebas pasan (`cargo test`), con casos normales, casos límite y entradas dañadas, y un programa simulado que falla, se vuelve a iniciar, espera más cada vez y se abandona. |
| Seguridad | 🟡 | Rust seguro y simple (`forbid(unsafe_code)`): nada entra en pánico con los archivos recibidos y un valor malo es un error con su motivo; sin revisión independiente. |
| Ventana | 🟠 | Escrita (egui, `--features gui`, programa `eh3d-launcher-gui`): los proyectos recientes, abrir o crear un proyecto, añadir y quitar sus archivos con las comprobaciones de la línea de comandos y los programas de la suite con un botón para iniciar cada uno; su lógica está probada, pero aún no se ha mirado en una pantalla. También guarda un proyecto de paquete, muestra su historial y quita entradas de la lista de recientes. |
| Hardware real | 🔴 | No probado: nada de esto se ha ejecutado en una máquina. |
| Documentación | 🟡 | README en ocho idiomas, el registro de cambios y las dos imágenes dibujadas desde `docs/`. |

## 🎯 Resumen

* **Versiones publicadas e instalación** (`src/releases.rs`, `src/install.rs`): con la comprobación activada, `updates` dice qué programas tienen una versión nueva e `install NAME --yes` instala uno. Un paquete solo se acepta con el registro firmado de su versión (`eh3d-release.json` y `eh3d-release.json.sig`) y el SHA-256 que este da; cada versión va a su propia carpeta, no se ejecuta nada ni se sustituye nada. `launch` inicia un programa instalado cuando no hay ninguno compilado.
* **El registro** (`src/registry.rs`): cada repositorio de la suite dice lo que es en su `eh3d.project.json`; el launcher los lee, salta los dañados indicando el motivo y dice qué programas están compilados.
* **El lanzador** (`src/launch.rs`): arranca un programa de la suite y, si termina con error, lo vuelve a arrancar hasta dos veces con una espera que se duplica; un programa que termina bien se deja en paz.
* **El archivo de proyecto** (`src/project.rs`, `.eh3dlist`): el nombre, los archivos del trabajo con su tipo y SHA-256 y el cero de trabajo; al leer rechaza rutas que salen del proyecto y migra el primer formato. Un cero de trabajo que no son dos números se rechaza y el archivo se deja como está. **Proyectos recientes** (`src/recent.rs`) guarda los diez últimos.
* **El proyecto como paquete** (`src/archive.rs`, `.eh3d`): el proyecto con sus archivos. `new-project` lo escribe, `add-layer` y `remove-layer` lo guardan al momento (un archivo de otra carpeta se copia antes a la carpeta de trabajo `NAME_files`) y `save` devuelve esa carpeta solo a la rama `manufacturing/`, conservando lo que el paquete dice de cada archivo y las demás ramas. Un archivo cambiado pide `--accept-changes`, un trabajo que otro programa haya cambiado desde entonces no se pisa sin `--replace-job`, y `verify` e `info` dicen si la carpeta y el paquete contienen el mismo trabajo. El historial de lo hecho (`src/history.rs`) se guarda junto a los proyectos recientes.
* **Fabricación local, sin servidor** (`src/fabrication.rs`): para un proyecto `.eh3d`, sus ramas de fabricación, un paquete nuevo y firmado para la fábrica según el perfil, la firma del proyecto y la importación de los resultados que vuelven, con `eh3d-launcher fabrication ...` o la sección de la ventana. Los pasos son los de `eh3d-project` de EH3D-COMMON y dan los mismos bytes. No se escribe nada sin haberlo mostrado antes; probado solo con proyectos inventados, no con una fábrica.
* **Búsqueda y reinicio:** el binario de un programa se encuentra por el nombre `[[bin]]` de su `Cargo.toml` (`eh3d-camdebug`, `eh3d-pnp`...), y un programa que el operador cerró a propósito (una señal) o que rechazó sus argumentos (código de salida 1 o 2) no se vuelve a lanzar: solo un fallo grave sí.
* **La ventana** (`src/window.rs`, `src/gui.rs`; `--features gui`, programa `eh3d-launcher-gui`): los proyectos recientes, abrir o crear un proyecto, añadir y quitar sus archivos con las mismas comprobaciones que `add-layer` y los programas de la suite con un botón para iniciar cada uno con el proyecto. El estado, las acciones, los ajustes y las palabras son código simple con pruebas; el dibujo es fino. Escrita, aún no vista en una pantalla.
* **Versiones instaladas y actualizaciones:** `retire` (o el botón de la ventana, tras una pregunta) mueve una versión instalada a la carpeta `.trash` de los programas instalados y no borra nada; `installs` muestra lo que se instaló y se retiró; con `updater = RUTA_COMPLETA` en `launcher.cfg`, `update` (o el botón junto a un programa, tras una pregunta) ejecuta EH3D-UPDATER para ese proyecto y muestra lo que dijo. No probado con el actualizador real.

## 🧩 Papel en EH3D

EH3D-SUITE-LAUNCHER es un programa de la EH3D Fabrication Suite. Funciona como biblioteca, como línea de comandos y, compilado con la característica `gui`, como ventana (`eh3d-launcher-gui`) con el aspecto que comparten los demás programas de la suite. Lee y escribe archivos simples, así que puede usarse solo o entre los demás programas.

## 🏛️ Arquitectura

<p align="center">
  <img src="images/architecture.svg" alt="Arquitectura de EH3D-SUITE-LAUNCHER: quién lo usa, qué contiene y de qué depende" width="100%">
</p>


Cómo encajan las partes de este repositorio: quién lo usa, qué contiene y de qué depende. La imagen se dibuja desde `docs/architecture.json` y se comprueba con el código.

## 🖼️ Capturas de pantalla

<p align="center">
  <img src="images/screens/suite-launcher-01-window.png" alt="la ventana con el proyecto de ejemplo y los programas de la suite" width="100%">
</p>

<p align="center"><em>La ventana con el proyecto de ejemplo de `examples/` y un espacio de trabajo con los manifiestos de los programas de la suite (ninguno compilado). La imagen la escribió el modo de imagen (`--shot`) del programa publicado.</em></p>

## ✨ Funciones

* **Biblioteca y línea de comandos:** cada orden de `eh3d-launcher` es una función de la biblioteca, así que otro programa de la suite puede llamarla sin lanzar un proceso.
* **Pruebas con entradas dañadas:** las pruebas también dan archivos vacíos, basura, números enormes y archivos cortados, y ninguna puede provocar un pánico.
* **Sin adivinar:** un valor que no tiene sentido es un error que dice cuál y por qué, nunca un resultado que solo lo parece.
* **Límite de tamaño de los archivos que lee:** los manifiestos de los repositorios y la lista de proyectos recientes se leen solo si no pesan más que `max_file_mib` de `launcher.cfg` (16 MiB por defecto, de 1 a 1024), en la línea de comandos y en la ventana, y el propio `launcher.cfg` hasta 1 MiB; un manifiesto demasiado grande se omite con el código `file_too_large` y su nombre como cualquier otro manifiesto dañado, `eh3d-launcher recent` termina con ese código si la lista es demasiado grande y la ventana arranca con la lista vacía. Los otros códigos son `file_unreadable` y `file_not_text`.
* **Sin código unsafe:** `#![forbid(unsafe_code)]` en la biblioteca y el programa.
* **Listas y proyectos más seguros:** la ruta de una capa no puede ser `.`, un nombre que Windows rechaza (`CON`, `AUX`, `COM1`...) ni acabar en punto o espacio, dos capas que solo se diferencian en mayúsculas son una, la lista de recientes guarda la ruta completa de un archivo que existe y dos ejecuciones a la vez (`recent`, `add-layer`) no pierden el cambio de la otra porque el archivo se bloquea mientras se modifica, una capa se resume en bloques de 64 KiB antes de bloquear la lista del proyecto y un programa terminado por una señal se dice así y no como un fallo.

## 🔒 Seguridad y protección

| Amenaza | Defensa |
|---|---|
| Un archivo dañado, cortado o vacío | sin pánico: las pruebas cortan una entrada válida en cada posición y dan basura |
| Un número sin sentido (negativo, no finito, absurdamente grande) | se rechaza con un error que nombra el valor; nada se redondea hasta parecer plausible |
| Una descarga que no es lo que se publicó | el registro de la versión tiene que llevar una firma válida de la clave de EH3D y nombrar este programa, versión, paquete, tamaño y SHA-256; si falta algo o difiere, no se instala nada |
| Uso inseguro de memoria | Rust seguro y simple con `forbid(unsafe_code)` |

**Lo que no se defiende:** un resultado producido sin errores no es un resultado verificado. Nada de esto conoce los límites de una máquina y el programa no ha tenido revisión independiente. Informe de una vulnerabilidad en privado (véase [SECURITY.md](SECURITY.md)).

## 🔌 Interfaces

La biblioteca es `eh3d_suite_launcher` (`use eh3d_suite_launcher::...`); la línea de comandos es `eh3d-launcher`. Las órdenes son estas; cada una imprime su resultado por la salida estándar e informa de un error por la salida de errores con un código de salida distinto de cero: 1 si falló el trabajo (por ejemplo un archivo que no se puede leer) y 2 si la línea de comandos se usó mal (un comando u opción desconocidos, o algo que un comando necesita y falta). La red solo la usan `updates` e `install`, y solo cuando `launcher.cfg` dice `check_updates = on` (o se marca la casilla de la ventana); está apagada de serie. Un proyecto dañado es un fallo del trabajo (1). La ayuda, los resultados y los rechazos salen en los ocho idiomas (`language` de `launcher.cfg`, o el del sistema).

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
eh3d-launcher retire NAME VERSION [--yes]        mover una versión instalada a la papelera (nunca se borra)
eh3d-launcher installs                           lo que se instaló y se retiró
eh3d-launcher update NAME [--yes]                actualizar un programa con EH3D-UPDATER (necesita updater = RUTA_COMPLETA)
eh3d-launcher fabrication list FILE.eh3d         the branches of manufacture of a project
eh3d-launcher fabrication profiles               the profiles of a package for manufacture
eh3d-launcher fabrication export FILE OUT --profile NAME [--key KEYFILE] [--yes]   a signed package for a factory
eh3d-launcher fabrication sign FILE --key KEYFILE   sign the whole project
eh3d-launcher fabrication import FILE RESULTS [--pubkey KEY.pub] [--yes]   import the results of a factory
eh3d-launcher help                               the help, also --help or -h after a command
eh3d-launcher-gui [--shot FILE.png ...]          the window (a build with --features gui)
```

## ⚙️ Configuración

El archivo de configuración es `launcher.cfg` en la carpeta del lanzador, leído por `launch` y por la ventana: su línea `workspace = RUTA_COMPLETA` es la carpeta desde la que se inician los programas (solo los programas conocidos de la suite), y las líneas opcionales `language`, `max_restarts`, `backoff_ms`, `window_width` y `window_height` fijan el idioma de la ventana, cuántas veces se vuelve a iniciar un programa que se ha caído, el tiempo de espera y el tamaño de la ventana. `launcher.cfg.example` enumera cada clave con su valor por defecto y sus límites. Aparte de eso, lo que elige la persona se da como argumentos de la línea de comandos (véase Interfaces) y cada valor por defecto está escrito en la ayuda de la orden (`eh3d-launcher help`). Los límites de un valor son constantes con nombre del código y las pruebas los cubren. Las líneas `check_updates = on` (apagada de serie) e `install_dir = RUTA_COMPLETA` (por defecto: la carpeta `apps` del lanzador) gobiernan las versiones publicadas. La línea `updater = RUTA_COMPLETA` (ninguna por defecto) indica el programa de EH3D-UPDATER que `update` puede ejecutar.

## 🚀 Inicio rápido

Necesita una cadena de herramientas Rust estable (1.95 o más reciente). El repositorio EH3D-COMMON debe estar clonado junto a este: las bibliotecas compartidas se toman de él por ruta.

```bash
cargo build --release
cargo test
cargo run --release -- list --workspace ..
cargo run --release -- fabrication profiles
# la ventana (necesita la característica gui)
cargo build --release --features gui
cargo run --release --features gui --bin eh3d-launcher-gui
cargo run --release --features gui --bin eh3d-launcher-gui -- --shot screen.png --open examples/workspace --open examples/demo/demo.eh3dlist   # a picture of the window
```

Para sacar una captura de la ventana sin abrirla a mano, ejecútelo con `--shot ARCHIVO.png` (también `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`): se abre con ese tamaño, guarda el PNG, no guarda ajustes y se cierra solo (código de salida 0 si se escribió el archivo, 1 si no, 2 si los argumentos están mal).

## 🧪 Pruebas

El conjunto tiene 298 pruebas (`cargo test`, ejecutadas en Windows y Linux en el CI). Comprueban los casos normales, los casos límite y las entradas dañadas: archivos vacíos, basura y archivos cortados nunca provocan un pánico. El CI ejecuta además `cargo fmt --check`, `cargo clippy` (también con `--features gui`) con las advertencias como errores y `python -I tools/ci_validate.py`.

## 🏗️ Compilación y publicación

La versión está en `Cargo.toml` y en `eh3d.project.json`; cada versión tiene su entrada en [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilan el programa, `test.bat` / `test.sh` ejecutan las pruebas y `run.bat` / `run.sh` lo ejecutan con un ejemplo. Las versiones se publican en GitHub.

### Descargas

Cada versión trae el programa de línea de comandos y la ventana para Windows (64 y 32 bits), Linux (64 bits) y macOS (Apple silicon e Intel), como `<nombre>-<versión>-<sistema>.zip` (Windows) o `.tar.gz` con los dos programas, la licencia, el readme, el icono y `launcher.cfg.example`. Los archivos los compila GitHub Actions van con su SHA-256 en `eh3d-release.json` y están firmados con la clave de EH3D (el archivo `.sig` junto a cada uno). Para comprobar una descarga, compare su hash con el archivo `.sha256` que la acompaña (`sha256sum -c`). Cada versión tiene además un archivo `SHA256SUMS` con el SHA-256 de todos sus archivos (`sha256sum -c --ignore-missing SHA256SUMS`); las versiones publicadas antes de añadir este archivo no lo tienen.

## 📂 Estructura del repositorio

<p align="center">
  <img src="images/repository-structure.svg" alt="Estructura del repositorio EH3D-SUITE-LAUNCHER" width="100%">
</p>

<details>
<summary>Versión en texto del árbol</summary>

```text
EH3D-SUITE-LAUNCHER/
├── src/
│   ├── archive.rs                               un proyecto y sus archivos empaquetados en un paquete .eh3d y desempaquetados
│   ├── browse.rs                                la lista de archivos de la ventana que abre un archivo
│   ├── cli_text.rs                              la ayuda y las frases de la línea de comandos en los ocho idiomas
│   ├── fab_cli.rs                               las órdenes fabrication de la línea de comandos
│   ├── fab_text.rs                              las frases de la fabricación local en los ocho idiomas
│   ├── fab_window.rs                            la sección de fabricación local de la ventana, sin pantalla
│   ├── fabrication.rs                           fabricación local: ramas, paquete por perfil, firma y resultados
│   ├── gui.rs                                   la ventana (egui, con la característica gui): dibuja el estado y transmite lo que hace la persona
│   ├── gui_main.rs                              la ventana como programa propio, sin consola en Windows
│   ├── history.rs                               lo que se ha hecho con los proyectos, lo más nuevo primero
│   ├── install.rs                               los programas instalados desde las versiones publicadas, una carpeta por versión
│   ├── lang.rs                                  las palabras de la ventana en los ocho idiomas
│   ├── launch.rs                                arrancar un programa y volver a arrancarlo si falla
│   ├── limit.rs                                 archivos leídos con límite de tamaño y un código por rechazo
│   ├── lib.rs                                   la biblioteca: lo que usa cada orden
│   ├── main.rs                                  la línea de comandos
│   ├── project.rs                               la lista del proyecto: sus archivos con tipo y SHA-256
│   ├── recent.rs                                la lista de proyectos recientes, el más nuevo primero
│   ├── registry.rs                              los programas de la suite, hallados por sus manifiestos
│   ├── releases.rs                              las versiones publicadas, comprobadas con el registro firmado de cada versión
│   ├── settings.rs                              los ajustes de launcher.cfg: idioma, reinicios y tamaño de la ventana
│   ├── shot.rs                                  el modo de captura de la ventana (--shot): sus argumentos, leídos y comprobados sin pantalla
│   ├── sshsig.rs                                la comprobación de la firma OpenSSH de la clave de las versiones
│   ├── store.rs                                 la parte de la ventana sobre versiones publicadas y programas instalados
│   ├── updater.rs                               las llamadas a EH3D-UPDATER (solo con updater = RUTA_COMPLETA)
│   └── window.rs                                el estado de la ventana sin pantalla: programas, proyectos, archivos e inicio de programas
├── tests/
│   ├── fabrication.rs                           pruebas de la fabricación local, contra eh3d-project si se indica
│   ├── launcher.rs                              pruebas de la biblioteca y la línea de comandos
│   ├── project_archive.rs                       pruebas del proyecto como paquete, el historial y la línea de comandos
│   ├── releases.rs                              pruebas de las versiones publicadas y la instalación, contra un servidor de este ordenador
│   ├── read_limit.rs                            pruebas del límite de tamaño de los archivos que se leen
│   ├── shot_sample.rs                           pruebas de las muestras en la ventana de una captura
│   └── reqs.rs                                  pruebas del registro de requisitos
├── examples/
│   ├── workspace/                               manifiestos de muestra de programas de la suite, para mostrar en la ventana de una captura
│   └── demo/                                    una lista de proyecto de muestra con tres archivos y sus sumas de comprobación
├── docs/
│   ├── architecture.json                        datos de la imagen de Arquitectura
│   ├── NOT_YET.md                               buenas ideas fuera de esta versión, con el porqué y el cuándo
│   ├── REQUIREMENTS.md                          el registro de requisitos: estado, evidencia y la prueba de cada uno
│   ├── SCOPE.md                                 para qué sirve, qué no hará y qué no decide nunca
│   ├── STATUS.md                                qué existe, qué falta y qué sigue abierto
│   └── structure.json                           datos de la imagen de Estructura
├── tools/                                       comprobación del CI y del README y herramientas de imágenes
├── images/                                      banner y las imágenes de Arquitectura y Estructura del repositorio
├── .github/                                     flujos de CI y de publicación, plantillas de issues y pull requests
├── eh3d.project.json                            manifiesto: versión, rol, madurez y comando de compilación
├── Cargo.toml Cargo.lock                        el workspace y sus dependencias fijadas
├── rust-toolchain.toml                          la toolchain de Rust fijada
├── CHANGELOG.md                                 qué cambió en cada versión
├── AGENTS.md                                    las reglas para quien cambie el repositorio
├── SECURITY.md SUPPORT.md                       cómo informar de una vulnerabilidad y dónde preguntar
├── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   cómo contribuir, el código de conducta y la licencia
└── launcher.cfg.example                         todos los ajustes de launcher.cfg con su valor por defecto
```

</details>

## 🗺️ Hoja de ruta y límites conocidos

**Límites conocidos hoy**

* La ventana está escrita y su lógica está probada, pero aún no se ha mirado en una pantalla.
* No se ha probado en una máquina ni con una colección de archivos reales y no ha tenido revisión independiente.
* Todavía no descubre máquinas en la red ni actualiza nada por sí solo (comprobar e instalar lo pide una persona; EH3D-UPDATER actualiza el servidor y sus nodos); la instalación desde versiones reales aún no se ha probado. El proyecto es un paquete `.eh3d` que se trabaja en la carpeta de al lado; ningún otro programa de la suite se ha probado con un paquete escrito por el lanzador, y solo se ha probado con archivos inventados. Un `.eh3dlist` es un archivo JSON que solo apunta a los archivos.

**Siguiente**

* Descubrir las máquinas del taller en la red y probar la instalación desde las versiones publicadas en cada sistema.
* Mirar la ventana en una pantalla de cada sistema y ajustar lo que se encuentre.
* Probarlo con archivos reales y con los demás programas de la suite.

## 🌍 Idiomas

El README y los textos existen en inglés, español, francés, italiano, alemán, chino, japonés y portugués de Portugal.

## 🔗 Proyectos relacionados

* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): el contenedor de proyecto y los tipos compartidos de la suite
* [EH3D-UPDATER](https://github.com/JuanenRac/EH3D-UPDATER): el actualizador de la suite
* [EH3D-DRILLPRO](https://github.com/JuanenRac/EH3D-DRILLPRO): el programa de taladrado
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): el programa de fresado de contorno
* [EH3D-BUNGARD-GUI](https://github.com/JuanenRac/EH3D-BUNGARD-GUI): la ventana de las máquinas Bungard
* [EH3D-PHOENIX-CNC](https://github.com/JuanenRac/EH3D-PHOENIX-CNC): el programa de control de máquina

## 📚 Documentación

* [Registro de cambios](CHANGELOG.md)
* [Alcance](docs/SCOPE.md): para qué sirve el programa, qué no hará y qué no decide nunca.
* [Requisitos](docs/REQUIREMENTS.md): el registro de capacidades, el estado de cada una y la prueba que la muestra.
* [Estado](docs/STATUS.md): qué existe, qué falta y qué sigue abierto.
* [Todavía no](docs/NOT_YET.md): buenas ideas que quedan fuera de esta versión.
* [Reglas para cambiar el repositorio](AGENTS.md): las reglas para quien cambie el repositorio.
* [Datos de arquitectura y estructura](docs/architecture.json): los datos con los que se dibujan las dos imágenes.

## 🤝 Contribuir y comunidad

* Antes de una pull request ejecute `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` y `python -I tools/ci_validate.py`: todo debe pasar. Véanse [CONTRIBUTING.md](CONTRIBUTING.md) y el [código de conducta](CODE_OF_CONDUCT.md).
* El README existe en ocho idiomas: un cambio de texto se hace en los ocho archivos, y las dos imágenes se dibujan desde `docs/architecture.json` y `docs/structure.json` con `tools/make_architecture.py` y `tools/make_structure.py`.
* Informe de una vulnerabilidad en privado: [SECURITY.md](SECURITY.md). Preguntas, ideas e informes: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENCIA

Software: GPL-3.0-or-later. Véase [LICENSE](LICENSE). Los diseños de hardware de la suite usan CERN OHL-S.
