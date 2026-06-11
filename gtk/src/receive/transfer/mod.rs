mod imp;

use gtk::prelude::*;
use gtk::subclass::prelude::ObjectSubclassIsExt as _;
use gtk::{gio, glib};

glib::wrapper! {
    pub struct TransferItem(ObjectSubclass<imp::TransferItem>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

/// Whether a [`TransferItem`] is shown for a transfer in progress or for a
/// finished one in the history list.
pub enum TransferKind {
    /// In progress: shows a working cancel button and a progress overlay.
    Active,
    /// Finished: shows a success/error status icon in place of the cancel
    /// button and no progress overlay.
    Completed { success: bool },
}

impl TransferItem {
    pub fn new(kind: TransferKind) -> Self {
        let item: Self = glib::Object::builder().build();
        if let TransferKind::Completed { success } = kind {
            let imp = item.imp();
            imp.cancel_button.set_visible(false);
            imp.size_label.set_visible(false);

            if success {
                imp.status_icon
                    .set_icon_name(Some("document-open-symbolic"));
            } else {
                imp.status_icon
                    .set_icon_name(Some("mail-mark-junk-symbolic"));
                imp.status_icon.add_css_class("error");
            }
            imp.status_icon.set_visible(true);
        }
        item
    }

    /// Sets the displayed file name and derives a matching type icon from it.
    pub fn set_filename(&self, filename: &str) {
        let imp = self.imp();
        imp.filename_label.set_label(filename);

        let (content_type, _) = gio::content_type_guess(Some(filename), None);
        let icon = gio::content_type_get_icon(&content_type);
        imp.icon.set_from_gicon(&icon);
    }

    /// Shows `unix_secs` (seconds since the Unix epoch) as a caption under the
    /// file name, rendered in the current locale's regional date/time format.
    pub fn set_timestamp(&self, unix_secs: u64) {
        let imp = self.imp();
        let text = glib::DateTime::from_unix_local(unix_secs as i64)
            .and_then(|dt| dt.format("%d %b %R"))
            .map(|text| text.to_string())
            .unwrap_or_default();
        imp.timestamp_label.set_label(&text);
        imp.timestamp_label.set_visible(true);
    }

    /// Sets the total file size, both as the displayed label and as the
    /// denominator of the progress bar drawn behind the row.
    pub fn set_file_size(&self, size: u64) {
        let imp = self.imp();
        imp.file_size.set(size);
        imp.size_label
            .set_label(&cloudsend_shared::format_size(size));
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
