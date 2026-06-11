use std::path::PathBuf;

use adw::prelude::*;
use cloudsend_shared::settings::Settings;
use gettextrs::gettext;
use gtk::{gio, glib};

/// Opens the preferences dialog, presented over `parent`. Each control reads the
/// current [`Settings`] and writes the change straight back to disk.
pub(crate) fn show(parent: &impl IsA<gtk::Widget>) {
    let settings = Settings::load();

    // Download directory: editable by hand (committed with the apply button /
    // Enter) or chosen through the folder picker.
    let dir_row = adw::EntryRow::builder()
        .title(gettext("Download Directory"))
        .text(settings.download_dir.to_string_lossy())
        .show_apply_button(true)
        .build();
    dir_row.connect_apply(|row| {
        update_settings(|s| s.download_dir = PathBuf::from(row.text().as_str()));
    });

    let pick = gtk::Button::builder()
        .icon_name("folder-open-symbolic")
        .valign(gtk::Align::Center)
        .css_classes(["flat"])
        .tooltip_text(gettext("Choose a folder"))
        .build();
    pick.connect_clicked(glib::clone!(
        #[weak]
        dir_row,
        move |button| {
            let parent = button.root().and_downcast::<gtk::Window>();
            gtk::FileDialog::builder()
                .title(gettext("Select Download Directory"))
                .build()
                .select_folder(
                    parent.as_ref(),
                    gio::Cancellable::NONE,
                    glib::clone!(
                        #[weak]
                        dir_row,
                        move |result| {
                            if let Ok(Some(path)) = result.map(|folder| folder.path()) {
                                dir_row.set_text(&path.to_string_lossy());
                                update_settings(|s| s.download_dir = path);
                            }
                        }
                    ),
                );
        }
    ));
    dir_row.add_suffix(&pick);

    let auto_accept_row = adw::SwitchRow::builder()
        .title(gettext("Auto-Accept Transfers"))
        .subtitle(gettext("Accept incoming files without asking"))
        .active(settings.auto_accept)
        .build();
    auto_accept_row.connect_active_notify(|row| {
        update_settings(|s| s.auto_accept = row.is_active());
    });

    let group = adw::PreferencesGroup::new();
    group.add(&dir_row);
    group.add(&auto_accept_row);

    let page = adw::PreferencesPage::new();
    page.add(&group);

    let dialog = adw::PreferencesDialog::new();
    dialog.add(&page);
    dialog.present(Some(parent));
}

/// Loads the settings, applies `edit`, and writes them back, logging on failure.
fn update_settings(edit: impl FnOnce(&mut Settings)) {
    let mut settings = Settings::load();
    edit(&mut settings);
    if let Err(err) = settings.save() {
        eprintln!("failed to save settings: {err}");
    }
}
