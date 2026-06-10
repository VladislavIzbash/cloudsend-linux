use std::cell::RefCell;

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{CompositeTemplate, TemplateChild, gio, glib};

pub type DynamicCallback<T> = RefCell<Option<Box<dyn Fn(T)>>>;

#[derive(Default, CompositeTemplate)]
#[template(resource = "/file_pick_page.ui")]
pub struct FilePickPage {
    #[template_child]
    pub drop_area: TemplateChild<adw::StatusPage>,
    #[template_child]
    pub choose_button: TemplateChild<gtk::Button>,

    // Invoked with the file the user picked, by drop or by the chooser.
    pub on_file_chosen: DynamicCallback<gio::File>,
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
