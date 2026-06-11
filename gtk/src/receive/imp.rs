use std::cell::OnceCell;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::{CompositeTemplate, TemplateChild, gio, glib};

use crate::receive::history::HistoryEntry;
use crate::receive::transfer::{TransferItem, TransferKind};

#[derive(Debug, Default, CompositeTemplate)]
#[template(resource = "/receive_screen.ui")]
pub struct ReceiveScreen {
    #[template_child]
    pub banner: TemplateChild<adw::Banner>,
    #[template_child]
    pub active_label: TemplateChild<gtk::Label>,
    #[template_child]
    pub active_list: TemplateChild<gtk::ListBox>,
    #[template_child]
    pub history_list: TemplateChild<gtk::ListView>,
    #[template_child]
    pub history_box: TemplateChild<gtk::ListBox>,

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
            item.set_timestamp(entry.completed_at());
            list_item.set_child(Some(&item));
        });

        self.history_list.set_factory(Some(&factory));
        self.history_list
            .set_model(Some(&gtk::NoSelection::new(Some(model.clone()))));

        // Open the activated row's file in its associated app via the OpenURI
        // portal (the native GNOME way), using the path recorded in the history.
        self.history_list.connect_activate(|list_view, position| {
            let Some(entry) = list_view
                .model()
                .and_then(|model| model.item(position))
                .and_downcast::<HistoryEntry>()
            else {
                return;
            };

            let path = entry.path();
            let parent = list_view.root().and_downcast::<gtk::Window>();
            let file = gio::File::for_path(&path);

            if !file.query_exists(gio::Cancellable::NONE) {
                show_error_dialog(
                    parent.as_ref(),
                    &gettext("Could not open file"),
                    &gettext("%path no longer exists.").replace("%path", &path.to_string_lossy()),
                );
                return;
            }

            // Launch the file's default ("preferred") app directly, rather than
            // the portal chooser a FileLauncher would pop up.
            let context = list_view.display().app_launch_context();
            if let Err(err) = gio::AppInfo::launch_default_for_uri(&file.uri(), Some(&context)) {
                show_error_dialog(
                    parent.as_ref(),
                    &gettext("Could not open file"),
                    &err.to_string(),
                );
            }
        });

        let _ = self.history_model.set(model);
    }
}

impl WidgetImpl for ReceiveScreen {}
impl BinImpl for ReceiveScreen {}

/// Shows a simple error dialog parented to `parent`.
fn show_error_dialog(parent: Option<&gtk::Window>, heading: &str, body: &str) {
    let dialog = adw::AlertDialog::new(Some(heading), Some(body));
    dialog.add_response("ok", &gettext("OK"));
    dialog.present(parent);
}
