use std::cell::OnceCell;
use std::path::PathBuf;

use adw::prelude::*;
use adw::subclass::prelude::*;
use async_channel::Receiver;
use cloudsend_shared::Session;
use cloudsend_shared::background::BackgroundEvent;
use cloudsend_shared::session::ListenEvent;
use gtk::{gdk, gio, glib};

use crate::APP_ID;
use crate::receive::ReceiveScreen;
use crate::send::SendScreen;
use crate::setup::SetupWindow;

/// The single main-window instance and the screens addressed when it is reused.
#[derive(Clone)]
struct MainUi {
    window: adw::ApplicationWindow,
    send_screen: SendScreen,
    view_stack: adw::ViewStack,
    /// The background listen channel of messages and connection-state changes;
    /// closing it ends listening with a graceful websocket close. `None` if the
    /// session failed to restore.
    messages: Option<Receiver<ListenEvent>>,
}

#[derive(Default)]
pub struct CloudsendApplication {
    /// Built lazily on first show, then reused for the rest of the process.
    ui: OnceCell<MainUi>,
    /// Keeps the app alive once all windows are closed; set once at startup.
    hold: OnceCell<gio::ApplicationHoldGuard>,
}

#[glib::object_subclass]
impl ObjectSubclass for CloudsendApplication {
    const NAME: &'static str = "CloudsendApplication";
    type Type = super::CloudsendApplication;
    type ParentType = adw::Application;
}

impl ObjectImpl for CloudsendApplication {}

impl ApplicationImpl for CloudsendApplication {
    fn startup(&self) {
        self.parent_startup();
        load_styles();

        if cloudsend_shared::is_set_up() {
            self.setup_background();
        }
    }

    fn command_line(&self, cmd: &gio::ApplicationCommandLine) -> glib::ExitCode {
        // Remote invocations are forwarded here by the primary instance, so this
        // is also how a second launch re-presents the already-running window.
        let send_file = cmd
            .options_dict()
            .lookup::<String>("send")
            .ok()
            .flatten()
            .map(PathBuf::from);
        self.show_main(send_file);
        glib::ExitCode::SUCCESS
    }
}

impl GtkApplicationImpl for CloudsendApplication {}
impl AdwApplicationImpl for CloudsendApplication {}

/// Loads the bundled stylesheet onto the default display, once at startup, so
/// our custom CSS classes (e.g. the connection banner colours) take effect.
fn load_styles() {
    let Some(display) = gdk::Display::default() else {
        return;
    };
    let provider = gtk::CssProvider::new();
    provider.load_from_resource("/style.css");
    gtk::style_context_add_provider_for_display(
        &display,
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}

impl CloudsendApplication {
    /// Sets up the background behaviour on the primary instance: a `hold()` so
    /// the app outlives its window, a status icon, and the xdg background
    /// registration.
    fn setup_background(&self) {
        let app = self.obj();

        // Keep the process alive once every window is closed; the status icon is
        // how the user brings it back or quits for real.
        let _ = self.hold.set(app.hold());

        let events = cloudsend_shared::background::start_status_icon(APP_ID, "Cloudsend");
        glib::spawn_future_local(glib::clone!(
            #[weak]
            app,
            async move {
                while let Ok(event) = events.recv().await {
                    match event {
                        BackgroundEvent::Show => app.imp().show_main(None),
                        BackgroundEvent::Quit => app.imp().quit(),
                    }
                }
            }
        ));

        // Register as a background app (and autostart), relaunching this binary.
        let command = std::env::current_exe()
            .ok()
            .and_then(|path| path.to_str().map(str::to_owned))
            .unwrap_or_else(|| APP_ID.to_owned());
        glib::spawn_future_local(async move {
            match cloudsend_shared::background::request_background(
                "Cloudsend keeps running to receive incoming files".to_owned(),
                vec![command],
            )
            .await
            {
                Ok(true) => {}
                Ok(false) => eprintln!("background running was not granted by the portal"),
                Err(err) => eprintln!("background portal request failed: {err}"),
            }
        });
    }

    pub(super) fn show_main(&self, send_file: Option<PathBuf>) {
        if !cloudsend_shared::is_set_up() {
            SetupWindow::new(self.obj().upcast_ref()).present();
            return;
        }

        let ui = self.ui.get_or_init(|| self.build_main_ui());

        // Launched to send a specific file: open on the Send tab with the file
        // preselected, so choosing a device goes straight to the transfer.
        if let Some(path) = send_file {
            ui.send_screen
                .set_preselected_file(gio::File::for_path(path));
            ui.view_stack.set_visible_child(&ui.send_screen);
        }

        ui.window.present();
    }

    /// Closes the listen channel for a graceful websocket shutdown, then exits.
    /// The `hold()` keeps us alive on window close, so this is the only way out.
    fn quit(&self) {
        if let Some(messages) = self.ui.get().and_then(|ui| ui.messages.as_ref()) {
            messages.close();
        }
        self.obj().quit();
    }

    fn build_main_ui(&self) -> MainUi {
        let receive_screen = ReceiveScreen::new();
        receive_screen.reload_history();
        let send_screen = SendScreen::new();
        let (window, view_stack) =
            crate::build_window(self.obj().upcast_ref(), &receive_screen, &send_screen);

        // Back the burger menu's Preferences item, also reachable via Ctrl+,.
        let app = self.obj();
        let preferences = gio::SimpleAction::new("preferences", None);
        preferences.connect_activate(glib::clone!(
            #[weak]
            window,
            move |_, _| crate::preferences::show(&window)
        ));
        app.add_action(&preferences);
        app.set_accels_for_action("app.preferences", &["<Primary>comma"]);

        // Closing the window only hides it; the app keeps running in the
        // background (status icon + hold) and stays connected to receive files.
        // A Quit from the status icon is what actually exits.
        window.connect_close_request(|window| {
            window.set_visible(false);
            glib::Propagation::Stop
        });

        let session = match Session::from_saved_state() {
            Ok(session) => session,
            Err(err) => {
                eprintln!("failed to restore session: {err}");
                return MainUi {
                    window,
                    send_screen,
                    view_stack,
                    messages: None,
                };
            }
        };

        send_screen.set_session(session.clone());

        // Background notifications: the notifier posts them, and the buttons the
        // user presses come back as `TransferDecision`s on `decisions`. Drive that
        // channel into the same accept/reject actions the foreground dialog uses.
        let (notifier, decisions) = cloudsend_shared::notify::start();
        glib::spawn_future_local(glib::clone!(
            #[weak]
            window,
            #[weak]
            receive_screen,
            #[strong]
            session,
            #[strong]
            notifier,
            async move {
                use cloudsend_shared::notify::TransferDecision;
                while let Ok(decision) = decisions.recv().await {
                    match decision {
                        TransferDecision::Accept {
                            transfer_uuid,
                            filename,
                            file_size,
                        } => crate::start_download(
                            &window,
                            &receive_screen,
                            &session,
                            &notifier,
                            transfer_uuid,
                            filename,
                            file_size,
                        ),
                        TransferDecision::Reject { transfer_uuid } => {
                            if let Err(err) = session.reject_transfer(transfer_uuid).await {
                                eprintln!("failed to reject transfer: {err}");
                            }
                        }
                    }
                }
            }
        ));

        let messages = session.listen();
        glib::spawn_future_local(glib::clone!(
            #[weak]
            window,
            #[weak]
            receive_screen,
            #[strong]
            messages,
            async move {
                while let Ok(event) = messages.recv().await {
                    match event {
                        ListenEvent::State(state) => receive_screen.set_connection_state(state),
                        ListenEvent::Message(message) => {
                            crate::handle_message(
                                &window,
                                &receive_screen,
                                &session,
                                &notifier,
                                message,
                            )
                            .await
                        }
                    }
                }
            }
        ));

        MainUi {
            window,
            send_screen,
            view_stack,
            messages: Some(messages),
        }
    }
}
