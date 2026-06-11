mod imp;

use std::path::PathBuf;
use std::time::Duration;

use adw::prelude::*;
use cloudsend_shared::Session;
use cloudsend_shared::session::UploadProgress;
use gettextrs::gettext;
use gtk::subclass::prelude::ObjectSubclassIsExt as _;
use gtk::{gio, glib};
use uuid::Uuid;

/// Everything needed to (re)start a transfer, kept so the error state can retry.
pub struct TransferParams {
    session: Session,
    target_uuid: Uuid,
    device_name: String,
    path: PathBuf,
    filename: String,
    file_size: u64,
}

glib::wrapper! {
    pub struct TransferPage(ObjectSubclass<imp::TransferPage>)
        @extends adw::NavigationPage, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TransferPage {
    pub fn new() -> Self {
        glib::Object::builder().build()
    }

    /// Starts sending `file` to `device_name` (`target_uuid`) using `session`.
    /// Resolves the file, sets up the screen, and kicks off the upload.
    pub fn begin(&self, session: Session, target_uuid: Uuid, device_name: &str, file: gio::File) {
        let imp = self.imp();

        let Some(path) = file.path() else {
            self.show_error(&gettext("That file can't be sent — it has no local path."));
            return;
        };
        let filename = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "file".to_owned());
        let file_size = match std::fs::metadata(&path) {
            Ok(meta) => meta.len(),
            Err(err) => {
                self.show_error(
                    &gettext("Could not read the file: %err").replace("%err", &err.to_string()),
                );
                return;
            }
        };

        self.set_title(&filename);
        imp.title_label.set_markup(
            &gettext("Sending <b>%filename</b> to <b>%device_name</b>")
                .replace("%filename", &glib::markup_escape_text(&filename))
                .replace("%device_name", &glib::markup_escape_text(device_name)),
        );

        let _ = imp.params.set(TransferParams {
            session,
            target_uuid,
            device_name: device_name.to_owned(),
            path,
            filename,
            file_size,
        });
        self.start_upload();
    }

    /// Runs (or re-runs, on retry) the transfer described by the stored params,
    /// from the indeterminate "waiting" state through to a result.
    fn start_upload(&self) {
        let imp = self.imp();
        let Some(params) = imp.params.get() else {
            return;
        };
        imp.file_size.set(params.file_size);

        imp.bytes_label.set_label(
            &gettext("Waiting for %device_name to accept…")
                .replace("%device_name", &params.device_name),
        );
        imp.speed_label.set_label("");
        imp.progress_bar.set_fraction(0.0);
        imp.stack.set_visible_child_name("progress");
        self.start_pulse();

        let receiver = params.session.send_file(
            params.target_uuid,
            params.path.clone(),
            params.filename.clone(),
            params.file_size,
        );
        imp.receiver.replace(Some(receiver.clone()));

        let filename = params.filename.clone();
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = this)]
            self,
            async move {
                loop {
                    match receiver.recv().await {
                        Ok(Ok(UploadProgress::Accepted)) => this.on_accepted(),
                        Ok(Ok(UploadProgress::Advanced { sent, speed })) => {
                            this.update_progress(sent, speed)
                        }
                        Ok(Ok(UploadProgress::Finished)) => {
                            this.show_success(&filename);
                            break;
                        }
                        Ok(Err(err)) => {
                            this.show_error(&err.to_string());
                            break;
                        }
                        // Channel closed (e.g. cancelled) without a terminal message.
                        Err(_) => break,
                    }
                }
            }
        ));
    }

    /// Cancels the in-flight transfer by closing its stream, if one is running.
    /// Safe to call repeatedly (e.g. from both the button and `unrealize`).
    fn cancel(&self) {
        if let Some(receiver) = self.imp().receiver.take() {
            receiver.close();
        }
    }

    /// Cancels and returns to the previous (file-pick) screen.
    fn cancel_and_back(&self) {
        self.cancel();
        if let Some(nav) = self.nav_view() {
            nav.pop();
        }
    }

    /// Returns to the device-selection screen at the root of the flow.
    fn return_to_devices(&self) {
        if let Some(nav) = self.nav_view() {
            nav.pop_to_tag("device-select");
        }
    }

    fn nav_view(&self) -> Option<adw::NavigationView> {
        self.ancestor(adw::NavigationView::static_type())
            .and_downcast()
    }

    /// Switches from the indeterminate "waiting" bar to live progress once the
    /// recipient has accepted.
    fn on_accepted(&self) {
        self.stop_pulse();
        let imp = self.imp();
        imp.progress_bar.set_fraction(0.0);
        imp.bytes_label.set_label(&format!(
            "{} of {}",
            cloudsend_shared::format_size(0),
            cloudsend_shared::format_size(imp.file_size.get()),
        ));
        imp.speed_label.set_label("");
    }

    /// Updates the bar, byte counters, and speed from the latest progress update.
    fn update_progress(&self, sent: u64, speed: u64) {
        let imp = self.imp();
        let total = imp.file_size.get();

        let fraction = if total > 0 {
            (sent as f64 / total as f64).min(1.0)
        } else {
            1.0
        };
        imp.progress_bar.set_fraction(fraction);
        imp.bytes_label.set_label(&format!(
            "{} of {}",
            cloudsend_shared::format_size(sent),
            cloudsend_shared::format_size(total),
        ));
        // Stays blank until the first rate is available.
        if speed > 0 {
            imp.speed_label
                .set_label(&format!("{}/s", cloudsend_shared::format_size(speed)));
        }
    }

    /// Shows the success result and stops any animation.
    fn show_success(&self, filename: &str) {
        self.stop_pulse();
        let imp = self.imp();
        imp.success_page.set_description(Some(filename));
        imp.stack.set_visible_child_name("success");
    }

    /// Shows the error result with `message` and stops any animation.
    fn show_error(&self, message: &str) {
        self.stop_pulse();
        let imp = self.imp();
        imp.error_page.set_description(Some(message));
        imp.stack.set_visible_child_name("error");
    }

    /// Begins pulsing the progress bar to show indeterminate progress while the
    /// transfer waits to be accepted.
    fn start_pulse(&self) {
        let imp = self.imp();
        imp.progress_bar.set_show_text(false);
        imp.progress_bar.pulse();

        let source = glib::timeout_add_local(
            Duration::from_millis(100),
            glib::clone!(
                #[weak(rename_to = this)]
                self,
                #[upgrade_or]
                glib::ControlFlow::Break,
                move || {
                    this.imp().progress_bar.pulse();
                    glib::ControlFlow::Continue
                }
            ),
        );
        imp.pulse_source.replace(Some(source));
    }

    /// Stops the indeterminate pulse, if running, and restores the percent text.
    fn stop_pulse(&self) {
        if let Some(source) = self.imp().pulse_source.take() {
            source.remove();
        }
        self.imp().progress_bar.set_show_text(true);
    }
}
