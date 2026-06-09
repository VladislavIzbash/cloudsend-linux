use std::cell::{Cell, RefCell};

use adw::subclass::prelude::*;
use gtk::{CompositeTemplate, TemplateChild, glib};

#[derive(Default, CompositeTemplate)]
#[template(resource = "/transfer_page.ui")]
pub struct TransferPage {
    #[template_child]
    pub stack: TemplateChild<gtk::Stack>,
    #[template_child]
    pub title_label: TemplateChild<gtk::Label>,
    #[template_child]
    pub progress_bar: TemplateChild<gtk::ProgressBar>,
    #[template_child]
    pub bytes_label: TemplateChild<gtk::Label>,
    #[template_child]
    pub speed_label: TemplateChild<gtk::Label>,
    #[template_child]
    pub result_page: TemplateChild<adw::StatusPage>,

    // Drives the indeterminate progress bar while waiting for acceptance.
    pub pulse_source: RefCell<Option<glib::SourceId>>,
    pub file_size: Cell<u64>,
}

#[glib::object_subclass]
impl ObjectSubclass for TransferPage {
    const NAME: &'static str = "TransferPage";
    type Type = super::TransferPage;
    type ParentType = adw::NavigationPage;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TransferPage {}
impl WidgetImpl for TransferPage {}
impl NavigationPageImpl for TransferPage {}
