use std::cell::Cell;

use adw::prelude::ObjectExt as _;
use adw::subclass::prelude::*;
use cloudsend_shared::setup::{Credentials, SetupParams};
use gtk::glib::{Properties, clone};
use gtk::prelude::{EditableExt, GtkWindowExt, WidgetExt};
use gtk::{CompositeTemplate, TemplateChild, glib};

#[derive(Debug, Default, CompositeTemplate, Properties)]
#[template(resource = "/setup_window.ui")]
#[properties(wrapper_type = super::SetupWindow)]
pub struct SetupWindow {
    #[template_child]
    base_url: TemplateChild<adw::EntryRow>,
    #[template_child]
    device_name: TemplateChild<adw::EntryRow>,
    #[template_child]
    auth_switch: TemplateChild<adw::SwitchRow>,
    #[template_child]
    username: TemplateChild<adw::EntryRow>,
    #[template_child]
    password: TemplateChild<adw::PasswordEntryRow>,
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
    type ParentType = adw::Window;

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
impl AdwWindowImpl for SetupWindow {}

#[gtk::template_callbacks]
impl SetupWindow {
    #[template_callback]
    fn on_exit_clicked(&self) {
        self.obj().close();
    }

    #[template_callback]
    fn on_login_clicked(&self) {
        let params = SetupParams {
            base_url: self.base_url.text().trim().to_string(),
            device_name: self.device_name.text().trim().to_string(),
            auth: self
                .auth_switch
                .property::<bool>("active")
                .then(|| Credentials {
                    username: self.username.text().trim().to_string(),
                    password: self.password.text().to_string(),
                }),
        };

        self.obj().set_form_enabled(false);
        self.error_ind.set_visible(false);
        self.loading_ind.set_visible(true);

        glib::spawn_future_local(clone!(
            #[weak(rename_to=this)]
            self,
            async move {
                let result =
                    cloudsend_shared::spawn_on_runtime(cloudsend_shared::setup::run_setup(params))
                        .await;

                this.loading_ind.set_visible(false);
                this.obj().set_form_enabled(true);

                match result {
                    Ok(()) => {
                        let app = this
                            .obj()
                            .property::<crate::application::CloudsendApplication>("application");
                        app.show_main(None);
                        this.obj().close();
                    }
                    Err(err) => {
                        this.error_ind.set_visible(true);
                        this.error_ind.set_opacity(1.);
                        this.error_ind.set_text(&err.to_string());
                        this.error_ind.set_tooltip_text(Some(&err.to_string()));
                    }
                }

                // notify fields that depend on auth switch to update their state too
                this.auth_switch.notify("active");
            }
        ));
    }
}
