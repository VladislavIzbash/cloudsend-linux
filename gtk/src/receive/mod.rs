mod imp;
mod transfer;

use gtk::glib;

glib::wrapper! {
    pub struct ReceiveScreen(ObjectSubclass<imp::ReceiveScreen>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl ReceiveScreen {
    pub fn new() -> Self {
        glib::Object::builder().build()
    }
}