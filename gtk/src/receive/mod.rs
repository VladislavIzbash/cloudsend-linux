mod history;
mod imp;
mod transfer;

use cloudsend_shared::history::History;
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

        model.remove_all();
        for record in records.into_iter().take(HISTORY_LIMIT) {
            model.append(&HistoryEntry::new(record));
        }
    }
}
