use gtk::glib::subclass::object::ObjectImpl;
use gtk::glib::subclass::types::ObjectSubclass;
use gtk::glib::types::StaticTypeExt;
use gtk::subclass::box_::BoxImpl;
use gtk::subclass::widget::WidgetImpl;
use gtk::{glib, CompositeTemplate, TemplateChild};
use adw::subclass::prelude::*;
use adw::prelude::ObjectExt as _;

use crate::receive::transfer::TransferItem;

#[derive(Debug, Default, CompositeTemplate)]
#[template(resource = "/receive_screen.ui")]
pub struct ReceiveScreen {
    #[template_child]
    pub active_label: TemplateChild<gtk::Label>,
    #[template_child]
    pub active_list: TemplateChild<gtk::ListBox>,
}

#[glib::object_subclass]
impl ObjectSubclass for ReceiveScreen {
    const NAME: &'static str = "ReceiveScreen";
    type Type = super::ReceiveScreen;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        TransferItem::ensure_type();

        klass.bind_template();
        // klass.bind_template_callbacks();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for ReceiveScreen {}
impl WidgetImpl for ReceiveScreen {}
impl BoxImpl for ReceiveScreen {}
