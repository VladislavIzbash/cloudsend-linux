use std::cell::Cell;
use std::time::Duration;

use adw::subclass::prelude::*;
use adw::prelude::ObjectExt as _;
use gtk::glib::Properties;
use gtk::prelude::{EditableExt, GtkWindowExt, WidgetExt};
use gtk::{glib, CompositeTemplate, TemplateChild};

#[derive(Debug, Default, CompositeTemplate, Properties)]
#[template(resource = "/setup_window.ui")]
#[properties(wrapper_type = super::SetupWindow)]
pub struct SetupWindow {
    #[template_child]
    device_name: TemplateChild<adw::EntryRow>,
    #[template_child]
    error_ind: TemplateChild<gtk::Label>,
    #[template_child]
    loading_ind: TemplateChild<gtk::Box>,
    #[property(get, set)]
    form_enabled: Cell<bool>,
}

#[glib::object_subclass]
impl ObjectSubclass for SetupWindow {
    const NAME: &'static str = "SetupWindow";
    type Type = super::SetupWindow;
    type ParentType = adw::ApplicationWindow;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.bind_template_callbacks();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for SetupWindow {
    fn constructed(&self) {
        self.parent_constructed();
        self.device_name.set_text(&glib::host_name());
    }
}
impl WidgetImpl for SetupWindow {}
impl WindowImpl for SetupWindow {}
impl ApplicationWindowImpl for SetupWindow {}
impl AdwApplicationWindowImpl for SetupWindow {}

#[gtk::template_callbacks]
impl SetupWindow {
    #[template_callback]
    fn on_exit_clicked(&self) {
        self.obj().close();
    }

    #[template_callback]
    fn on_login_clicked(&self) {
        self.obj().set_form_enabled(false);
        self.error_ind.set_visible(false);
        self.loading_ind.set_visible(true);

        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to=this)] self,
            async move {
                glib::timeout_future(Duration::from_millis(3000)).await;
                this.error_ind.set_visible(true);
                this.error_ind.set_opacity(1.);
                this.error_ind.set_text("Error");
                this.loading_ind.set_visible(false);
                this.obj().set_form_enabled(true);
            }
        ));
    }
}
