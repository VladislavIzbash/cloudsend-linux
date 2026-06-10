use std::cell::OnceCell;

use adw::prelude::*;
use adw::subclass::prelude::*;
use cloudsend_shared::Session;
use gtk::{CompositeTemplate, TemplateChild, gio, glib};

#[derive(Default, CompositeTemplate)]
#[template(resource = "/send_screen.ui")]
pub struct SendScreen {
    #[template_child]
    pub nav_view: TemplateChild<adw::NavigationView>,
    #[template_child]
    pub stack: TemplateChild<gtk::Stack>,
    #[template_child]
    pub device_list: TemplateChild<gtk::ListBox>,
    #[template_child]
    pub error_page: TemplateChild<adw::StatusPage>,
    #[template_child]
    pub refresh_button: TemplateChild<gtk::Button>,
    #[template_child]
    pub retry_button: TemplateChild<gtk::Button>,

    // The shared session used to query the user's devices, set once after the
    // window is built. Not `Debug`, so this struct can't derive it.
    pub session: OnceCell<Session>,

    // A file preselected before any device is chosen (e.g. a `--send`
    // invocation); when present, picking a device skips the file-pick page and
    // goes straight to the transfer.
    pub preselected_file: OnceCell<gio::File>,
}

#[glib::object_subclass]
impl ObjectSubclass for SendScreen {
    const NAME: &'static str = "SendScreen";
    type Type = super::SendScreen;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for SendScreen {
    fn constructed(&self) {
        self.parent_constructed();

        // Both the header refresh button and the error page's retry button
        // re-run the same load.
        let reload = glib::clone!(
            #[weak(rename_to = obj)]
            self.obj(),
            move |_: &gtk::Button| obj.load_devices()
        );
        self.refresh_button.connect_clicked(reload.clone());
        self.retry_button.connect_clicked(reload);
    }
}

impl WidgetImpl for SendScreen {}
impl BinImpl for SendScreen {}
