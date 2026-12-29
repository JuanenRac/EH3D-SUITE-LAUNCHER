<!-- =============================================================================
EH3D-SUITE-LAUNCHER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-SUITE-LAUNCHER banner" width="100%">
</p>

# 📖 EH3D-SUITE-LAUNCHER

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | 🇨🇳 <b>中文</b> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D Fabrication Suite 的中心：查找并启动程序，管理项目文件

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.1.7-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**诚实检查 - 当前真正能运行的内容：** 一个 Rust 库和一个命令行程序（`eh3d-launcher`），有 298 个在电脑上运行的测试：通过清单找到套件的程序，启动它们并在失败时重新启动，保存最近的项目，并用每个文件的 SHA-256 写入和校验项目文件。窗口（`eh3d-launcher-gui`，用 `gui` 特性构建）已编写，其逻辑已测试，但尚未在屏幕上看过；没有在机器上试过任何东西，也没有用大量真实文件验证过。

---

> **安全状态：** 本程序不控制任何机器，也不是安全系统。它的输出在机器上运行之前必须由人检查；这里的任何内容都没有在真实硬件上运行过。


## 📋 速览

| | |
|---|---|
| 版本 | `0.1.7` |
| 成熟度 | 可用 |
| 测试 | 298 |
| 技术栈 | Rust |
| 真实硬件 | 未试过：这里的任何内容都没有在机器上运行过 |

**跳转到：** [概述](#-概述) · [架构](#-架构) · [快速开始](#-快速开始) · [测试](#-测试) · [结构](#-仓库结构) · [相关项目](#-相关项目)

## 🚦 项目状态

每一行是本仓库的一个部分，灯号表示它今天做到了哪一步。内容依据仓库能够展示的证据（测试、构建、运行），而不是计划。

🟢 已完成并验证 · 🟡 可用，有已知限制 · 🟠 部分完成或尚未验证 · 🔴 未完成或不可用

| 领域 | 状态 | 在这里的含义 |
|---|---|---|
| 核心 | 🟡 | 通过清单找到套件的程序，启动它们并在失败时重新启动，保存最近的项目，并用每个文件的 SHA-256 写入和校验项目文件；已在电脑上用正常和损坏的输入测试，未用大量真实文件验证。 |
| 命令行 | 🟡 | `eh3d-launcher` 运行与库相同的函数并打印结果；每个错误都以消息和非零退出码返回。 |
| 测试 | 🟡 | 298 个测试通过（`cargo test`），包含正常情况、边界情况和损坏的输入，以及一个会崩溃、被重新启动、每次等待更久并最终被放弃的模拟程序。 |
| 安全 | 🟡 | 纯安全 Rust（`forbid(unsafe_code)`）：处理收到的文件时不会 panic，错误的值会返回带原因的错误；没有独立审查。 |
| 窗口 | 🟠 | 已编写（egui，`--features gui`，程序 `eh3d-launcher-gui`）：最近的项目、打开或新建项目、用与命令行相同的检查添加和移除其文件，以及套件的程序（每个都有启动按钮）；其逻辑已测试，但尚未在屏幕上看过。它还能保存压缩包项目、显示历史记录，并从最近列表中移除条目。 |
| 真实硬件 | 🔴 | 未试过：这里的任何内容都没有在机器上运行过。 |
| 文档 | 🟡 | 八种语言的 README、更新日志，以及由 `docs/` 绘制的两张图。 |

## 🎯 概述

* **已发布版本与安装**（`src/releases.rs`、`src/install.rs`）：开启检查后，`updates` 显示哪些程序有新版本，`install NAME --yes` 安装其中一个。只有带该版本的签名记录（`eh3d-release.json` 和 `eh3d-release.json.sig`）并与其中的 SHA-256 一致的安装包才会被接受；每个版本放在单独的文件夹中，不运行任何内容，也不替换任何内容。没有已编译的程序时，`launch` 启动已安装的程序。
* **注册表**（`src/registry.rs`）：套件的每个仓库在 `eh3d.project.json` 中说明自己是什么；启动器读取它们，带原因跳过损坏的，并告知哪些程序已构建。
* **启动器**（`src/launch.rs`）：启动套件的程序，如果以错误结束，则最多重新启动两次，等待时间每次加倍；正常结束的程序不再处理。
* **项目文件**（`src/project.rs`，`.eh3dlist`）：名称、作业文件（含类型和 SHA-256）和工作零点；读取时拒绝离开项目的路径，并迁移第一版格式。不是两个数值的工件原点会被拒绝，文件保持原样。**最近项目**（`src/recent.rs`）保存最近十个。
* **压缩包项目**（`src/archive.rs`，`.eh3d`）：包含其文件的项目。`new-project` 创建它，`add-layer` 和 `remove-layer` 立即保存（其他文件夹的文件会先复制到工作文件夹 `NAME_files`），`save` 只把该文件夹写回 `manufacturing/` 分支，保留压缩包对每个文件的记录和其他所有分支。更改过的文件需要 `--accept-changes`；之后被其他程序更改的作业，没有 `--replace-job` 不会被覆盖；`verify` 和 `info` 会说明文件夹与压缩包是否一致。操作历史（`src/history.rs`）与最近项目保存在一起。
* **无需服务器的本地制造**（`src/fabrication.rs`）：针对 `.eh3d` 项目，查看制造分支、按配置文件生成给工厂的新签名包、为项目签名、导入返回的结果，可用 `eh3d-launcher fabrication ...` 或窗口中的区域。步骤与 EH3D-COMMON 的 `eh3d-project` 相同，生成的字节一致。未先显示的内容不会写入；仅用虚构项目试过，未与工厂实测。
* **查找与重启：** 程序的可执行文件按其 `Cargo.toml` 中的 `[[bin]]` 名称查找（`eh3d-camdebug`、`eh3d-pnp` 等）；操作员有意结束的程序（信号）或拒绝了参数的程序（退出码 1 或 2）不会重启，只有崩溃才会。
* **窗口**（`src/window.rs`、`src/gui.rs`；`--features gui`，程序 `eh3d-launcher-gui`）：最近的项目、打开或新建项目、用与 `add-layer` 相同的检查添加和移除其文件，以及套件的程序（用按钮带着项目启动每一个）。状态、操作、设置和文字都是有测试的普通代码；绘制层很薄。已编写，尚未在屏幕上看过。
* **已安装版本与更新：** `retire`（或窗口按钮，确认后）把已安装的版本移到已安装程序的 `.trash` 文件夹，不删除任何内容；`installs` 显示安装和停用的记录；在 `launcher.cfg` 中写入 `updater = 完整路径` 后，`update`（或程序旁的按钮，确认后）会为该项目运行 EH3D-UPDATER 并显示其输出。未用真实的更新程序试过。

## 🧩 在 EH3D 中的角色

EH3D-SUITE-LAUNCHER 是 EH3D Fabrication Suite 的一个程序。它以库、命令行的形式工作，用 `gui` 特性构建后还是与套件其他程序外观一致的窗口（`eh3d-launcher-gui`）。它读写简单的文件，因此可以单独使用，也可以用在其他程序之间。

## 🏛️ 架构

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-SUITE-LAUNCHER 的架构：谁在使用、包含什么、依赖什么" width="100%">
</p>


本仓库各部分如何配合：谁使用它、它包含什么、它依赖什么。图由 `docs/architecture.json` 绘制并与代码核对。

## 🖼️ 屏幕截图

<p align="center">
  <img src="images/screens/suite-launcher-01-window.png" alt="显示示例项目和套件程序的窗口" width="100%">
</p>

<p align="center"><em>打开 `examples/` 中示例项目的窗口，工作区中放有套件各程序的清单（均未构建）。图片由已发布程序的图片模式（`--shot`）写出。</em></p>

## ✨ 功能

* **库加命令行：** `eh3d-launcher` 的每个命令都是库中的函数，套件中的其他程序无需启动进程即可调用。
* **损坏输入的测试：** 测试还会输入空文件、乱码、巨大数字和被截断的文件，任何情况都不允许 panic。
* **不猜测：** 没有意义的值是一个说明哪个值、为什么的错误，绝不是只是看起来正确的结果。
* **读取文件的大小上限：** 仓库的清单和最近项目列表在命令行和窗口中，仅当不超过 `launcher.cfg` 中的 `max_file_mib`（默认 16 MiB，范围 1 到 1024）时才会读取，`launcher.cfg` 本身最多 1 MiB；过大的清单与其他损坏的清单一样，以代码 `file_too_large` 和名称被跳过，列表过大时 `eh3d-launcher recent` 以该代码结束，窗口以空列表启动。其他代码是 `file_unreadable` 和 `file_not_text`。
* **没有 unsafe 代码：** 库和程序中都有 `#![forbid(unsafe_code)]`。
* **更安全的列表和项目：** 图层路径不能是 `.`、Windows 不接受的名称（`CON`、`AUX`、`COM1` 等），也不能以点或空格结尾，仅大小写不同的两个图层视为同一个，最近列表保存现有文件的完整路径，同时运行的两个操作（`recent`、`add-layer`）不会丢失对方的修改，因为文件在修改期间被锁定；图层在锁定项目列表之前按 64 KiB 的块计算哈希，被信号终止的程序会如实说明而不是当作失败。

## 🔒 安全与防护

| 威胁 | 防御 |
|---|---|
| 损坏、被截断或为空的文件 | 不会 panic：测试在每个位置截断有效输入并输入乱码 |
| 没有意义的数字（负数、非有限值、过大的数） | 以指出该值的错误拒绝；不会被舍入成看似合理的值 |
| 下载的内容并非已发布的内容 | 版本记录必须带有 EH3D 密钥的有效签名，并指明本程序、版本、安装包、大小和 SHA-256；缺少或不一致时什么都不安装 |
| 不安全的内存使用 | 带 `forbid(unsafe_code)` 的纯安全 Rust |

**没有防御的内容：** 无错误产生的结果不等于经过验证的结果。这里没有任何内容了解机器的极限，程序也没有经过独立审查。请私下报告漏洞（见 [SECURITY.md](SECURITY.md)）。

## 🔌 接口

库为 `eh3d_suite_launcher`（`use eh3d_suite_launcher::...`），命令行为 `eh3d-launcher`。命令如下；每个命令把结果打印到标准输出，把错误以非零退出码报告到标准错误：工作失败（例如文件无法读取）为 1，命令行用法错误（未知的命令或选项，或命令所需内容缺失）为 2。只有 `updates` 和 `install` 使用网络，并且仅当 `launcher.cfg` 写有 `check_updates = on`（或勾选了窗口中的复选框）时；默认关闭。项目损坏属于工作失败（1）。帮助、结果和拒绝信息提供八种语言（`launcher.cfg` 的 `language`，否则用系统语言）。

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
eh3d-launcher retire NAME VERSION [--yes]        把已安装的版本移到回收文件夹（绝不删除）
eh3d-launcher installs                           已安装和已停用的记录
eh3d-launcher update NAME [--yes]                用 EH3D-UPDATER 更新程序（需要 updater = 完整路径）
eh3d-launcher fabrication list FILE.eh3d         the branches of manufacture of a project
eh3d-launcher fabrication profiles               the profiles of a package for manufacture
eh3d-launcher fabrication export FILE OUT --profile NAME [--key KEYFILE] [--yes]   a signed package for a factory
eh3d-launcher fabrication sign FILE --key KEYFILE   sign the whole project
eh3d-launcher fabrication import FILE RESULTS [--pubkey KEY.pub] [--yes]   import the results of a factory
eh3d-launcher help                               the help, also --help or -h after a command
eh3d-launcher-gui [--shot FILE.png ...]          the window (a build with --features gui)
```

## ⚙️ 配置

配置文件是启动器文件夹中的 `launcher.cfg`，由 `launch` 和窗口读取：其中的 `workspace = 完整路径` 一行是启动程序所在的文件夹（只启动套件中已知的程序），可选的 `language`、`max_restarts`、`backoff_ms`、`window_width` 和 `window_height` 行设置窗口的语言、崩溃的程序重新启动的次数、等待时间和窗口大小。`launcher.cfg.example` 列出了每个键及其默认值和限制。除此之外，用户的选择通过命令行参数给出（见接口），每个默认值都写在命令的帮助中（`eh3d-launcher help`）。值的限制是代码中的具名常量，并有测试覆盖。已发布版本由 `check_updates = on`（默认关闭）和 `install_dir = 完整路径`（默认：启动器的 `apps` 文件夹）两行控制。`updater = 完整路径` 这一行（默认没有）指定 `update` 可以运行的 EH3D-UPDATER 程序。

## 🚀 快速开始

需要稳定版 Rust 工具链（1.95 或更新）。必须把仓库 EH3D-COMMON 克隆到本仓库旁边：共享的 crate 通过路径从那里引用。

```bash
cargo build --release
cargo test
cargo run --release -- list --workspace ..
cargo run --release -- fabrication profiles
# 窗口（需要 gui 特性）
cargo build --release --features gui
cargo run --release --features gui --bin eh3d-launcher-gui
cargo run --release --features gui --bin eh3d-launcher-gui -- --shot screen.png --open examples/workspace --open examples/demo/demo.eh3dlist   # a picture of the window
```

要在不手动打开窗口的情况下截取窗口图像，请使用 `--shot FILE.png` 运行（还可用 `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`）：它按该尺寸打开，保存 PNG，不保留任何设置并自动关闭（写入文件成功时退出码为 0，否则为 1，参数错误时为 2）。

## 🧪 测试

测试套件有 298 个测试（`cargo test`，CI 在 Windows 和 Linux 上运行）。它们检查正常情况、边界情况和损坏的输入：空文件、乱码和被截断的文件绝不会 panic。CI 还运行 `cargo fmt --check`、把警告当作错误的 `cargo clippy` （也包括 `--features gui`） 以及 `python -I tools/ci_validate.py`。

## 🏗️ 构建与发布

版本号位于 `Cargo.toml` 和 `eh3d.project.json`；每个版本在 [CHANGELOG.md](CHANGELOG.md) 中都有条目。`build.bat` / `build.sh` 构建程序，`test.bat` / `test.sh` 运行测试，`run.bat` / `run.sh` 用示例运行。版本发布在 GitHub 上。

### 下载

每个版本都包含适用于 Windows（64 位和 32 位）、Linux（64 位）和 macOS（Apple silicon 和 Intel）的命令行程序和窗口，文件名为 `<名称>-<版本>-<系统>.zip`（Windows）或 `.tar.gz`，内含两个程序、许可证、readme、图标和 `launcher.cfg.example`。文件由 GitHub Actions 构建连同其 SHA-256 列在 `eh3d-release.json` 中，并使用 EH3D 的密钥签名（每个文件旁的 `.sig` 文件）。要校验下载文件，请把它的哈希与旁边的 `.sha256` 文件比较（`sha256sum -c`）。每个版本还带有一个 `SHA256SUMS` 文件，列出其全部文件的 SHA-256（`sha256sum -c --ignore-missing SHA256SUMS`）；在加入此文件之前发布的版本没有它。

## 📂 仓库结构

<p align="center">
  <img src="images/repository-structure.svg" alt="EH3D-SUITE-LAUNCHER 的仓库结构" width="100%">
</p>

<details>
<summary>目录树的文本版</summary>

```text
EH3D-SUITE-LAUNCHER/
├── src/
│   ├── archive.rs                               把项目及其文件打包成 .eh3d 压缩包并解包
│   ├── browse.rs                                打开文件窗口的文件列表
│   ├── cli_text.rs                              命令行的帮助和语句（八种语言）
│   ├── fab_cli.rs                               命令行的 fabrication 命令
│   ├── fab_text.rs                              本地制造的语句（八种语言）
│   ├── fab_window.rs                            窗口的本地制造区域（无需屏幕）
│   ├── fabrication.rs                           本地制造：分支、按配置文件打包、签名和结果
│   ├── gui.rs                                   窗口（egui，gui 特性）：绘制状态并传递用户的操作
│   ├── gui_main.rs                              作为独立程序的窗口，在 Windows 上没有控制台
│   ├── history.rs                               项目操作历史（最新在前）
│   ├── install.rs                               从发布版本安装的程序，每个版本一个文件夹
│   ├── lang.rs                                  窗口的文字（八种语言）
│   ├── launch.rs                                启动程序，失败时重新启动
│   ├── limit.rs                                 带大小上限的读取，每种拒绝都有代码
│   ├── lib.rs                                   库：每个命令所使用的部分
│   ├── main.rs                                  命令行
│   ├── project.rs                               项目清单：文件的类型和 SHA-256
│   ├── recent.rs                                最近项目列表，最新的在前
│   ├── registry.rs                              套件的程序，通过清单发现
│   ├── releases.rs                              已发布版本，按签名记录校验
│   ├── settings.rs                              launcher.cfg 的设置：语言、重启次数和窗口大小
│   ├── shot.rs                                  窗口的截图模式（--shot）：无需屏幕即可读取和检查其参数
│   ├── sshsig.rs                                校验发布密钥的 OpenSSH 签名
│   ├── store.rs                                 窗口中关于已发布版本和已安装程序的部分
│   ├── updater.rs                               对 EH3D-UPDATER 的调用（仅当有 updater = 完整路径 时）
│   └── window.rs                                无需屏幕的窗口状态：程序、项目、文件和启动
├── tests/
│   ├── fabrication.rs                           本地制造测试（指定时与 eh3d-project 对比）
│   ├── launcher.rs                              库和命令行的测试
│   ├── project_archive.rs                       压缩包项目、历史记录和命令行的测试
│   ├── releases.rs                              已发布版本和安装的测试（使用本机服务器）
│   ├── read_limit.rs                            所读文件大小上限的测试
│   ├── shot_sample.rs                           截图窗口中示例的测试
│   └── reqs.rs                                  需求登记表的测试
├── examples/
│   ├── workspace/                               套件程序的示例清单，用于在截图窗口中显示
│   └── demo/                                    包含三个文件及其校验和的示例项目列表
├── docs/
│   ├── architecture.json                        架构图数据
│   ├── NOT_YET.md                               本版本暂不包含的好想法及其原因和时机
│   ├── REQUIREMENTS.md                          需求登记表：每项的状态、证据和测试
│   ├── SCOPE.md                                 用途、不做什么以及永远不由它决定的事
│   ├── STATUS.md                                已有的、缺少的和仍未决定的
│   └── structure.json                           结构图数据
├── tools/                                       CI 和 README 检查及绘图工具
├── images/                                      横幅图以及架构和仓库结构图片
├── .github/                                     CI 与发布工作流、Issue 和 PR 模板
├── eh3d.project.json                            清单：版本、角色、成熟度和构建命令
├── Cargo.toml Cargo.lock                        工作区及其锁定的依赖
├── rust-toolchain.toml                          固定的 Rust 工具链
├── CHANGELOG.md                                 每个版本的变更
├── AGENTS.md                                    修改本仓库的人需要遵守的规则
├── SECURITY.md SUPPORT.md                       如何报告漏洞及在哪里提问
├── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   参与贡献、行为准则和许可证
└── launcher.cfg.example                         launcher.cfg 的所有设置及其默认值
```

</details>

## 🗺️ 路线图与已知限制

**目前已知的限制**

* 窗口已编写且其逻辑已测试，但尚未在屏幕上看过。
* 没有在机器上试过，也没有用大量真实文件验证过，也没有独立审查。
* 尚不能在网络上发现机器，也不会自行更新任何内容（检查和安装由人发起；服务器及其节点由 EH3D-UPDATER 更新）；尚未用真实发布版本试过安装。项目是 `.eh3d` 压缩包，在旁边的文件夹中处理；套件中其他程序尚未试用过由启动器写出的压缩包，且只用虚构文件试过。`.eh3dlist` 只是指向文件的 JSON 文件。

**下一步**

* 发现网络上车间的机器，并在各系统上试用从已发布版本安装。
* 在每个系统的屏幕上查看窗口，并调整发现的问题。
* 用真实文件和套件的其他程序进行试用。

## 🌍 语言

README 和文本提供英语、西班牙语、法语、意大利语、德语、汉语、日语和欧洲葡萄牙语版本。

## 🔗 相关项目

* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): 项目容器和套件共用类型
* [EH3D-UPDATER](https://github.com/JuanenRac/EH3D-UPDATER): 套件更新程序
* [EH3D-DRILLPRO](https://github.com/JuanenRac/EH3D-DRILLPRO): 钻孔程序
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): 轮廓铣削程序
* [EH3D-BUNGARD-GUI](https://github.com/JuanenRac/EH3D-BUNGARD-GUI): Bungard 机器的窗口
* [EH3D-PHOENIX-CNC](https://github.com/JuanenRac/EH3D-PHOENIX-CNC): 机器控制程序

## 📚 文档

* [更新日志](CHANGELOG.md)
* [范围](docs/SCOPE.md)： 程序的用途、不做什么，以及永远不由它决定的事。
* [需求](docs/REQUIREMENTS.md)： 功能登记表、每项的状态以及证明它的测试。
* [状态](docs/STATUS.md)： 已有的、缺少的和仍未决定的。
* [暂不包含](docs/NOT_YET.md)： 本版本暂不包含的好想法。
* [修改仓库的规则](AGENTS.md)： 修改本仓库的人需要遵守的规则。
* [架构与结构数据](docs/architecture.json)：绘制两张图所用的数据。

## 🤝 参与贡献与社区

* 提交拉取请求前请运行 `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 和 `python -I tools/ci_validate.py`：必须全部通过。见 [CONTRIBUTING.md](CONTRIBUTING.md) 和[行为准则](CODE_OF_CONDUCT.md)。
* README 有八种语言：修改文字要在八个文件中同时进行，两张图由 `tools/make_architecture.py` 和 `tools/make_structure.py` 根据 `docs/architecture.json` 和 `docs/structure.json` 绘制。
* 请私下报告漏洞：[SECURITY.md](SECURITY.md)。问题、想法和报告：electrohobby3d@gmail.com（[SUPPORT.md](SUPPORT.md)）。

## 👤 作者

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 许可证

软件：GPL-3.0-or-later。见 [LICENSE](LICENSE)。套件的硬件设计使用 CERN OHL-S。
