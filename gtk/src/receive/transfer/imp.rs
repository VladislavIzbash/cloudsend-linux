use adw::subclass::prelude::*;
use gtk::glib::subclass::object::ObjectImpl;
use gtk::glib::subclass::types::ObjectSubclass;
use gtk::prelude::{SnapshotExt, WidgetExt};
use gtk::subclass::box_::BoxImpl;
use gtk::subclass::widget::WidgetImpl;
use gtk::{CompositeTemplate, TemplateChild, gdk, glib, graphene, gsk};
use std::cell::Cell;

#[derive(Debug, Default, CompositeTemplate)]
#[template(resource = "/transfer_item.ui")]
pub struct TransferItem {
    #[template_child]
    pub icon: TemplateChild<gtk::Image>,
    #[template_child]
    pub filename_label: TemplateChild<gtk::Label>,
    #[template_child]
    pub timestamp_label: TemplateChild<gtk::Label>,
    #[template_child]
    pub size_label: TemplateChild<gtk::Label>,
    #[template_child]
    pub cancel_button: TemplateChild<gtk::Button>,
    #[template_child]
    pub status_icon: TemplateChild<gtk::Image>,

    pub file_size: Cell<u64>,
    pub bytes_done: Cell<u64>,
}

#[glib::object_subclass]
impl ObjectSubclass for TransferItem {
    const NAME: &'static str = "TransferItem";
    type Type = super::TransferItem;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TransferItem {
    fn constructed(&self) {
        self.parent_constructed();
    }
}

impl WidgetImpl for TransferItem {
    fn snapshot(&self, snapshot: &gtk::Snapshot) {
        let total = self.file_size.get();
        let done = self.bytes_done.get();
        let progress = if total > 0 {
            done as f32 / total as f32
        } else {
            0.0
        };

        let rect = graphene::Rect::new(
            0.,
            0.,
            self.obj().width() as f32 * progress,
            self.obj().height() as f32,
        );
        let rounded = gsk::RoundedRect::from_rect(rect, 12.);

        snapshot.push_rounded_clip(&rounded);
        snapshot.append_color(&gdk::RGBA::new(0., 0.35, 1., 0.4), &rect);
        snapshot.pop();

        self.parent_snapshot(snapshot);
    }
}

impl BoxImpl for TransferItem {}
