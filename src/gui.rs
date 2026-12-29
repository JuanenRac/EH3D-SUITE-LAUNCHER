// =============================================================================
// EH3D-SUITE-LAUNCHER - src/gui.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The window itself (built with the `gui` feature): it draws the state of `window::Window` and passes on what the person does. Everything that can be decided without a screen is
//! decided there, in code that is tested. A program is started on a thread of its own, so the window keeps answering while the program runs.

use crate::browse;
use crate::fab_text::Fab;
use crate::fab_window::PickField;
use crate::fabrication::PROFILES;
use crate::lang::{fill, Lang, Msg};
use crate::launch::Outcome;
use crate::releases::{Row, State};
use crate::settings::MIN_WINDOW;
use crate::shot::{ShotRequest, ShotTheme, PATIENCE_FRAMES};
use crate::store::{run_check, run_install, run_update};
use crate::window::{run_job, Dialog, DialogKind, LaunchJob, Window};
use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, Stroke};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

// the colours of the theme Forge, the one the other programs of the suite start with: amber on charcoal
const PANEL: Color32 = Color32::from_rgb(0x17, 0x13, 0x10);
const RAISED: Color32 = Color32::from_rgb(0x22, 0x1c, 0x17);
const TEXT: Color32 = Color32::from_rgb(0xf4, 0xec, 0xe0);
const DIM: Color32 = Color32::from_rgb(0x9c, 0x8d, 0x7a);
const ACCENT: Color32 = Color32::from_rgb(0xff, 0xb0, 0x00);
const OK: Color32 = Color32::from_rgb(0x9b, 0xe3, 0x4a);
const DANGER: Color32 = Color32::from_rgb(0xff, 0x54, 0x70);

/// What a program that ended tells the window: its name and how it went.
type Finished = (String, Result<Outcome, String>);

/// What a thread of work about the releases tells the window.
enum Work {
    Checked(Vec<Row>),
    Installed(Result<crate::install::Installed, String>),
    Updated(Result<crate::updater::Report, String>),
}

/// What the person did in a dialog.
enum DialogResult {
    Cancel,
    Accept(Option<PathBuf>),
}

struct App {
    win: Window,
    /// The picture mode, while the window is there only to be photographed.
    shot: Option<ShotState>,
    dialog: Option<Dialog>,
    tx: Sender<Finished>,
    rx: Receiver<Finished>,
    work_tx: Sender<Work>,
    work_rx: Receiver<Work>,
}

fn heading(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).strong().color(ACCENT));
}

impl App {
    fn new(win: Window) -> App {
        let (tx, rx) = channel();
        let (work_tx, work_rx) = channel();
        App {
            win,
            shot: None,
            dialog: None,
            tx,
            rx,
            work_tx,
            work_rx,
        }
    }

    fn open_dialog(&mut self, kind: DialogKind) {
        self.dialog = Some(self.win.dialog(kind));
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        egui::Panel::top("top").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("EH3D-SUITE-LAUNCHER")
                        .strong()
                        .size(18.0)
                        .color(ACCENT),
                );
                ui.separator();
                if ui.button(Msg::NewProject.tr(lang)).clicked() {
                    self.open_dialog(DialogKind::NewProject);
                }
                if ui.button(Msg::OpenProject.tr(lang)).clicked() {
                    self.open_dialog(DialogKind::OpenProject);
                }
                if ui.button(Msg::Refresh.tr(lang)).clicked() {
                    self.win.refresh();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::ComboBox::from_id_salt("language")
                        .selected_text(self.win.lang.name())
                        .show_ui(ui, |ui| {
                            for l in Lang::ALL {
                                ui.selectable_value(&mut self.win.lang, l, l.name());
                            }
                        });
                    ui.label(egui::RichText::new(Msg::Language.tr(lang)).color(DIM));
                });
            });
        });
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        egui::Panel::bottom("status").show(ui, |ui| {
            let colour = if self.win.status.is_problem() {
                DANGER
            } else {
                OK
            };
            ui.label(egui::RichText::new(self.win.status.text(lang)).color(colour));
        });
    }

    fn recent_panel(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        egui::Panel::left("recent")
            .default_size(260.0)
            .show(ui, |ui| {
                ui.add_space(4.0);
                heading(ui, Msg::RecentProjects.tr(lang));
                ui.separator();
                if self.win.recent.is_empty() {
                    ui.label(egui::RichText::new(Msg::NoRecent.tr(lang)).color(DIM));
                }
                let (mut open, mut forget, mut clear) = (None, None, false);
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (i, entry) in self.win.recent.iter().enumerate() {
                        let mut name = Path::new(entry)
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| entry.clone());
                        let mut text = egui::RichText::new(name.as_str());
                        if !Path::new(entry).is_file() {
                            name = format!("{name} ({})", Msg::Missing.tr(lang));
                            text = egui::RichText::new(name).color(DIM);
                        }
                        let row = ui
                            .selectable_label(false, text)
                            .on_hover_text(entry.as_str());
                        if row.clicked() {
                            open = Some(i);
                        }
                        row.context_menu(|ui| {
                            if ui.button(Msg::Forget.tr(lang)).clicked() {
                                forget = Some(i);
                                ui.close();
                            }
                        });
                    }
                    if !self.win.recent.is_empty() {
                        ui.add_space(8.0);
                        clear = ui.small_button(Msg::ClearList.tr(lang)).clicked();
                    }
                });
                if let Some(i) = open {
                    self.win.open_recent(i);
                }
                if let Some(i) = forget {
                    self.win.forget_recent(i);
                }
                if clear {
                    self.win.clear_recent();
                }
            });
    }

    fn project_section(&mut self, ui: &mut egui::Ui, lang: Lang) {
        heading(ui, Msg::CurrentProject.tr(lang));
        ui.separator();
        let Some(open) = &self.win.project else {
            ui.label(egui::RichText::new(Msg::NoProjectHint.tr(lang)).color(DIM));
            return;
        };
        let title = format!("{} - {}", open.project.name, open.path().display());
        let is_archive = open.archive.is_some();
        let rows: Vec<(String, String)> = open
            .project
            .layers
            .iter()
            .map(|l| (l.path.clone(), l.kind.key().to_string()))
            .collect();
        ui.label(egui::RichText::new(title).strong());
        let (mut add, mut verify, mut remove) = (false, false, None);
        let mut save = None;
        ui.horizontal(|ui| {
            add = ui.button(Msg::AddLayer.tr(lang)).clicked();
            verify = ui.button(Msg::VerifyFiles.tr(lang)).clicked();
            ui.checkbox(&mut self.win.with_project, Msg::WithProject.tr(lang));
        });
        if is_archive {
            ui.horizontal(|ui| {
                if ui.button(Msg::Save.tr(lang)).clicked() {
                    save = Some(false);
                }
                if ui.button(Msg::SaveChanged.tr(lang)).clicked() {
                    save = Some(true);
                }
            });
        }
        if rows.is_empty() {
            ui.label(egui::RichText::new(Msg::NoLayers.tr(lang)).color(DIM));
        }
        ui.label(egui::RichText::new(Msg::Layers.tr(lang)).color(DIM));
        for (i, (path, kind)) in rows.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(path.as_str());
                ui.label(egui::RichText::new(kind.as_str()).color(DIM));
                if ui.small_button(Msg::Remove.tr(lang)).clicked() {
                    remove = Some(i);
                }
            });
        }
        if add {
            self.open_dialog(DialogKind::AddLayer);
        }
        if verify {
            self.win.verify();
        }
        if let Some(i) = remove {
            self.win.remove_layer(i);
        }
        if let Some(changed_files) = save {
            self.win.save_archive(changed_files);
        }
        ui.add_space(4.0);
        egui::CollapsingHeader::new(Msg::History.tr(lang)).show(ui, |ui| {
            if self.win.history.is_empty() {
                ui.label(egui::RichText::new(Msg::NoHistory.tr(lang)).color(DIM));
            }
            for entry in &self.win.history {
                ui.label(egui::RichText::new(entry.text(lang)).color(DIM));
            }
        });
    }

    /// Local manufacture of the open archive: its branches, the package for a factory, the signature and the results that come back.
    fn fabrication_section(&mut self, ui: &mut egui::Ui, lang: Lang) {
        self.win.fab_follow();
        heading(ui, Fab::Title.tr(lang));
        ui.separator();
        if self.win.fab.file().is_none() {
            ui.label(egui::RichText::new(Fab::NeedArchive.tr(lang)).color(DIM));
            return;
        }
        ui.label(egui::RichText::new(Fab::Branches.tr(lang)).color(DIM));
        if self.win.fab.branches.is_empty() {
            ui.label(egui::RichText::new(Fab::NoBranches.tr(lang)).color(DIM));
        }
        for branch in &self.win.fab.branches {
            ui.monospace(branch.text(lang));
        }
        let default_package = self.win.fab.default_package();
        let mut pick = None;
        let (mut preview, mut export, mut sign, mut look, mut import) =
            (false, false, false, false, false);
        let fab = &mut self.win.fab;
        let field = |ui: &mut egui::Ui, label: Fab, text: &mut String, hint: &str, secret: bool| {
            ui.label(label.tr(lang));
            ui.add(
                egui::TextEdit::singleline(text)
                    .desired_width(360.0)
                    .password(secret)
                    .hint_text(hint),
            );
        };
        egui::Grid::new("fab_export").num_columns(3).show(ui, |ui| {
            ui.label(Fab::Profile.tr(lang));
            egui::ComboBox::from_id_salt("fab_profile")
                .selected_text(PROFILES.get(fab.profile).copied().unwrap_or(PROFILES[0]))
                .show_ui(ui, |ui| {
                    for (i, name) in PROFILES.iter().enumerate() {
                        ui.selectable_value(&mut fab.profile, i, *name);
                    }
                });
            ui.end_row();
            field(ui, Fab::Revision, &mut fab.revision, "", false);
            ui.end_row();
            field(
                ui,
                Fab::PackageFile,
                &mut fab.package,
                &default_package,
                false,
            );
            ui.end_row();
            field(ui, Fab::KeyFile, &mut fab.key, "", false);
            if ui.button(Fab::Browse.tr(lang)).clicked() {
                pick = Some(PickField::Key);
            }
            ui.end_row();
            field(ui, Fab::Password, &mut fab.password, "", true);
            ui.end_row();
        });
        ui.label(egui::RichText::new(Fab::Mark.tr(lang)).color(DIM));
        ui.horizontal(|ui| {
            for (i, word) in ["code", "cad", "origin"].into_iter().enumerate() {
                ui.checkbox(&mut fab.marked[i], word);
            }
        });
        ui.checkbox(&mut fab.sign_branches, Fab::SignBranches.tr(lang));
        ui.checkbox(&mut fab.replace_signature, Fab::ReplaceSignature.tr(lang));
        ui.horizontal(|ui| {
            preview = ui.button(Fab::Preview.tr(lang)).clicked();
            export = ui
                .add_enabled(fab.may_export(), egui::Button::new(Fab::Export.tr(lang)))
                .clicked();
            sign = ui.button(Fab::Sign.tr(lang)).clicked();
        });
        if let Some(shown) = fab.preview.as_ref().filter(|_| fab.may_export()) {
            ui.label(Fab::FilesLeave.say(lang, &[&shown.files.len().to_string()]));
            egui::ScrollArea::vertical()
                .id_salt("fab_files")
                .max_height(160.0)
                .show(ui, |ui| {
                    for name in &shown.files {
                        ui.monospace(name.as_str());
                    }
                });
            if !shown.stay.is_empty() {
                ui.label(Fab::Stay.say(lang, &[&shown.stay.join(" ")]));
            }
            for warning in &shown.warnings {
                ui.colored_label(DANGER, Fab::Warning.say(lang, &[warning]));
            }
        }
        ui.add_space(8.0);
        ui.label(egui::RichText::new(Fab::Results.tr(lang)).color(DIM));
        egui::Grid::new("fab_import").num_columns(3).show(ui, |ui| {
            field(ui, Fab::Results, &mut fab.results, "", false);
            if ui.button(Fab::Browse.tr(lang)).clicked() {
                pick = Some(PickField::Results);
            }
            ui.end_row();
            field(ui, Fab::PublicKey, &mut fab.pubkey, "", false);
            if ui.button(Fab::Browse.tr(lang)).clicked() {
                pick = Some(PickField::PublicKey);
            }
            ui.end_row();
        });
        ui.checkbox(&mut fab.replace_lots, Fab::ReplaceLots.tr(lang));
        if fab.shown.as_ref().is_some_and(|s| !s.verified) {
            ui.colored_label(DANGER, Fab::Unverified.tr(lang));
        }
        ui.horizontal(|ui| {
            look = ui.button(Fab::Look.tr(lang)).clicked();
            import = ui
                .add_enabled(fab.may_import(), egui::Button::new(Fab::Import.tr(lang)))
                .clicked();
        });
        if let Some(shown) = &fab.shown {
            for (line, warning) in &shown.lines {
                if *warning {
                    ui.colored_label(DANGER, line.as_str());
                } else {
                    ui.label(line.as_str());
                }
            }
        }
        if preview {
            self.win.fab_preview();
        }
        if export {
            self.win.fab_export();
        }
        if sign {
            self.win.fab_sign();
        }
        if look {
            self.win.fab_look();
        }
        if import {
            self.win.fab_import();
        }
        if let Some(field) = pick {
            self.open_dialog(DialogKind::Pick(field));
        }
    }

    fn programs_section(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, lang: Lang) {
        heading(ui, Msg::Programs.tr(lang));
        ui.separator();
        ui.checkbox(&mut self.win.show_all, Msg::ShowAll.tr(lang));
        if let Some(ws) = &self.win.workspace {
            let folder = ws.display().to_string();
            ui.label(
                egui::RichText::new(fill(Msg::Workspace.tr(lang), &[folder.as_str()])).color(DIM),
            );
        }
        if let Some(why) = &self.win.workspace_error {
            ui.colored_label(DANGER, why.as_str());
        }
        let rows = self.win.visible_programs();
        if rows.is_empty() && self.win.workspace.is_some() {
            ui.label(egui::RichText::new(Msg::NoPrograms.tr(lang)).color(DIM));
        }
        let mut launch = None;
        let mut update = None;
        let can_update = self.win.settings.updater.is_some();
        egui::Grid::new("programs")
            .striped(true)
            .num_columns(if can_update { 6 } else { 5 })
            .show(ui, |ui| {
                ui.label("");
                for head in [Msg::Version, Msg::Maturity, Msg::State] {
                    ui.label(egui::RichText::new(head.tr(lang)).color(DIM));
                }
                ui.label("");
                ui.end_row();
                for &i in &rows {
                    let p = &self.win.programs[i];
                    ui.label(p.module.name.as_str());
                    ui.label(p.module.version.as_str());
                    ui.label(p.module.maturity.as_str());
                    let (word, colour) = if p.built {
                        (Msg::Built, OK)
                    } else {
                        (Msg::NotBuilt, DIM)
                    };
                    ui.label(egui::RichText::new(word.tr(lang)).color(colour));
                    let free = !self.win.running.contains(&p.module.name);
                    if ui
                        .add_enabled(
                            p.launchable() && free,
                            egui::Button::new(Msg::Launch.tr(lang)),
                        )
                        .clicked()
                    {
                        launch = Some(i);
                    }
                    if can_update
                        && crate::updater::repository(&p.module.name).is_some()
                        && ui
                            .add_enabled(
                                free && !self.win.store.busy(),
                                egui::Button::new(Msg::Update.tr(lang)),
                            )
                            .clicked()
                    {
                        update = Some(i);
                    }
                    ui.end_row();
                }
            });
        if let Some(job) = launch.and_then(|i| self.win.begin_launch(i)) {
            self.start(ctx, job);
        }
        if let Some(i) = update {
            self.win.ask_update(i);
        }
        for line in &self.win.store.report {
            ui.label(egui::RichText::new(line.as_str()).color(DIM));
        }
    }

    fn start(&self, ctx: &egui::Context, job: LaunchJob) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = run_job(&job);
            let _ = tx.send((job.name.clone(), result));
            ctx.request_repaint();
        });
    }

    fn work(&self, ctx: &egui::Context, run: impl FnOnce() -> Work + Send + 'static) {
        let tx = self.work_tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(run());
            ctx.request_repaint();
        });
    }

    fn installed_section(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, lang: Lang) {
        heading(ui, Msg::InstalledTitle.tr(lang));
        ui.separator();
        if self.win.store.installed.is_empty() {
            ui.label(egui::RichText::new(Msg::NoneInstalled.tr(lang)).color(DIM));
        }
        let mut launch = None;
        let mut retire = None;
        egui::Grid::new("installed")
            .striped(true)
            .num_columns(4)
            .show(ui, |ui| {
                for (i, found) in self.win.store.installed.iter().enumerate() {
                    ui.label(found.repo.as_str());
                    ui.label(found.version.as_str())
                        .on_hover_text(found.dir.display().to_string());
                    if ui
                        .add_enabled(
                            self.win.installed_launchable(found),
                            egui::Button::new(Msg::Launch.tr(lang)),
                        )
                        .clicked()
                    {
                        launch = Some(i);
                    }
                    if ui
                        .add_enabled(
                            !self.win.store.busy() && !self.win.running.contains(&found.repo),
                            egui::Button::new(Msg::Retire.tr(lang)),
                        )
                        .clicked()
                    {
                        retire = Some(i);
                    }
                    ui.end_row();
                }
            });
        if let Some(job) = launch.and_then(|i| self.win.begin_launch_installed(i)) {
            self.start(ctx, job);
        }
        if let Some(i) = retire {
            self.win.ask_retire(i);
        }
    }

    /// The question before a version is retired.
    fn retire_window(&mut self, ctx: &egui::Context) {
        let lang = self.win.lang;
        let Some(found) = &self.win.store.retiring else {
            return;
        };
        let question = fill(
            Msg::RetireConfirm.tr(lang),
            &[found.repo.as_str(), found.version.as_str()],
        );
        let (mut yes, mut no) = (false, false);
        egui::Window::new(Msg::InstalledTitle.tr(lang))
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(question);
                ui.horizontal(|ui| {
                    yes = ui.button(Msg::RetireYes.tr(lang)).clicked();
                    no = ui.button(Msg::Cancel.tr(lang)).clicked();
                });
            });
        if no {
            self.win.cancel_retire();
        }
        if yes {
            self.win.confirm_retire();
        }
    }

    /// The question before EH3D-UPDATER is started.
    fn update_window(&mut self, ctx: &egui::Context) {
        let lang = self.win.lang;
        let (Some(repo), Some(program)) = (
            self.win.store.update_confirm,
            self.win.settings.updater.as_ref(),
        ) else {
            return;
        };
        let program = program.display().to_string();
        let question = fill(Msg::UpdateConfirm.tr(lang), &[repo, program.as_str()]);
        let (mut yes, mut no) = (false, false);
        egui::Window::new(Msg::Programs.tr(lang))
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(question);
                ui.horizontal(|ui| {
                    yes = ui.button(Msg::UpdateYes.tr(lang)).clicked();
                    no = ui.button(Msg::Cancel.tr(lang)).clicked();
                });
            });
        if no {
            self.win.cancel_update();
        }
        if yes {
            if let Some(job) = self.win.confirm_update() {
                self.work(ctx, move || Work::Updated(run_update(&job)));
            }
        }
    }

    fn published_section(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, lang: Lang) {
        heading(ui, Msg::PubTitle.tr(lang));
        ui.separator();
        ui.checkbox(&mut self.win.store.online, Msg::AskGitHub.tr(lang));
        let ready = self.win.store.online && !self.win.store.busy();
        if ui
            .add_enabled(ready, egui::Button::new(Msg::CheckNow.tr(lang)))
            .clicked()
        {
            if let Some(job) = self.win.begin_check() {
                self.work(ctx, move || Work::Checked(run_check(&job)));
            }
        }
        if self.win.store.rows.is_empty() {
            return;
        }
        let mut ask = None;
        egui::Grid::new("published")
            .striped(true)
            .num_columns(5)
            .show(ui, |ui| {
                ui.label("");
                for head in [Msg::ColInstalled, Msg::ColPublished, Msg::State] {
                    ui.label(egui::RichText::new(head.tr(lang)).color(DIM));
                }
                ui.label("");
                ui.end_row();
                for (i, row) in self.win.store.rows.iter().enumerate() {
                    ui.label(row.repo.as_str());
                    ui.label(row.installed.as_deref().unwrap_or("-"));
                    ui.label(row.published.as_ref().map_or("-", |p| p.version.as_str()));
                    let (word, colour) = match row.state {
                        State::NotInstalled => (Msg::StNotInstalled, DIM),
                        State::Newer => (Msg::StNewer, ACCENT),
                        State::Current => (Msg::StCurrent, OK),
                        State::NoPackage => (Msg::StNoPackage, DIM),
                        State::Failed => (Msg::StFailed, DANGER),
                    };
                    ui.label(egui::RichText::new(word.tr(lang)).color(colour));
                    if row.installable
                        && ui
                            .add_enabled(ready, egui::Button::new(Msg::Install.tr(lang)))
                            .clicked()
                    {
                        ask = Some(i);
                    }
                    ui.end_row();
                }
            });
        if let Some(i) = ask {
            self.win.ask_install(i);
        }
    }

    /// The question before an installation: nothing is downloaded until the person answers yes.
    fn confirm_window(&mut self, ctx: &egui::Context) {
        let lang = self.win.lang;
        let Some(plan) = &self.win.store.confirm else {
            return;
        };
        let dir = plan.dir.display().to_string();
        let question = fill(
            Msg::ConfirmText.tr(lang),
            &[plan.app.repo, plan.release.version.as_str(), dir.as_str()],
        );
        let (mut yes, mut no) = (false, false);
        egui::Window::new(Msg::PubTitle.tr(lang))
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(question);
                ui.horizontal(|ui| {
                    yes = ui.button(Msg::ConfirmYes.tr(lang)).clicked();
                    no = ui.button(Msg::Cancel.tr(lang)).clicked();
                });
            });
        if no {
            self.win.cancel_install();
        }
        if yes {
            if let Some(job) = self.win.confirm_install() {
                self.work(ctx, move || Work::Installed(run_install(&job)));
            }
        }
    }

    fn details_section(&self, ui: &mut egui::Ui, lang: Lang) {
        if !self.win.details.is_empty() {
            ui.add_space(8.0);
            heading(ui, Msg::Details.tr(lang));
            ui.separator();
            for line in &self.win.details {
                ui.colored_label(DANGER, line.as_str());
            }
        }
        if !self.win.skipped.is_empty() {
            ui.add_space(8.0);
            heading(ui, Msg::Skipped.tr(lang));
            ui.separator();
            for line in &self.win.skipped {
                ui.label(egui::RichText::new(line.as_str()).color(DIM));
            }
        }
    }

    fn centre(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        let ctx = ui.ctx().clone();
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                self.project_section(ui, lang);
                ui.add_space(12.0);
                self.fabrication_section(ui, lang);
                ui.add_space(12.0);
                self.programs_section(ui, &ctx, lang);
                ui.add_space(12.0);
                self.installed_section(ui, &ctx, lang);
                ui.add_space(12.0);
                self.published_section(ui, &ctx, lang);
                self.details_section(ui, lang);
            });
        });
    }

    fn dialog_window(&mut self, ctx: &egui::Context) {
        let Some(mut dialog) = self.dialog.take() else {
            return;
        };
        match show_dialog(ctx, &mut dialog, self.win.lang) {
            None => self.dialog = Some(dialog),
            Some(DialogResult::Cancel) => {}
            Some(DialogResult::Accept(picked)) => {
                // a refused action says why in the status bar and the dialog stays so that another try is possible
                if !self.win.accept(&dialog, picked) {
                    self.dialog = Some(dialog);
                }
            }
        }
    }
}

/// Draws the dialog that opens a file, adds one to the project or asks for the file and the name of a new project, and says what the person chose.
fn show_dialog(ctx: &egui::Context, d: &mut Dialog, lang: Lang) -> Option<DialogResult> {
    let mut result = None;
    let mut open = true;
    let title = match d.kind {
        DialogKind::OpenProject => Msg::OpenTitle,
        DialogKind::NewProject => Msg::NewTitle,
        DialogKind::AddLayer => Msg::AddTitle,
        DialogKind::Pick(_) => Msg::OpenTitle,
    };
    let kind = d.kind;
    egui::Window::new(title.tr(lang))
        .open(&mut open)
        .collapsible(false)
        .default_size([620.0, 460.0])
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button(Msg::Up.tr(lang)).clicked() {
                    d.browser.up();
                }
                let edit = egui::TextEdit::singleline(&mut d.browser.path_text)
                    .desired_width(ui.available_width());
                let response = ui.add(edit);
                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    if let Some(p) = d.browser.go_typed() {
                        if kind != DialogKind::NewProject {
                            result = Some(DialogResult::Accept(Some(p)));
                        }
                    }
                }
            });
            if let Some(e) = &d.browser.error {
                ui.colored_label(DANGER, e.as_str());
            }
            if ui
                .checkbox(&mut d.browser.show_all, Msg::AllFiles.tr(lang))
                .changed()
            {
                d.browser.refresh();
            }
            egui::ScrollArea::vertical()
                .max_height(280.0)
                .show(ui, |ui| {
                    if d.browser.entries.is_empty() {
                        ui.label(egui::RichText::new(Msg::EmptyFolder.tr(lang)).color(DIM));
                    }
                    for e in d.browser.entries.clone() {
                        let label = if e.is_dir {
                            format!("{}/", e.name)
                        } else {
                            format!("{}    ({})", e.name, browse::size_text(e.size))
                        };
                        if !ui.selectable_label(false, label).clicked() {
                            continue;
                        }
                        if e.is_dir {
                            d.browser.enter(&e.name);
                        } else if kind == DialogKind::NewProject {
                            d.file_name = e.name.clone();
                        } else if let Some(p) = d.browser.enter(&e.name) {
                            result = Some(DialogResult::Accept(Some(p)));
                        }
                    }
                });
            ui.separator();
            if kind == DialogKind::NewProject {
                ui.horizontal(|ui| {
                    ui.label(Msg::FileName.tr(lang));
                    ui.add(egui::TextEdit::singleline(&mut d.file_name).desired_width(240.0));
                });
                ui.horizontal(|ui| {
                    ui.label(Msg::ProjectName.tr(lang));
                    ui.add(egui::TextEdit::singleline(&mut d.project_name).desired_width(240.0));
                });
            }
            ui.horizontal(|ui| {
                if kind == DialogKind::NewProject && ui.button(Msg::Create.tr(lang)).clicked() {
                    result = Some(DialogResult::Accept(None));
                }
                if ui.button(Msg::Cancel.tr(lang)).clicked() {
                    result = Some(DialogResult::Cancel);
                }
            });
        });
    if !open && result.is_none() {
        result = Some(DialogResult::Cancel);
    }
    result
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // the programs that ended since the last frame
        while let Ok((name, result)) = self.rx.try_recv() {
            self.win.finish_launch(&name, result);
        }
        while let Ok(work) = self.work_rx.try_recv() {
            match work {
                Work::Checked(rows) => self.win.finish_check(rows),
                Work::Installed(result) => self.win.finish_install(result),
                Work::Updated(result) => self.win.finish_update(result),
            }
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::O)) {
            self.open_dialog(DialogKind::OpenProject);
        }
        self.top_bar(ui);
        self.status_bar(ui);
        self.recent_panel(ui);
        self.centre(ui);
        self.dialog_window(&ctx);
        self.confirm_window(&ctx);
        self.retire_window(&ctx);
        self.update_window(&ctx);
        self.shot_tick(&ctx);
    }
}

/// The icon of the program for the window, from the file of the brand.
fn window_icon() -> Option<egui::IconData> {
    let bytes: &[u8] = include_bytes!("../images/brand/png/icon-256.png");
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
        return None;
    }
    buf.truncate(info.buffer_size());
    Some(egui::IconData {
        rgba: buf,
        width: info.width,
        height: info.height,
    })
}

/// The fonts of the system that draw Japanese and Chinese are added to the ones of egui, which have no such letters.
fn install_fonts(ctx: &egui::Context) {
    let candidates = [
        "C:/Windows/Fonts/msyh.ttc",
        "C:/Windows/Fonts/YuGothM.ttc",
        "C:/Windows/Fonts/meiryo.ttc",
        "C:/Windows/Fonts/simsun.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
        "/System/Library/Fonts/PingFang.ttc",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            let mut fonts = FontDefinitions::default();
            fonts
                .font_data
                .insert("cjk".into(), Arc::new(FontData::from_owned(bytes)));
            for family in [FontFamily::Monospace, FontFamily::Proportional] {
                fonts.families.entry(family).or_default().push("cjk".into());
            }
            ctx.set_fonts(fonts);
            return;
        }
    }
}

/// The colours of the theme Forge for the controls of egui.
fn apply_theme(ctx: &egui::Context, theme: ShotTheme) {
    match theme {
        ShotTheme::Forge => {}
        ShotTheme::Dark => {
            ctx.set_visuals(egui::Visuals::dark());
            return;
        }
        ShotTheme::Light => {
            ctx.set_visuals(egui::Visuals::light());
            return;
        }
    }
    let mut v = egui::Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = RAISED;
    v.extreme_bg_color = Color32::from_rgb(0x14, 0x11, 0x0e);
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = Color32::from_rgba_unmultiplied(0xff, 0xb0, 0x00, 110);
    v.selection.stroke = Stroke::new(1.5, ACCENT);
    v.widgets.inactive.bg_stroke =
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xff, 0xb0, 0x00, 110));
    v.widgets.inactive.weak_bg_fill = RAISED;
    v.widgets.hovered.bg_stroke = Stroke::new(1.5, ACCENT);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x33, 0x28, 0x1c);
    v.widgets.active.bg_stroke = Stroke::new(2.0, ACCENT);
    v.widgets.inactive.corner_radius = 6.0.into();
    v.widgets.hovered.corner_radius = 6.0.into();
    v.widgets.active.corner_radius = 6.0.into();
    ctx.set_visuals(v);
}

/// Opens the window for the launcher whose files are in `data_dir`. The size of the window and the language come from `launcher.cfg` there.
pub fn run(data_dir: PathBuf) -> eframe::Result {
    let win = Window::new(data_dir);
    let size = [
        win.settings.window_width as f32,
        win.settings.window_height as f32,
    ];
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size(size)
        .with_min_inner_size([MIN_WINDOW.0 as f32, MIN_WINDOW.1 as f32])
        .with_title("EH3D-SUITE-LAUNCHER");
    if let Some(icon) = window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "EH3D-SUITE-LAUNCHER",
        options,
        Box::new(move |cc| {
            install_fonts(&cc.egui_ctx);
            apply_theme(&cc.egui_ctx, ShotTheme::Forge);
            Ok(Box::new(App::new(win)))
        }),
    )
}

/// How the picture mode ended: nothing yet, the file was written, or the reason it was not.
type ShotOutcome = Arc<Mutex<Option<Result<(), String>>>>;

/// The picture being taken.
struct ShotState {
    request: ShotRequest,
    frame: u32,
    outcome: ShotOutcome,
}

impl App {
    /// Counts the frames, asks for the picture after the frames waited, writes it and closes the window when it is written or when it does not come.
    fn shot_tick(&mut self, ctx: &egui::Context) {
        let Some(shot) = self.shot.as_mut() else {
            return;
        };
        shot.frame += 1;
        ctx.request_repaint();
        let due = 3 + shot.request.wait;
        let finished = match shot.outcome.lock() {
            Ok(slot) => slot.is_some(),
            Err(_) => true,
        };
        if finished {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if shot.frame == due {
            let (output, replace) = (shot.request.output.clone(), shot.request.replace);
            let (outcome, repaint) = (shot.outcome.clone(), ctx.clone());
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                egui::ScreenshotCallback::new(move |image| {
                    let result = save_shot_png(&image, &output, replace);
                    if let Ok(mut slot) = outcome.lock() {
                        *slot = Some(result);
                    }
                    repaint.request_repaint();
                }),
            ));
        } else if shot.frame > due + PATIENCE_FRAMES {
            if let Ok(mut slot) = shot.outcome.lock() {
                *slot = Some(Err(
                    "the picture did not come back from the window".to_owned()
                ));
            }
        }
    }
}

/// Writes the picture the window gave back as a PNG file, a new file unless `replace` is true.
fn save_shot_png(image: &egui::ColorImage, path: &Path, replace: bool) -> Result<(), String> {
    let mut open = std::fs::OpenOptions::new();
    open.write(true);
    if replace {
        open.create(true).truncate(true);
    } else {
        open.create_new(true);
    }
    let file = open
        .open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let mut encoder = png::Encoder::new(
        std::io::BufWriter::new(file),
        image.size[0] as u32,
        image.size[1] as u32,
    );
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    let data: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
    writer.write_image_data(&data).map_err(|e| e.to_string())?;
    // the end of the file is written here, so that a failure is reported and not lost in a drop
    writer.finish().map_err(|e| e.to_string())
}

/// Opens the window at the size asked, shows the files, saves the picture as the request says and closes by itself. The window keeps no settings. The answer is the reason when the
/// picture could not be written.
pub fn run_shot(files: Vec<PathBuf>, lang: Lang, request: ShotRequest) -> Result<(), String> {
    if !request.replace && request.output.exists() {
        return Err(format!(
            "{} exists; give --replace to write over it",
            request.output.display()
        ));
    }
    let folder = request
        .output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(Path::to_path_buf);
    if folder.is_some_and(|dir| !dir.is_dir()) {
        return Err(format!(
            "the folder of {} does not exist",
            request.output.display()
        ));
    }
    // a folder is the folder of the programs and a file is a project list; one of each at most
    let (folders, project_files): (Vec<PathBuf>, Vec<PathBuf>) =
        files.into_iter().partition(|f| f.is_dir());
    if let Some(missing) = project_files.iter().find(|f| !f.is_file()) {
        return Err(format!("{} is not a file or a folder", missing.display()));
    }
    if folders.len() > 1 || project_files.len() > 1 {
        return Err("at most one folder of programs and one project list can be shown".to_owned());
    }
    let win = Window::for_shot(
        folders.into_iter().next(),
        project_files.into_iter().next(),
        lang,
    );
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([request.size.0 as f32, request.size.1 as f32])
        .with_title("EH3D-SUITE-LAUNCHER");
    if let Some(icon) = window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    let outcome: ShotOutcome = Arc::new(Mutex::new(None));
    let outcome_for_app = outcome.clone();
    let theme = request.theme;
    eframe::run_native(
        "EH3D-SUITE-LAUNCHER",
        options,
        Box::new(move |cc| {
            install_fonts(&cc.egui_ctx);
            apply_theme(&cc.egui_ctx, theme);
            let mut app = App::new(win);
            app.shot = Some(ShotState {
                request,
                frame: 0,
                outcome: outcome_for_app,
            });
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| e.to_string())?;
    let taken = outcome.lock().map_err(|e| e.to_string())?.take();
    match taken {
        Some(result) => result,
        None => Err("the window closed before the picture was taken".to_owned()),
    }
}
