//! Settings › Account › Profiles: every local profile, with what adds, renames, switches to
//! and deletes one (see `crate::profiles`).

use egui::Ui;

use crate::profiles::Profile;
use crate::theme::icon;

use super::pages::{divider, setting_row, settings_section};
use super::widgets::{self, pill};
use super::{App, Dialog};

/// What `p` is called: the first one has a name of the app's until it's given its own.
pub(super) fn label(p: &Profile) -> &str {
    if p.name.is_empty() { crate::tr!("settings-profile-first") } else { &p.name }
}

pub(super) fn settings(app: &mut App, ui: &mut Ui) {
    let (mut switch, mut dialog) = (None, None);
    settings_section(ui, crate::tr!("settings-profiles"), None, Some(crate::tr!("settings-profiles-note")), |ui| {
        for p in app.profiles.list() {
            let running = app.profiles.is_running(&p.id);
            // By its id, as two can have the same name.
            ui.push_id(&p.id, |ui| {
                setting_row(ui, label(p), running.then(|| crate::tr!("settings-profile-in-use")), |ui| {
                    let more = widgets::icon_button(ui, icon::ELLIPSIS_VERTICAL, 18.0, crate::tr!("ui-more-options"), false);
                    widgets::menu_popup(&more).show(|ui| {
                        widgets::menu_body(ui, 170.0);
                        if widgets::menu_action(ui, Some(icon::SETTINGS), crate::tr!("settings-profile-rename")) {
                            dialog = Some(Dialog::NameProfile { id: Some(p.id.clone()), name: label(p).to_owned() });
                        }
                        if app.profiles.can_delete(&p.id) && widgets::menu_action(ui, Some(icon::TRASH_2), crate::tr!("ui-delete")) {
                            dialog = Some(Dialog::ConfirmDeleteProfile(p.clone()));
                        }
                    });
                    if !running && pill(ui, crate::tr!("settings-profile-switch"), None, false).clicked() {
                        switch = Some(p.id.clone());
                    }
                });
            });
            divider(ui);
        }
        setting_row(ui, crate::tr!("settings-profile-new"), Some(crate::tr!("settings-profile-new-desc")), |ui| {
            if pill(ui, crate::tr!("settings-profile-add"), None, false).clicked() {
                dialog = Some(Dialog::NameProfile { id: None, name: String::new() });
            }
        });
    });
    if dialog.is_some() {
        app.dialog = dialog;
    }
    if let Some(id) = switch {
        let saved = app.profiles.open_next(&id);
        if app.profile_saved(saved) {
            app.restart(ui.ctx());
        }
    }
}

impl App {
    /// Name the profile `id`, or a new one.
    pub(super) fn name_profile(&mut self, id: Option<&str>, name: &str) {
        let saved = match id {
            Some(id) => self.profiles.rename(id, name),
            None => self.profiles.add(name),
        };
        self.profile_saved(saved);
    }

    pub(super) fn delete_profile(&mut self, id: &str) {
        let saved = self.profiles.delete(id);
        if self.profile_saved(saved) {
            let profiles = self.profiles.clone();
            std::thread::spawn(move || profiles.erase_deleted());
        }
    }

    /// Whether a change to the profiles was saved, saying so if it wasn't.
    fn profile_saved(&mut self, saved: std::io::Result<()>) -> bool {
        if let Err(e) = &saved {
            log::warn!("couldn't save the profiles: {e}");
            self.toast(crate::tr!("status-profiles-not-saved", error = e.to_string()));
        }
        saved.is_ok()
    }
}
