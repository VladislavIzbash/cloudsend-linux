use std::cell::OnceCell;

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{CompositeTemplate, TemplateChild, gio, glib};

use crate::receive::history::HistoryEntry;
use crate::receive::transfer::{TransferItem, TransferKind};

#[derive(Debug, Default, CompositeTemplate)]
#[template(resource = "/receive_screen.ui")]
pub struct ReceiveScreen {
    #[template_child]
    pub active_label: TemplateChild<gtk::Label>,
    #[template_child]
    pub active_list: TemplateChild<gtk::ListBox>,
    #[template_child]
    pub history_list: TemplateChild<gtk::ListView>,

    // The backing model for `history_list`, built in `constructed` and refilled
    // by `ReceiveScreen::reload_history`.
    pub history_model: OnceCell<gio::ListStore>,
}

#[glib::object_subclass]
impl ObjectSubclass for ReceiveScreen {
    const NAME: &'static str = "ReceiveScreen";
    type Type = super::ReceiveScreen;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        TransferItem::ensure_type();

        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for ReceiveScreen {
    fn constructed(&self) {
        self.parent_constructed();

        let model = gio::ListStore::new::<HistoryEntry>();

        // Each row reuses the `TransferItem` widget in its completed form.
        let factory = gtk::SignalListItemFactory::new();
        factory.connect_bind(|_, list_item| {
            let list_item = list_item
                .downcast_ref::<gtk::ListItem>()
                .expect("list item");
            let entry = list_item
                .item()
                .and_downcast::<HistoryEntry>()
                .expect("history entry");

            let item = TransferItem::new(TransferKind::Completed {
                success: entry.is_success(),
            });
            item.set_filename(&entry.filename());
            item.set_file_size(entry.size());
            list_item.set_child(Some(&item));
        });

        self.history_list.set_factory(Some(&factory));
        self.history_list
            .set_model(Some(&gtk::NoSelection::new(Some(model.clone()))));
        let _ = self.history_model.set(model);
    }
}

impl WidgetImpl for ReceiveScreen {}
impl BinImpl for ReceiveScreen {}
