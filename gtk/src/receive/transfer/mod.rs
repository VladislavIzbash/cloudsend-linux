mod imp;

use gtk::glib;

glib::wrapper! {
    pub struct TransferItem(ObjectSubclass<imp::TransferItem>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl TransferItem {
    pub fn new() -> Self {
        glib::Object::builder().build()
    }
}