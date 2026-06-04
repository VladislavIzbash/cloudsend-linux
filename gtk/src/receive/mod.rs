mod imp;
mod transfer;

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::ObjectSubclassIsExt as _;

pub use transfer::TransferItem;

glib::wrapper! {
    pub struct ReceiveScreen(ObjectSubclass<imp::ReceiveScreen>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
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
}
