use std::cell::OnceCell;

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{CompositeTemplate, TemplateChild, glib};
use uuid::Uuid;

#[derive(Default, CompositeTemplate)]
#[template(resource = "/file_pick_page.ui")]
pub struct FilePickPage {
    #[template_child]
    pub drop_area: TemplateChild<adw::StatusPage>,
    #[template_child]
    pub choose_button: TemplateChild<gtk::Button>,

    // The device the picked file will be sent to, set once at construction.
    pub device_uuid: OnceCell<Uuid>,
}

#[glib::object_subclass]
impl ObjectSubclass for FilePickPage {
    const NAME: &'static str = "FilePickPage";
    type Type = super::FilePickPage;
    type ParentType = adw::NavigationPage;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for FilePickPage {
    fn constructed(&self) {
        self.parent_constructed();

        let obj = self.obj();
        self.choose_button.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.open_file_dialog()
        ));

        obj.setup_drop_target();
    }
}

impl WidgetImpl for FilePickPage {}
impl NavigationPageImpl for FilePickPage {}
