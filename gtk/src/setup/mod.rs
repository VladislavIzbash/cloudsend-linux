mod imp;

use gtk::glib;

glib::wrapper! {
    pub struct SetupDialog(ObjectSubclass<imp::SetupDialog>)
        @extends adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl SetupDialog {
    pub fn new() -> Self {
        glib::Object::new()
    }
}

impl Default for SetupDialog {
    fn default() -> Self {
        Self::new()
    }
}
