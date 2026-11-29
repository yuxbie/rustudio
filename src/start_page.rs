//! The Start Page: shown until a place is opened. New place, open a file or
//! folder, and the recent files. Everything is local.

pub mod builtin;
pub mod templates;

use std::path::PathBuf;

use crate::app::{Editor, PendingAction};
use rustudio_engine::theme;

#[derive(Default)]
pub struct StartPage {
    pub visible: bool,
    /// The document open when the page came up: another one hides the page.
    pub doc_id: u64,
    search: String,
}

enum Do {
    New,
    NewKit(rustudio_core::default_scripts::StarterKit),
    OpenFile(Option<PathBuf>),
    OpenFolder,
    ForgetFile(PathBuf),
}

impl StartPage {
    pub fn open_page(&mut self, _name: &str) {}
}

impl Editor {
    pub fn show_start_page(&mut self) {
        self.start.visible = true;
        self.start.doc_id = self.game.doc.id;
    }

    pub fn template_preview_tick(&mut self) {}

    pub fn start_template_file(&mut self, _purpose: &crate::file_dialog::Purpose, _path: PathBuf) {}

    /// Draws the page in place of the editor's chrome; false once it is gone.
    pub fn start_page_ui(&mut self, ui: &mut egui::Ui) -> bool {
        if !self.start.visible {
            return false;
        }
        if self.game.doc.id != self.start.doc_id {
            self.start.visible = false;
            return false;
        }
        let ctx = ui.ctx().clone();
        let mut todo: Vec<Do> = Vec::new();
        if !ctx.egui_wants_keyboard_input() {
            ctx.input_mut(|i| {
                use egui::{Key, KeyboardShortcut, Modifiers};
                if i.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::N)) {
                    todo.push(Do::New);
                }
                if i.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::O)) {
                    todo.push(Do::OpenFile(None));
                }
            });
        }

        egui::Panel::top("start_top")
            .exact_size(48.0)
            .frame(egui::Frame::new().fill(theme::MENU_BAR).inner_margin(egui::Margin::symmetric(16, 0)))
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.heading("rustudio");
                });
            });
        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new("+  New Place").fill(theme::ACCENT)).clicked() {
                    todo.push(Do::New);
                }
                for kit in rustudio_core::default_scripts::StarterKit::ALL {
                    if ui.button(kit.label()).on_hover_text("New place with this Starter Kit").clicked() {
                        todo.push(Do::NewKit(kit));
                    }
                }
                if ui.button("Open File…").clicked() {
                    todo.push(Do::OpenFile(None));
                }
                if ui.button("Open Folder…").clicked() {
                    todo.push(Do::OpenFolder);
                }
                ui.add(egui::TextEdit::singleline(&mut self.start.search).hint_text("Search recent"));
            });
            ui.add_space(12.0);
            ui.label(egui::RichText::new("Recent").strong());
            let q = self.start.search.to_lowercase();
            egui::ScrollArea::vertical().show(ui, |ui| {
                let recent = self.ui.recent.clone();
                for p in recent.iter().filter(|p| p.to_string_lossy().to_lowercase().contains(&q)) {
                    ui.horizontal(|ui| {
                        let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                        if ui.link(name).on_hover_text(p.display().to_string()).clicked() {
                            todo.push(Do::OpenFile(Some(p.clone())));
                        }
                        if ui.small_button("✕").on_hover_text("Remove from the list").clicked() {
                            todo.push(Do::ForgetFile(p.clone()));
                        }
                    });
                }
                if recent.is_empty() {
                    ui.label("No recent files yet.");
                }
            });
        });

        for t in todo {
            match t {
                Do::New => self.request(PendingAction::New),
                Do::NewKit(kit) => {
                    self.new_kit = kit;
                    self.request(PendingAction::New);
                }
                Do::OpenFile(p) => self.request(PendingAction::Open(p)),
                Do::OpenFolder => self.request(PendingAction::OpenFolder),
                Do::ForgetFile(p) => {
                    self.ui.recent.retain(|r| *r != p);
                    crate::studio_ui::save_recent(&self.ui);
                }
            }
        }
        true
    }
}
