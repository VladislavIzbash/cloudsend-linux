use std::cell::{Cell, OnceCell, RefCell};

use adw::subclass::prelude::*;
use cloudsend_shared::session::UploadReceiver;
use gtk::prelude::*;
use gtk::{CompositeTemplate, TemplateChild, glib};

use super::TransferParams;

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
    pub cancel_button: TemplateChild<gtk::Button>,
    #[template_child]
    pub success_page: TemplateChild<adw::StatusPage>,
    #[template_child]
    pub error_page: TemplateChild<adw::StatusPage>,
    #[template_child]
    pub retry_button: TemplateChild<gtk::Button>,
    #[template_child]
    pub done_button: TemplateChild<gtk::Button>,

    // Drives the indeterminate progress bar while waiting for acceptance.
    pub pulse_source: RefCell<Option<glib::SourceId>>,
    pub file_size: Cell<u64>,
    // The active progress stream; closing it cancels the transfer.
    pub receiver: RefCell<Option<UploadReceiver>>,
    // The inputs of the current transfer, kept so it can be retried.
    pub params: OnceCell<TransferParams>,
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

impl ObjectImpl for TransferPage {
    fn constructed(&self) {
        self.parent_constructed();

        let obj = self.obj();
        self.cancel_button.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.cancel_and_back()
        ));
        self.retry_button.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.start_upload()
        ));
        self.done_button.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.return_to_devices()
        ));

        // Leaving the screen (navigating back or closing the window) cancels an
        // in-flight transfer.
        obj.connect_unrealize(|obj| obj.cancel());
    }
}

impl WidgetImpl for TransferPage {}
impl NavigationPageImpl for TransferPage {}
