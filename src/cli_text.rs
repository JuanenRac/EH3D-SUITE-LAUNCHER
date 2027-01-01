// =============================================================================
// EH3D-SUITE-LAUNCHER - src/cli_text.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The help and the sentences of the command line in the eight languages (English, Spanish, German, French, Italian, Japanese, Chinese and Portuguese of Portugal). The names of the
//! commands, of their options and of the files are the same in every language. The reasons that the library gives for a failure stay in English.

use crate::lang::{fill, Lang};

/// The exit code of a failure of the work: a check that did not pass, a damaged project, a file that cannot be read or written.
pub const EXIT_FAILURE: u8 = 1;
/// The exit code of a wrong use of the command line.
pub const EXIT_USAGE: u8 = 2;

/// One sentence of the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Say {
    Error,
    Note,
    Written,
    Added,
    Removed,
    Packed,
    Unpacked,
    There,
    Verified,
    Partly,
    Signal,
    GaveUp,
    Needs,
    UnknownCommand,
    UnknownOption,
    Extra,
    Zero,
    Cleared,
    Forgotten,
    Plan,
    NeedYes,
    NotInstalled,
    RetirePlan,
    NeedYesRetire,
    UpdatePlan,
    NeedYesUpdate,
    NoUpdater,
    Incomplete,
    LeftBehind,
    Ignored,
    Older,
}

impl Say {
    pub const ALL: [Say; 31] = [
        Say::Error,
        Say::Note,
        Say::Written,
        Say::Added,
        Say::Removed,
        Say::Packed,
        Say::Unpacked,
        Say::There,
        Say::Verified,
        Say::Partly,
        Say::Signal,
        Say::GaveUp,
        Say::Needs,
        Say::UnknownCommand,
        Say::UnknownOption,
        Say::Extra,
        Say::Zero,
        Say::Cleared,
        Say::Forgotten,
        Say::Plan,
        Say::NeedYes,
        Say::NotInstalled,
        Say::RetirePlan,
        Say::NeedYesRetire,
        Say::UpdatePlan,
        Say::NeedYesUpdate,
        Say::NoUpdater,
        Say::Incomplete,
        Say::LeftBehind,
        Say::Ignored,
        Say::Older,
    ];

    /// The words in the order of `Lang::ALL`.
    fn words(self) -> [&'static str; 8] {
        match self {
            Say::Error => [
                "error: {0}",
                "error: {0}",
                "Fehler: {0}",
                "erreur : {0}",
                "errore: {0}",
                "エラー：{0}",
                "错误：{0}",
                "erro: {0}",
            ],
            Say::Incomplete => [
                "{0} exists but the program is not in it; run the command again with --yes to move the folder to .trash and install it again",
                "{0} existe pero el programa no está dentro; repita la orden con --yes para mover la carpeta a .trash e instalarlo de nuevo",
                "{0} ist vorhanden, aber das Programm fehlt darin; den Befehl mit --yes wiederholen, um den Ordner nach .trash zu verschieben und neu zu installieren",
                "{0} existe mais le programme n'y est pas ; relancez la commande avec --yes pour déplacer le dossier vers .trash et le réinstaller",
                "{0} esiste ma il programma non c'è; ripetere il comando con --yes per spostare la cartella in .trash e installarlo di nuovo",
                "{0} はありますが、中にプログラムがありません。--yes を付けてもう一度実行すると、フォルダを .trash に移して再インストールします",
                "{0} 存在但其中没有程序；加上 --yes 再次运行命令，将把该文件夹移到 .trash 并重新安装",
                "{0} existe mas o programa não está lá; repita o comando com --yes para mover a pasta para .trash e instalar de novo",
            ],
            Say::LeftBehind => [
                "files that the new version does not have, or has with other contents, stay in {1}, copy them if the program needs them: {0}",
                "los archivos que la versión nueva no trae, o trae con otro contenido, se quedan en {1}, cópielos si el programa los necesita: {0}",
                "Dateien, die die neue Version nicht oder mit anderem Inhalt enthält, bleiben in {1}; bei Bedarf kopieren: {0}",
                "les fichiers que la nouvelle version n'a pas, ou a avec un autre contenu, restent dans {1} ; copiez-les si le programme en a besoin : {0}",
                "i file che la nuova versione non ha, o ha con un altro contenuto, restano in {1}, copiarli se il programma ne ha bisogno: {0}",
                "新しいバージョンにない、または内容が異なるファイルは {1} に残ります。プログラムで必要な場合はコピーしてください: {0}",
                "新版本中没有或内容不同的文件保留在 {1}，如果程序需要请复制：{0}",
                "os ficheiros que a versão nova não traz, ou traz com outro conteúdo, ficam em {1}, copie-os se o programa precisar deles: {0}",
            ],
            Say::Note => [
                "note: {0}",
                "nota: {0}",
                "Hinweis: {0}",
                "note : {0}",
                "nota: {0}",
                "注意：{0}",
                "提示：{0}",
                "nota: {0}",
            ],
            Say::Written => [
                "written {0}",
                "escrito {0}",
                "{0} geschrieben",
                "{0} écrit",
                "scritto {0}",
                "{0} を書き込みました",
                "已写入 {0}",
                "escrito {0}",
            ],
            Say::Added => [
                "added {0} ({1} files in the project)",
                "añadido {0} ({1} archivos en el proyecto)",
                "{0} hinzugefügt ({1} Dateien im Projekt)",
                "{0} ajouté ({1} fichiers dans le projet)",
                "aggiunto {0} ({1} file nel progetto)",
                "{0} を追加しました（プロジェクト内 {1} ファイル）",
                "已添加 {0}（项目中共 {1} 个文件）",
                "adicionado {0} ({1} ficheiros no projeto)",
            ],
            Say::Removed => [
                "removed {0} ({1} files left)",
                "quitado {0} (quedan {1} archivos)",
                "{0} entfernt ({1} Dateien übrig)",
                "{0} retiré ({1} fichiers restants)",
                "rimosso {0} ({1} file rimasti)",
                "{0} を削除しました（残り {1} ファイル）",
                "已移除 {0}（剩余 {1} 个文件）",
                "removido {0} (restam {1} ficheiros)",
            ],
            Say::Packed => [
                "{0} files packed into {1}",
                "{0} archivos empaquetados en {1}",
                "{0} Dateien in {1} gepackt",
                "{0} fichiers empaquetés dans {1}",
                "{0} file impacchettati in {1}",
                "{0} 個のファイルを {1} にまとめました",
                "已将 {0} 个文件打包到 {1}",
                "{0} ficheiros empacotados em {1}",
            ],
            Say::Unpacked => [
                "{0} files written; the project list is {1}",
                "{0} archivos escritos; la lista del proyecto es {1}",
                "{0} Dateien geschrieben; die Projektliste ist {1}",
                "{0} fichiers écrits ; la liste du projet est {1}",
                "{0} file scritti; l'elenco del progetto è {1}",
                "{0} 個のファイルを書き出しました。プロジェクト一覧は {1} です",
                "已写出 {0} 个文件；项目列表为 {1}",
                "{0} ficheiros escritos; a lista do projeto é {1}",
            ],
            Say::There => [
                "{0} files; the project list that is there is {1}",
                "{0} archivos; la lista del proyecto que ya está es {1}",
                "{0} Dateien; die vorhandene Projektliste ist {1}",
                "{0} fichiers ; la liste du projet déjà présente est {1}",
                "{0} file; l'elenco del progetto già presente è {1}",
                "{0} ファイル。既にあるプロジェクト一覧は {1} です",
                "{0} 个文件；已有的项目列表为 {1}",
                "{0} ficheiros; a lista do projeto que já existe é {1}",
            ],
            Say::Verified => [
                "{0}: {1} files, all there and unchanged",
                "{0}: {1} archivos, todos presentes y sin cambios",
                "{0}: {1} Dateien, alle vorhanden und unverändert",
                "{0} : {1} fichiers, tous présents et inchangés",
                "{0}: {1} file, tutti presenti e invariati",
                "{0}：{1} ファイル、すべて存在し変更なし",
                "{0}：{1} 个文件，全部存在且未更改",
                "{0}: {1} ficheiros, todos presentes e inalterados",
            ],
            Say::Partly => [
                "{0}: {1} files, all there; {2} without a checksum, not verified: {3}",
                "{0}: {1} archivos, todos presentes; {2} sin suma de comprobación, sin verificar: {3}",
                "{0}: {1} Dateien, alle vorhanden; {2} ohne Prüfsumme, nicht geprüft: {3}",
                "{0} : {1} fichiers, tous présents ; {2} sans somme de contrôle, non vérifiés : {3}",
                "{0}: {1} file, tutti presenti; {2} senza checksum, non verificati: {3}",
                "{0}：{1} ファイル、すべて存在。チェックサムなしの {2} 件は未検証：{3}",
                "{0}：{1} 个文件，全部存在；{2} 个没有校验和，未校验：{3}",
                "{0}: {1} ficheiros, todos presentes; {2} sem soma de verificação, não verificados: {3}",
            ],
            Say::Signal => [
                "{0}: it was ended by a signal",
                "{0}: lo terminó una señal",
                "{0}: durch ein Signal beendet",
                "{0} : arrêté par un signal",
                "{0}: terminato da un segnale",
                "{0}：シグナルによって終了されました",
                "{0}：被信号终止",
                "{0}: foi terminado por um sinal",
            ],
            Say::GaveUp => [
                "{0}: it failed {1} times in a row (last code {2})",
                "{0}: falló {1} veces seguidas (último código {2})",
                "{0}: {1} Fehlschläge hintereinander (letzter Code {2})",
                "{0} : échec {1} fois de suite (dernier code {2})",
                "{0}: non è riuscito {1} volte di seguito (ultimo codice {2})",
                "{0}：{1} 回連続で失敗しました（最後のコード {2}）",
                "{0}：连续失败 {1} 次（最后的代码 {2}）",
                "{0}: falhou {1} vezes seguidas (último código {2})",
            ],
            Say::Needs => [
                "{0} needs more arguments: {1}",
                "{0} necesita más argumentos: {1}",
                "{0} braucht weitere Argumente: {1}",
                "{0} a besoin d'autres arguments : {1}",
                "{0} richiede altri argomenti: {1}",
                "{0} には引数が足りません：{1}",
                "{0} 缺少参数：{1}",
                "{0} precisa de mais argumentos: {1}",
            ],
            Say::UnknownCommand => [
                "{0}: unknown command (see help)",
                "{0}: orden desconocida (vea help)",
                "{0}: unbekannter Befehl (siehe help)",
                "{0} : commande inconnue (voir help)",
                "{0}: comando sconosciuto (vedi help)",
                "{0}：不明なコマンドです（help を参照）",
                "{0}：未知命令（参见 help）",
                "{0}: comando desconhecido (veja help)",
            ],
            Say::UnknownOption => [
                "{0}: unknown option (see help)",
                "{0}: opción desconocida (vea help)",
                "{0}: unbekannte Option (siehe help)",
                "{0} : option inconnue (voir help)",
                "{0}: opzione sconosciuta (vedi help)",
                "{0}：不明なオプションです（help を参照）",
                "{0}：未知选项（参见 help）",
                "{0}: opção desconhecida (veja help)",
            ],
            Say::Extra => [
                "{0}: unexpected argument (see help)",
                "{0}: argumento inesperado (vea help)",
                "{0}: unerwartetes Argument (siehe help)",
                "{0} : argument inattendu (voir help)",
                "{0}: argomento inatteso (vedi help)",
                "{0}：余分な引数です（help を参照）",
                "{0}：多余的参数（参见 help）",
                "{0}: argumento inesperado (veja help)",
            ],
            Say::Zero => [
                "work zero: {0}, {1}",
                "cero de trabajo: {0}, {1}",
                "Werkstücknullpunkt: {0}, {1}",
                "origine de travail : {0}, {1}",
                "zero di lavoro: {0}, {1}",
                "ワーク原点：{0}, {1}",
                "工件零点：{0}, {1}",
                "zero de trabalho: {0}, {1}",
            ],
            Say::Cleared => [
                "the list of recent projects is empty",
                "la lista de proyectos recientes está vacía",
                "die Liste der letzten Projekte ist leer",
                "la liste des projets récents est vide",
                "l'elenco dei progetti recenti è vuoto",
                "最近のプロジェクト一覧を空にしました",
                "最近项目列表已清空",
                "a lista de projetos recentes está vazia",
            ],
            Say::Forgotten => [
                "{0} is not in the list any more",
                "{0} ya no está en la lista",
                "{0} steht nicht mehr in der Liste",
                "{0} n'est plus dans la liste",
                "{0} non è più nell'elenco",
                "{0} を一覧から削除しました",
                "{0} 已不在列表中",
                "{0} já não está na lista",
            ],
            Say::Plan => [
                "{0} {1} would be installed in {2}",
                "{0} {1} se instalaría en {2}",
                "{0} {1} würde in {2} installiert",
                "{0} {1} serait installé dans {2}",
                "{0} {1} verrebbe installato in {2}",
                "{0} {1} は {2} にインストールされます",
                "{0} {1} 将安装到 {2}",
                "{0} {1} seria instalado em {2}",
            ],
            Say::NeedYes => [
                "nothing was changed; to install, repeat with --yes",
                "no se ha cambiado nada; para instalar, repita con --yes",
                "nichts wurde geändert; zum Installieren mit --yes wiederholen",
                "rien n'a été modifié ; pour installer, répétez avec --yes",
                "nulla è stato modificato; per installare, ripetere con --yes",
                "何も変更していません。インストールするには --yes を付けて再実行してください",
                "未做任何更改；要安装，请加上 --yes 重新运行",
                "nada foi alterado; para instalar, repita com --yes",
            ],
            Say::NotInstalled => [
                "{0} {1} is not installed",
                "{0} {1} no está instalado",
                "{0} {1} ist nicht installiert",
                "{0} {1} n'est pas installé",
                "{0} {1} non è installato",
                "{0} {1} はインストールされていません",
                "{0} {1} 未安装",
                "{0} {1} não está instalado",
            ],
            Say::Ignored => [
                "launcher.cfg line {0}: '{1}' is not a setting and is ignored",
                "launcher.cfg línea {0}: '{1}' no es un ajuste y se ignora",
                "launcher.cfg Zeile {0}: '{1}' ist keine Einstellung und wird ignoriert",
                "launcher.cfg ligne {0} : '{1}' n'est pas un réglage et est ignoré",
                "launcher.cfg riga {0}: '{1}' non è un'impostazione e viene ignorato",
                "launcher.cfg の {0} 行目：'{1}' は設定ではないため無視します",
                "launcher.cfg 第 {0} 行：'{1}' 不是设置项，已忽略",
                "launcher.cfg linha {0}: '{1}' não é uma definição e é ignorado",
            ],
            Say::Older => [
                "{0}: the published version {1} is older than the installed {2}",
                "{0}: la versión publicada {1} es anterior a la instalada {2}",
                "{0}: die veröffentlichte Version {1} ist älter als die installierte {2}",
                "{0} : la version publiée {1} est plus ancienne que la version installée {2}",
                "{0}: la versione pubblicata {1} è precedente a quella installata {2}",
                "{0}：公開されているバージョン {1} はインストール済みの {2} より古いです",
                "{0}：发布的版本 {1} 比已安装的 {2} 旧",
                "{0}: a versão publicada {1} é anterior à instalada {2}",
            ],
            Say::RetirePlan => [
                "{0} {1} would be moved from {2} to the trash folder; nothing is deleted",
                "{0} {1} se movería de {2} a la papelera; no se borra nada",
                "{0} {1} würde von {2} in den Papierkorbordner verschoben; nichts wird gelöscht",
                "{0} {1} serait déplacé de {2} vers la corbeille ; rien n'est supprimé",
                "{0} {1} verrebbe spostato da {2} nel cestino; nulla viene eliminato",
                "{0} {1} は {2} からごみ箱フォルダに移動します。何も削除されません",
                "{0} {1} 将从 {2} 移到回收文件夹；不会删除任何内容",
                "{0} {1} seria movido de {2} para a reciclagem; nada é apagado",
            ],
            Say::NeedYesRetire => [
                "nothing was changed; to retire it, repeat with --yes",
                "no se ha cambiado nada; para retirarlo, repita con --yes",
                "nichts wurde geändert; zum Ausmustern mit --yes wiederholen",
                "rien n'a été modifié ; pour le retirer, répétez avec --yes",
                "nulla è stato modificato; per ritirarlo, ripetere con --yes",
                "何も変更していません。撤去するには --yes を付けて再実行してください",
                "未做任何更改；要停用，请加上 --yes 重新运行",
                "nada foi alterado; para o retirar, repita com --yes",
            ],
            Say::UpdatePlan => [
                "it would run: {0} --cli update {1}",
                "se ejecutaría: {0} --cli update {1}",
                "es würde ausgeführt: {0} --cli update {1}",
                "commande qui serait lancée : {0} --cli update {1}",
                "verrebbe eseguito: {0} --cli update {1}",
                "実行されるコマンド：{0} --cli update {1}",
                "将运行：{0} --cli update {1}",
                "seria executado: {0} --cli update {1}",
            ],
            Say::NeedYesUpdate => [
                "nothing was changed; to update, repeat with --yes",
                "no se ha cambiado nada; para actualizar, repita con --yes",
                "nichts wurde geändert; zum Aktualisieren mit --yes wiederholen",
                "rien n'a été modifié ; pour mettre à jour, répétez avec --yes",
                "nulla è stato modificato; per aggiornare, ripetere con --yes",
                "何も変更していません。更新するには --yes を付けて再実行してください",
                "未做任何更改；要更新，请加上 --yes 重新运行",
                "nada foi alterado; para atualizar, repita com --yes",
            ],
            Say::NoUpdater => [
                "no updater is set: write updater = FULL_PATH in {0}",
                "no hay actualizador: escriba updater = RUTA_COMPLETA en {0}",
                "kein Updater eingestellt: updater = VOLLSTÄNDIGER_PFAD in {0} eintragen",
                "aucun programme de mise à jour : écrire updater = CHEMIN_COMPLET dans {0}",
                "nessun aggiornatore impostato: scrivere updater = PERCORSO_COMPLETO in {0}",
                "アップデーターが設定されていません：{0} に updater = フルパス と書いてください",
                "未设置更新程序：请在 {0} 中写入 updater = 完整路径",
                "não há atualizador definido: escreva updater = CAMINHO_COMPLETO em {0}",
            ],
        }
    }

    /// The sentence in a language, with the values in their places.
    pub fn say(self, lang: Lang, values: &[&str]) -> String {
        fill(self.words()[lang as usize], values)
    }
}

/// The commands and what each does, in the order of `Lang::ALL`.
const COMMANDS: [(&str, [&str; 8]); 25] = [
    (
        "list [--workspace DIR] [--all]",
        [
            "the programs found (--all also lists firmware, services and apps)",
            "los programas encontrados (--all lista también firmware, servicios y apps)",
            "die gefundenen Programme (--all zeigt auch Firmware, Dienste und Apps)",
            "les programmes trouvés (--all montre aussi firmwares, services et applications)",
            "i programmi trovati (--all elenca anche firmware, servizi e app)",
            "見つかったプログラム（--all はファームウェア、サービス、アプリも表示）",
            "找到的程序（--all 同时列出固件、服务和应用）",
            "os programas encontrados (--all lista também firmware, serviços e aplicações)",
        ],
    ),
    (
        "launch NAME [-- ARGS...]",
        [
            "start a program of the suite, again if it crashes",
            "iniciar un programa de la suite, de nuevo si se cae",
            "ein Programm der Suite starten, nach einem Absturz erneut",
            "lancer un programme de la suite, à nouveau s'il plante",
            "avviare un programma della suite, di nuovo se va in crash",
            "スイートのプログラムを起動し、異常終了したら再起動する",
            "启动套件中的程序，崩溃后重新启动",
            "iniciar um programa da suite, de novo se falhar por erro",
        ],
    ),
    (
        "retire NAME VERSION [--yes]",
        [
            "move an installed version to the trash folder (never deleted)",
            "mover una versión instalada a la papelera (nunca se borra)",
            "eine installierte Version in den Papierkorbordner verschieben (nie gelöscht)",
            "déplacer une version installée vers la corbeille (jamais supprimée)",
            "spostare una versione installata nel cestino (mai eliminata)",
            "インストール済みの版をごみ箱フォルダに移動する（削除はしない）",
            "把已安装的版本移到回收文件夹（绝不删除）",
            "mover uma versão instalada para a reciclagem (nunca é apagada)",
        ],
    ),
    (
        "installs",
        [
            "what was installed and retired",
            "lo que se instaló y se retiró",
            "was installiert und ausgemustert wurde",
            "ce qui a été installé et retiré",
            "cosa è stato installato e ritirato",
            "インストールと撤去の記録",
            "已安装和已停用的记录",
            "o que foi instalado e retirado",
        ],
    ),
    (
        "update NAME [--yes]",
        [
            "update a program with EH3D-UPDATER (needs updater = FULL_PATH)",
            "actualizar un programa con EH3D-UPDATER (necesita updater = RUTA_COMPLETA)",
            "ein Programm mit EH3D-UPDATER aktualisieren (braucht updater = VOLLSTÄNDIGER_PFAD)",
            "mettre à jour un programme avec EH3D-UPDATER (nécessite updater = CHEMIN_COMPLET)",
            "aggiornare un programma con EH3D-UPDATER (serve updater = PERCORSO_COMPLETO)",
            "EH3D-UPDATER でプログラムを更新する（updater = フルパス が必要）",
            "用 EH3D-UPDATER 更新程序（需要 updater = 完整路径）",
            "atualizar um programa com o EH3D-UPDATER (precisa de updater = CAMINHO_COMPLETO)",
        ],
    ),
    (
        "new-project FILE.eh3d NAME",
        [
            "a new project: an archive with its files (FILE.eh3dlist writes a plain list instead)",
            "un proyecto nuevo: un paquete con sus archivos (FILE.eh3dlist escribe solo una lista)",
            "ein neues Projekt: ein Archiv mit seinen Dateien (FILE.eh3dlist schreibt nur eine Liste)",
            "un nouveau projet : une archive avec ses fichiers (FILE.eh3dlist écrit une simple liste)",
            "un progetto nuovo: un archivio con i suoi file (FILE.eh3dlist scrive solo un elenco)",
            "新しいプロジェクト：ファイルを含むアーカイブ（FILE.eh3dlist は一覧のみを作成）",
            "新项目：包含其文件的压缩包（FILE.eh3dlist 只写出列表）",
            "um projeto novo: um arquivo com os seus ficheiros (FILE.eh3dlist escreve só uma lista)",
        ],
    ),
    (
        "add-layer PROJECT LAYER",
        [
            "add a file (an archive takes a copy of a file from another folder and is saved)",
            "añadir un archivo (un paquete copia el archivo de otra carpeta y se guarda)",
            "eine Datei hinzufügen (ein Archiv kopiert Dateien aus anderen Ordnern und wird gespeichert)",
            "ajouter un fichier (une archive copie un fichier d'un autre dossier et est enregistrée)",
            "aggiungere un file (un archivio copia un file di un'altra cartella e viene salvato)",
            "ファイルを追加（アーカイブは別フォルダのファイルをコピーして保存）",
            "添加文件（压缩包会复制其他文件夹中的文件并保存）",
            "adicionar um ficheiro (um arquivo copia o ficheiro de outra pasta e é guardado)",
        ],
    ),
    (
        "remove-layer PROJECT LAYER",
        [
            "take a file out of the project (the file itself is not deleted)",
            "quitar un archivo del proyecto (el archivo no se borra)",
            "eine Datei aus dem Projekt nehmen (die Datei wird nicht gelöscht)",
            "retirer un fichier du projet (le fichier n'est pas supprimé)",
            "togliere un file dal progetto (il file non viene eliminato)",
            "プロジェクトからファイルを外す（ファイル自体は削除しない）",
            "将文件移出项目（文件本身不会删除）",
            "retirar um ficheiro do projeto (o ficheiro não é apagado)",
        ],
    ),
    (
        "verify PROJECT",
        [
            "check that the files are there and unchanged (and saved, for an archive)",
            "comprobar que los archivos están y no han cambiado (y guardados, en un paquete)",
            "prüfen, ob die Dateien vorhanden und unverändert (beim Archiv auch gespeichert) sind",
            "vérifier que les fichiers sont là et inchangés (et enregistrés, pour une archive)",
            "controllare che i file ci siano e siano invariati (e salvati, per un archivio)",
            "ファイルが存在し変更がないことを確認（アーカイブは保存済みかも確認）",
            "检查文件是否存在且未更改（压缩包还检查是否已保存）",
            "verificar que os ficheiros existem e não mudaram (e estão guardados, num arquivo)",
        ],
    ),
    (
        "info PROJECT",
        [
            "show the name, the files and the work zero of a project",
            "mostrar el nombre, los archivos y el cero de trabajo de un proyecto",
            "Name, Dateien und Werkstücknullpunkt eines Projekts anzeigen",
            "afficher le nom, les fichiers et l'origine de travail d'un projet",
            "mostrare nome, file e zero di lavoro di un progetto",
            "プロジェクトの名前、ファイル、ワーク原点を表示",
            "显示项目的名称、文件和工件零点",
            "mostrar o nome, os ficheiros e o zero de trabalho de um projeto",
        ],
    ),
    (
        "open FILE.eh3d",
        [
            "work on an archive: its files are unpacked beside it into NAME_files the first time",
            "trabajar con un paquete: sus archivos se desempaquetan al lado, en NAME_files, la primera vez",
            "an einem Archiv arbeiten: beim ersten Mal werden die Dateien daneben nach NAME_files entpackt",
            "travailler sur une archive : ses fichiers sont dépaquetés à côté, dans NAME_files, la première fois",
            "lavorare su un archivio: la prima volta i file vengono spacchettati accanto, in NAME_files",
            "アーカイブで作業する：初回に隣の NAME_files へ展開する",
            "处理压缩包：首次将其文件解包到旁边的 NAME_files",
            "trabalhar num arquivo: os ficheiros são desempacotados ao lado, em NAME_files, da primeira vez",
        ],
    ),
    (
        "save FILE.eh3d [--accept-changes] [--replace-job]",
        [
            "write NAME_files back into the archive (--accept-changes records changed files; --replace-job writes over a job changed since)",
            "guardar NAME_files en el paquete (--accept-changes registra los archivos cambiados; --replace-job pisa un trabajo cambiado desde entonces)",
            "NAME_files ins Archiv zurückschreiben (--accept-changes erfasst geänderte Dateien; --replace-job überschreibt einen inzwischen geänderten Auftrag)",
            "réécrire NAME_files dans l'archive (--accept-changes note les fichiers modifiés ; --replace-job écrase un travail modifié depuis)",
            "riscrivere NAME_files nell'archivio (--accept-changes registra i file modificati; --replace-job sovrascrive un lavoro cambiato nel frattempo)",
            "NAME_files をアーカイブへ書き戻す（--accept-changes は変更ファイルを記録、--replace-job は後から変更されたジョブを上書き）",
            "将 NAME_files 写回压缩包（--accept-changes 记录已更改文件；--replace-job 覆盖之后被更改的作业）",
            "escrever NAME_files de volta no arquivo (--accept-changes regista ficheiros alterados; --replace-job substitui um trabalho alterado entretanto)",
        ],
    ),
    (
        "pack LIST.eh3dlist ARCHIVE.eh3d",
        [
            "put a project list and its files into a new archive",
            "meter una lista de proyecto y sus archivos en un paquete nuevo",
            "eine Projektliste mit ihren Dateien in ein neues Archiv packen",
            "mettre une liste de projet et ses fichiers dans une nouvelle archive",
            "mettere un elenco di progetto e i suoi file in un nuovo archivio",
            "プロジェクト一覧とそのファイルを新しいアーカイブにまとめる",
            "将项目列表及其文件打包到新的压缩包",
            "colocar uma lista de projeto e os seus ficheiros num arquivo novo",
        ],
    ),
    (
        "unpack ARCHIVE.eh3d DIR",
        [
            "write the files of an archive into DIR with a list project.eh3dlist (nothing is overwritten)",
            "escribir los archivos de un paquete en DIR con una lista project.eh3dlist (no se sobrescribe nada)",
            "die Dateien eines Archivs mit der Liste project.eh3dlist nach DIR schreiben (nichts wird überschrieben)",
            "écrire les fichiers d'une archive dans DIR avec une liste project.eh3dlist (rien n'est écrasé)",
            "scrivere i file di un archivio in DIR con un elenco project.eh3dlist (nulla viene sovrascritto)",
            "アーカイブのファイルを一覧 project.eh3dlist と共に DIR へ書き出す（上書きしない）",
            "将压缩包的文件和列表 project.eh3dlist 写入 DIR（不覆盖任何内容）",
            "escrever os ficheiros de um arquivo em DIR com uma lista project.eh3dlist (nada é substituído)",
        ],
    ),
    (
        "recent [add FILE | remove FILE | clear]",
        [
            "show or change the list of recent projects",
            "mostrar o cambiar la lista de proyectos recientes",
            "die Liste der letzten Projekte anzeigen oder ändern",
            "afficher ou modifier la liste des projets récents",
            "mostrare o modificare l'elenco dei progetti recenti",
            "最近のプロジェクト一覧を表示・変更",
            "显示或修改最近项目列表",
            "mostrar ou alterar a lista de projetos recentes",
        ],
    ),
    (
        "history [PROJECT]",
        [
            "what was done with the projects, the newest first",
            "lo que se ha hecho con los proyectos, lo más nuevo primero",
            "was mit den Projekten geschah, das Neueste zuerst",
            "ce qui a été fait avec les projets, le plus récent d'abord",
            "cosa è stato fatto con i progetti, dal più recente",
            "プロジェクトに対して行った操作（新しい順）",
            "对项目执行过的操作（最新在前）",
            "o que foi feito com os projetos, o mais recente primeiro",
        ],
    ),
    (
        "updates",
        [
            "the published versions of the programs (needs check_updates = on)",
            "las versiones publicadas de los programas (necesita check_updates = on)",
            "die veröffentlichten Versionen der Programme (braucht check_updates = on)",
            "les versions publiées des programmes (demande check_updates = on)",
            "le versioni pubblicate dei programmi (richiede check_updates = on)",
            "プログラムの公開バージョンを表示（check_updates = on が必要）",
            "程序的已发布版本（需要 check_updates = on）",
            "as versões publicadas dos programas (precisa de check_updates = on)",
        ],
    ),
    (
        "installed",
        [
            "the programs installed from the releases",
            "los programas instalados desde las versiones publicadas",
            "die aus den Veröffentlichungen installierten Programme",
            "les programmes installés à partir des versions publiées",
            "i programmi installati dalle versioni pubblicate",
            "公開版からインストールしたプログラムを表示",
            "从发布版本安装的程序",
            "os programas instalados a partir das versões publicadas",
        ],
    ),
    (
        "install NAME [--yes]",
        [
            "install the latest release of a program, checked against its signed record (--yes confirms)",
            "instalar la última versión de un programa, comprobada con su registro firmado (--yes confirma)",
            "die neueste Version eines Programms installieren, geprüft mit dem signierten Verzeichnis (--yes bestätigt)",
            "installer la dernière version d'un programme, vérifiée avec son registre signé (--yes confirme)",
            "installare l'ultima versione di un programma, controllata con il registro firmato (--yes conferma)",
            "署名付き記録と照合してプログラムの最新版をインストール（--yes で確定）",
            "安装程序的最新版本，并按签名记录校验（--yes 确认）",
            "instalar a última versão de um programa, verificada com o registo assinado (--yes confirma)",
        ],
    ),
    (
        "fabrication list FILE.eh3d",
        [
            "the branches of manufacture of a project",
            "las ramas de fabricación de un proyecto",
            "die Fertigungszweige eines Projekts",
            "les branches de fabrication d'un projet",
            "i rami di fabbricazione di un progetto",
            "プロジェクトの製造ブランチを表示",
            "显示项目的制造分支",
            "os ramos de fabrico de um projeto",
        ],
    ),
    (
        "fabrication profiles",
        [
            "the profiles of a package for manufacture",
            "los perfiles de un paquete para fabricar",
            "die Profile eines Fertigungspakets",
            "les profils d'un paquet de fabrication",
            "i profili di un pacchetto di fabbricazione",
            "製造用パッケージのプロファイルを表示",
            "制造包的配置文件",
            "os perfis de um pacote para fabrico",
        ],
    ),
    (
        "fabrication export FILE.eh3d OUT.eh3d --profile NAME [--profile-file FILE] [--include BRANCH] [--exclude BRANCH] [--mark code|cad|origin] [--revision TEXT] [--created TIME] [--key KEYFILE] [--password-stdin] [--sign-branches] [--yes]",
        [
            "a new signed package for a factory (without --yes it only shows what leaves; --profile-file in place of --profile)",
            "un paquete nuevo y firmado para la fábrica (sin --yes solo muestra lo que sale; --profile-file en lugar de --profile)",
            "ein neues signiertes Paket für die Fertigung (ohne --yes nur die Anzeige; --profile-file statt --profile)",
            "un nouveau paquet signé pour l'usine (sans --yes il montre seulement ce qui sort ; --profile-file au lieu de --profile)",
            "un nuovo pacchetto firmato per la fabbrica (senza --yes mostra solo cosa esce; --profile-file al posto di --profile)",
            "工場向けの署名付き新規パッケージ（--yes なしでは出る内容の表示のみ。--profile の代わりに --profile-file）",
            "给工厂的新签名包（不加 --yes 时只显示带出内容；可用 --profile-file 代替 --profile）",
            "um pacote novo e assinado para a fábrica (sem --yes só mostra o que sai; --profile-file em vez de --profile)",
        ],
    ),
    (
        "fabrication sign FILE.eh3d --key KEYFILE [--password-stdin] [--replace-signature]",
        [
            "sign the whole project (a key file is made with eh3d-project keygen)",
            "firmar el proyecto entero (el archivo de clave se crea con eh3d-project keygen)",
            "das ganze Projekt signieren (Schlüsseldatei mit eh3d-project keygen)",
            "signer tout le projet (le fichier de clé se crée avec eh3d-project keygen)",
            "firmare l'intero progetto (il file della chiave si crea con eh3d-project keygen)",
            "プロジェクト全体に署名（鍵ファイルは eh3d-project keygen で作成）",
            "为整个项目签名（密钥文件用 eh3d-project keygen 创建）",
            "assinar o projeto inteiro (o ficheiro da chave cria-se com eh3d-project keygen)",
        ],
    ),
    (
        "fabrication import FILE.eh3d RESULTS.eh3d [--pubkey KEY.pub] [--replace] [--yes]",
        [
            "import the results a factory returned (without --yes it only shows them)",
            "importar los resultados que devuelve la fábrica (sin --yes solo los muestra)",
            "die Ergebnisse der Fertigung importieren (ohne --yes nur anzeigen)",
            "importer les résultats renvoyés par l'usine (sans --yes il les montre seulement)",
            "importare i risultati restituiti dalla fabbrica (senza --yes li mostra soltanto)",
            "工場から返った結果を取り込む（--yes なしでは表示のみ）",
            "导入工厂返回的结果（不加 --yes 时只显示）",
            "importar os resultados devolvidos pela fábrica (sem --yes só os mostra)",
        ],
    ),
    (
        "help",
        [
            "this text (also --help or -h after a command)",
            "este texto (también --help o -h detrás de una orden)",
            "dieser Text (auch --help oder -h nach einem Befehl)",
            "ce texte (aussi --help ou -h après une commande)",
            "questo testo (anche --help o -h dopo un comando)",
            "この説明（コマンドの後の --help または -h でも表示）",
            "本说明（在命令后加 --help 或 -h 也可以）",
            "este texto (também --help ou -h depois de um comando)",
        ],
    ),
];

const TITLE: [&str; 8] = [
    "eh3d-launcher: the hub of the EH3D Fabrication Suite",
    "eh3d-launcher: el centro de la EH3D Fabrication Suite",
    "eh3d-launcher: die Zentrale der EH3D Fabrication Suite",
    "eh3d-launcher : le centre de la EH3D Fabrication Suite",
    "eh3d-launcher: il centro della EH3D Fabrication Suite",
    "eh3d-launcher：EH3D Fabrication Suite のハブ",
    "eh3d-launcher：EH3D Fabrication Suite 的中枢",
    "eh3d-launcher: o centro da EH3D Fabrication Suite",
];

const NOTES: [[&str; 3]; 8] = [
    [
        "PROJECT is an archive (.eh3d) or a project list (.eh3dlist).",
        "list takes --workspace, or the variable EH3D_WORKSPACE, or the line 'workspace' of launcher.cfg, or '..'; launch takes the line 'workspace = FULL_PATH' of launcher.cfg only.",
        "launcher.cfg, the recent projects and the history are in the folder of EH3D_LAUNCHER_DIR (default: the application data folder).",
    ],
    [
        "PROJECT es un paquete (.eh3d) o una lista de proyecto (.eh3dlist).",
        "list usa --workspace, o la variable EH3D_WORKSPACE, o la línea 'workspace' de launcher.cfg, o '..'; launch usa solo la línea 'workspace = RUTA_COMPLETA' de launcher.cfg.",
        "launcher.cfg, los proyectos recientes y el historial están en la carpeta de EH3D_LAUNCHER_DIR (por defecto: la de datos de aplicación).",
    ],
    [
        "PROJECT ist ein Archiv (.eh3d) oder eine Projektliste (.eh3dlist).",
        "list nutzt --workspace, die Variable EH3D_WORKSPACE, die Zeile 'workspace' aus launcher.cfg oder '..'; launch nutzt nur die Zeile 'workspace = VOLLSTÄNDIGER_PFAD' aus launcher.cfg.",
        "launcher.cfg, letzte Projekte und Verlauf liegen im Ordner aus EH3D_LAUNCHER_DIR (Standard: Ordner der Anwendungsdaten).",
    ],
    [
        "PROJECT est une archive (.eh3d) ou une liste de projet (.eh3dlist).",
        "list prend --workspace, ou la variable EH3D_WORKSPACE, ou la ligne 'workspace' de launcher.cfg, ou '..' ; launch ne prend que la ligne 'workspace = CHEMIN_COMPLET' de launcher.cfg.",
        "launcher.cfg, les projets récents et l'historique sont dans le dossier de EH3D_LAUNCHER_DIR (par défaut : les données d'application).",
    ],
    [
        "PROJECT è un archivio (.eh3d) o un elenco di progetto (.eh3dlist).",
        "list usa --workspace, o la variabile EH3D_WORKSPACE, o la riga 'workspace' di launcher.cfg, o '..'; launch usa solo la riga 'workspace = PERCORSO_COMPLETO' di launcher.cfg.",
        "launcher.cfg, i progetti recenti e la cronologia sono nella cartella di EH3D_LAUNCHER_DIR (predefinita: i dati delle applicazioni).",
    ],
    [
        "PROJECT はアーカイブ（.eh3d）またはプロジェクト一覧（.eh3dlist）です。",
        "list は --workspace、変数 EH3D_WORKSPACE、launcher.cfg の 'workspace' の行、または '..' を使います。launch は launcher.cfg の 'workspace = フルパス' の行だけを使います。",
        "launcher.cfg、最近のプロジェクト、履歴は EH3D_LAUNCHER_DIR のフォルダにあります（既定：アプリケーションデータのフォルダ）。",
    ],
    [
        "PROJECT 是压缩包（.eh3d）或项目列表（.eh3dlist）。",
        "list 使用 --workspace、变量 EH3D_WORKSPACE、launcher.cfg 中的 'workspace' 一行或 '..'；launch 只使用 launcher.cfg 中的 'workspace = 完整路径' 一行。",
        "launcher.cfg、最近项目和历史记录位于 EH3D_LAUNCHER_DIR 指定的文件夹（默认：应用数据文件夹）。",
    ],
    [
        "PROJECT é um arquivo (.eh3d) ou uma lista de projeto (.eh3dlist).",
        "list usa --workspace, ou a variável EH3D_WORKSPACE, ou a linha 'workspace' do launcher.cfg, ou '..'; launch usa só a linha 'workspace = CAMINHO_COMPLETO' de launcher.cfg.",
        "launcher.cfg, os projetos recentes e o histórico estão na pasta de EH3D_LAUNCHER_DIR (por omissão: a dos dados de aplicações).",
    ],
];

const EXIT_CODES: [&str; 8] = [
    "Exit codes: 0 done; 1 the work failed (a check not passed, a damaged project, a file that cannot be read or written); 2 wrong use of the command line.",
    "Códigos de salida: 0 hecho; 1 el trabajo falló (una comprobación no superada, un proyecto dañado, un archivo que no se puede leer o escribir); 2 uso incorrecto de la línea de órdenes.",
    "Exit-Codes: 0 erledigt; 1 die Arbeit schlug fehl (Prüfung nicht bestanden, beschädigtes Projekt, Datei nicht lesbar oder schreibbar); 2 falsche Benutzung der Befehlszeile.",
    "Codes de sortie : 0 terminé ; 1 le travail a échoué (contrôle non réussi, projet endommagé, fichier illisible ou impossible à écrire) ; 2 mauvaise utilisation de la ligne de commande.",
    "Codici di uscita: 0 fatto; 1 il lavoro è fallito (controllo non superato, progetto danneggiato, file non leggibile o non scrivibile); 2 uso errato della riga di comando.",
    "終了コード：0 完了、1 処理の失敗（検査の不合格、壊れたプロジェクト、読み書きできないファイル）、2 コマンドラインの誤った使い方。",
    "退出码：0 完成；1 工作失败（检查未通过、项目损坏、文件无法读写）；2 命令行用法错误。",
    "Códigos de saída: 0 feito; 1 o trabalho falhou (verificação não aprovada, projeto danificado, ficheiro que não se pode ler ou escrever); 2 utilização incorreta da linha de comandos.",
];

/// The syntax of a command, as the help writes it.
pub fn syntax(command: &str) -> &'static str {
    COMMANDS
        .iter()
        .map(|(s, _)| *s)
        .find(|s| {
            s.strip_prefix(command)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
        })
        .unwrap_or("help")
}

/// The whole help in a language.
pub fn help(lang: Lang) -> String {
    let k = lang as usize;
    let mut out = format!("{}\n\n", TITLE[k]);
    for (syntax, what) in &COMMANDS {
        out.push_str(&format!("  eh3d-launcher {syntax}\n      {}\n", what[k]));
    }
    out.push('\n');
    for note in NOTES[k] {
        out.push_str(note);
        out.push('\n');
    }
    out.push_str(EXIT_CODES[k]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sentence_has_the_same_places_in_the_eight_languages() {
        for s in Say::ALL {
            let places = |l: Lang| {
                (0..5)
                    .filter(|k| s.words()[l as usize].contains(&format!("{{{k}}}")))
                    .count()
            };
            for l in Lang::ALL {
                assert!(!s.words()[l as usize].trim().is_empty());
                assert_eq!(places(l), places(Lang::En), "{s:?} in {}", l.code());
            }
        }
    }

    #[test]
    fn the_help_names_every_command_and_exit_code_in_each_language() {
        for l in Lang::ALL {
            let text = help(l);
            for (syntax, what) in &COMMANDS {
                assert!(text.contains(syntax), "{syntax} in {}", l.code());
                assert!(!what[l as usize].is_empty());
            }
            for code in ["0", "1", "2"] {
                assert!(EXIT_CODES[l as usize].contains(code));
            }
        }
        assert_eq!(syntax("pack"), "pack LIST.eh3dlist ARCHIVE.eh3d");
    }
}
