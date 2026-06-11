mod history;
mod imp;
mod transfer;

use cloudsend_shared::history::History;
use cloudsend_shared::session::ConnectionState;
use gettextrs::gettext;
use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::ObjectSubclassIsExt as _;

use self::history::HistoryEntry;
pub use transfer::{TransferItem, TransferKind};

/// The most recent transfers to keep in view at once.
const HISTORY_LIMIT: usize = 200;

glib::wrapper! {
    pub struct ReceiveScreen(ObjectSubclass<imp::ReceiveScreen>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl ReceiveScreen {
    pub fn new() -> Self {
        glib::Object::builder().build()
    }

    /// Shows `item` as the current active transfer, replacing any previous one.
    /// Only a single transfer is active at a time for now.
    pub fn set_active_transfer(&self, item: &TransferItem) {
        let imp = self.imp();
        while let Some(child) = imp.active_list.first_child() {
            imp.active_list.remove(&child);
        }
        imp.active_list.append(item);
        imp.active_label.set_visible(true);
        imp.active_list.set_visible(true);
    }

    /// Clears the active transfer once it finishes or is cancelled, hiding the
    /// "Active" section.
    pub fn clear_active_transfer(&self) {
        let imp = self.imp();
        while let Some(child) = imp.active_list.first_child() {
            imp.active_list.remove(&child);
        }
        imp.active_label.set_visible(false);
        imp.active_list.set_visible(false);
    }

    /// Reflects the background listen connection's state in the banner: hidden
    /// while connected, otherwise revealed with a message and a background
    /// colour matching the severity of the state.
    pub fn set_connection_state(&self, state: ConnectionState) {
        let banner = &self.imp().banner;
        let (class, title) = match state {
            ConnectionState::Connected => {
                banner.set_revealed(false);
                return;
            }
            ConnectionState::Connecting => ("connecting", &gettext("Connecting…")),
            ConnectionState::Reconnecting => ("reconnecting", &gettext("Reconnecting…")),
            ConnectionState::Disconnected => (
                "disconnected",
                &gettext("Disconnected. Trying to reconnect…"),
            ),
        };

        // The status class drives the banner's background colour (defined in
        // style.css); replacing the whole list keeps only this one active.
        banner.set_css_classes(&[class]);
        banner.set_title(title);
        banner.set_revealed(true);
    }

    /// Reloads the "Recent" list from the persisted history, showing the most
    /// recent transfers first. Called at startup and after each transfer ends.
    pub fn reload_history(&self) {
        let Some(model) = self.imp().history_model.get() else {
            return;
        };

        let records = match History::list() {
            Ok(records) => records,
            Err(err) => {
                eprintln!("failed to load transfer history: {err}");
                return;
            }
        };

        self.imp().history_box.set_visible(!records.is_empty());
        model.remove_all();
        for record in records.into_iter().take(HISTORY_LIMIT) {
            model.append(&HistoryEntry::new(record));
        }
    }
}
