use std::cell::Cell;

use adw::subclass::prelude::*;
use gtk::{glib, CompositeTemplate, TemplateChild};

#[derive(Debug, Default, CompositeTemplate)]
#[template(resource = "/ru/vizbash/cloudsend/window.ui")]
pub struct Window {
    #[template_child]
    pub count_label: TemplateChild<gtk::Label>,
    count: Cell<i32>,
}

#[glib::object_subclass]
impl ObjectSubclass for Window {
    const NAME: &'static str = "CloudsendWindow";
    type Type = super::Window;
    type ParentType = adw::ApplicationWindow;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.bind_template_callbacks();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for Window {}
impl WidgetImpl for Window {}
impl WindowImpl for Window {}
impl ApplicationWindowImpl for Window {}
impl AdwApplicationWindowImpl for Window {}

#[gtk::template_callbacks]
impl Window {
    #[template_callback]
    fn on_increment(&self) {
        let new_val = self.count.get() + 1;
        self.count.set(new_val);
        self.count_label.set_text(&new_val.to_string());
    }

    #[template_callback]
    fn on_decrement(&self) {
        let new_val = self.count.get() - 1;
        self.count.set(new_val);
        self.count_label.set_text(&new_val.to_string());
    }
}
