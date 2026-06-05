use std::path::PathBuf;

use cloudsend_shared::history::{TransferRecord, TransferStatus};
use gtk::glib;
use gtk::subclass::prelude::ObjectSubclassIsExt as _;

mod imp {
    use std::cell::OnceCell;

    use cloudsend_shared::history::TransferRecord;
    use gtk::glib;
    use gtk::subclass::prelude::*;

    #[derive(Default)]
    pub struct HistoryEntry {
        // Set once in `HistoryEntry::new` and never mutated afterwards.
        pub record: OnceCell<TransferRecord>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for HistoryEntry {
        const NAME: &'static str = "HistoryEntry";
        type Type = super::HistoryEntry;
    }

    impl ObjectImpl for HistoryEntry {}
}

glib::wrapper! {
    /// A single past transfer, wrapped as a `GObject` so it can live in the
    /// `GtkListView`'s model.
    pub struct HistoryEntry(ObjectSubclass<imp::HistoryEntry>);
}

impl HistoryEntry {
    pub fn new(record: TransferRecord) -> Self {
        let entry: Self = glib::Object::builder().build();
        let _ = entry.imp().record.set(record);
        entry
    }

    fn record(&self) -> &TransferRecord {
        self.imp().record.get().expect("record set in `new`")
    }

    pub fn filename(&self) -> String {
        self.record().filename.clone()
    }

    pub fn size(&self) -> u64 {
        self.record().size
    }

    pub fn completed_at(&self) -> u64 {
        self.record().completed_at
    }

    pub fn path(&self) -> PathBuf {
        self.record().path.clone()
    }

    pub fn is_success(&self) -> bool {
        matches!(self.record().status, TransferStatus::Success)
    }
}
