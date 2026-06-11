mod file_pick;
mod imp;
mod transfer;

use adw::prelude::*;
use cloudsend_shared::Session;
use cloudsend_shared::client::types::devices::DeviceResponse;
use gettextrs::gettext;
use gtk::subclass::prelude::ObjectSubclassIsExt as _;
use gtk::{gio, glib};
use uuid::Uuid;

use self::file_pick::FilePickPage;
use self::transfer::TransferPage;

glib::wrapper! {
    pub struct SendScreen(ObjectSubclass<imp::SendScreen>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl SendScreen {
    pub fn new() -> Self {
        glib::Object::builder().build()
    }

    /// Provides the shared session used to query the user's devices and kicks
    /// off the first load. Called once after the window is built.
    pub fn set_session(&self, session: Session) {
        if self.imp().session.set(session).is_err() {
            return;
        }
        self.load_devices();
    }

    /// Preselects a file to send (e.g. a `--send` invocation), so that choosing
    /// a device skips the file-pick page and goes straight to the transfer.
    pub fn set_preselected_file(&self, file: gio::File) {
        let _ = self.imp().preselected_file.set(file);
    }

    /// (Re)loads the device list, showing a spinner while the request is in
    /// flight and the result — the boxed list, an empty state, or an error —
    /// when it returns. Triggered initially and by the refresh/retry buttons.
    pub fn load_devices(&self) {
        let Some(session) = self.imp().session.get().cloned() else {
            return;
        };

        self.imp().stack.set_visible_child_name("loading");

        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = this)]
            self,
            async move {
                match session.list_devices().await {
                    Ok(devices) => this.show_devices(devices),
                    Err(err) => this.show_error(&err.to_string()),
                }
            }
        ));
    }

    /// Replaces the rows in the boxed list with `devices`, falling back to the
    /// empty state when none are registered.
    fn show_devices(&self, devices: Vec<DeviceResponse>) {
        let imp = self.imp();
        while let Some(child) = imp.device_list.first_child() {
            imp.device_list.remove(&child);
        }

        if devices.is_empty() {
            imp.stack.set_visible_child_name("empty");
            return;
        }

        for device in devices {
            let row = device_row(&device);
            let uuid = device.uuid;
            let name = device.name.clone();
            row.connect_activated(glib::clone!(
                #[weak(rename_to = this)]
                self,
                move |_| this.select_device(uuid, &name)
            ));
            imp.device_list.append(&row);
        }
        imp.stack.set_visible_child_name("list");
    }

    /// Activating a device slides in the file-pick page for it, the second step
    /// of the send flow.
    fn select_device(&self, device_uuid: Uuid, device_name: &str) {
        // When a file was preselected (`--send`), there's nothing to pick — jump
        // straight to the transfer.
        if let Some(file) = self.imp().preselected_file.get().cloned() {
            self.start_transfer(device_uuid, device_name, file);
            return;
        }

        let page = FilePickPage::new(device_name);
        let device_name = device_name.to_owned();
        page.connect_file_chosen(glib::clone!(
            #[weak(rename_to = this)]
            self,
            move |file| this.start_transfer(device_uuid, &device_name, file)
        ));
        self.imp().nav_view.push(&page);
    }

    /// Picking a file slides in the transfer page and starts the upload, the
    /// final step of the send flow.
    fn start_transfer(&self, target_uuid: Uuid, device_name: &str, file: gio::File) {
        let Some(session) = self.imp().session.get().cloned() else {
            return;
        };
        let page = TransferPage::new();
        self.imp().nav_view.push(&page);
        page.begin(session, target_uuid, device_name, file);
    }

    /// Shows the error state with `message` as its description.
    fn show_error(&self, message: &str) {
        let imp = self.imp();
        imp.error_page.set_description(Some(message));
        imp.stack.set_visible_child_name("error");
    }
}

/// Builds a boxed-list row for `device`: its name, with an online/offline
/// subtitle that is painted green (the `success` style) while online and left
/// in the default muted style while offline.
fn device_row(device: &DeviceResponse) -> adw::ActionRow {
    let row = adw::ActionRow::builder()
        .title(glib::markup_escape_text(&device.name))
        .subtitle(if device.available {
            gettext("Online")
        } else {
            gettext("Offline")
        })
        .activatable(true)
        .build();

    // AdwActionRow doesn't expose its subtitle label, so reach it to style just
    // the status text rather than the whole row.
    if device.available
        && let Some(label) = subtitle_label(row.upcast_ref())
    {
        label.add_css_class("success");
    }

    row.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic"));
    row
}

/// Finds the `.subtitle` label inside an `AdwActionRow` by walking its widget
/// tree, returning `None` if the row has no subtitle.
fn subtitle_label(widget: &gtk::Widget) -> Option<gtk::Label> {
    let mut child = widget.first_child();
    while let Some(w) = child {
        if let Some(label) = w.downcast_ref::<gtk::Label>()
            && label.has_css_class("subtitle")
        {
            return Some(label.clone());
        }
        if let Some(found) = subtitle_label(&w) {
            return Some(found);
        }
        child = w.next_sibling();
    }
    None
}
