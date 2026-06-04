mod imp;

use gtk::prelude::*;
use gtk::subclass::prelude::ObjectSubclassIsExt as _;
use gtk::{gio, glib};

glib::wrapper! {
    pub struct TransferItem(ObjectSubclass<imp::TransferItem>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl TransferItem {
    pub fn new() -> Self {
        glib::Object::builder().build()
    }

    /// Sets the displayed file name and derives a matching type icon from it.
    pub fn set_filename(&self, filename: &str) {
        let imp = self.imp();
        imp.filename_label.set_label(filename);

        let (content_type, _) = gio::content_type_guess(Some(filename), None);
        let icon = gio::content_type_get_icon(&content_type);
        imp.icon.set_from_gicon(&icon);
    }

    /// Sets the total file size, both as the displayed label and as the
    /// denominator of the progress bar drawn behind the row.
    pub fn set_file_size(&self, size: u64) {
        let imp = self.imp();
        imp.file_size.set(size);
        imp.size_label.set_label(&crate::format_size(size));
        self.queue_draw();
    }

    /// Updates the number of bytes downloaded so far and redraws the progress bar.
    pub fn set_progress(&self, bytes_done: u64) {
        self.imp().bytes_done.set(bytes_done);
        self.queue_draw();
    }

    /// Invokes `f` when the cancel button is clicked.
    pub fn connect_cancel<F: Fn() + 'static>(&self, f: F) {
        self.imp().cancel_button.connect_clicked(move |_| f());
    }
}
