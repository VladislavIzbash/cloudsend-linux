use gtk::glib::subclass::object::ObjectImpl;
use gtk::glib::subclass::types::ObjectSubclass;
use gtk::glib::types::StaticTypeExt;
use gtk::prelude::{SnapshotExt, WidgetExt};
use gtk::subclass::box_::BoxImpl;
use gtk::subclass::widget::WidgetImpl;
use gtk::{CompositeTemplate, TemplateChild, gdk, gio, glib, graphene, gsk};
use adw::subclass::prelude::*;
use adw::prelude::ObjectExt as _;

#[derive(Debug, Default, CompositeTemplate)]
#[template(resource = "/transfer_item.ui")]
pub struct TransferItem {
    #[template_child]
    icon: TemplateChild<gtk::Image>,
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

        let (content_type, _) = gio::content_type_guess(Some("archlinux.mp3sadqw"), None);
        let icon = gio::content_type_get_icon(&content_type);
        self.icon.set_from_gicon(&icon);
    }
}

impl WidgetImpl for TransferItem {
    fn snapshot(&self, snapshot: &gtk::Snapshot) {
        let progress = 0.75;
        let rect = graphene::Rect::new(0., 0., self.obj().width() as f32 * progress, self.obj().height() as f32);
        let rounded = gsk::RoundedRect::from_rect(rect, 12.);
        
        snapshot.push_rounded_clip(&rounded);
        snapshot.append_color(&gdk::RGBA::new(0., 0.35, 1., 0.4), &rect);
        snapshot.pop();

        self.parent_snapshot(snapshot);
    }
}

impl BoxImpl for TransferItem {}
