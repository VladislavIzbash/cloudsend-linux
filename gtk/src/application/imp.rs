use std::cell::{Cell, OnceCell, RefCell};
use std::path::PathBuf;

use adw::prelude::*;
use adw::subclass::prelude::*;
use async_channel::Receiver;
use cloudsend_shared::background::BackgroundEvent;
use cloudsend_shared::client::types::subscription::SendMessage;
use cloudsend_shared::notify::Notifier;
use cloudsend_shared::session::{DownloadProgress, ListenEvent};
use cloudsend_shared::settings::Settings;
use cloudsend_shared::{Session, format_size};
use gettextrs::gettext;
use gtk::{gdk, gio, glib};
use uuid::Uuid;

use crate::APP_ID;
use crate::receive::{ReceiveScreen, TransferItem, TransferKind};
use crate::send::SendScreen;
use crate::setup::SetupDialog;

/// The single main-window instance and the screens addressed when it is reused.
#[derive(Clone)]
struct MainUi {
    window: adw::ApplicationWindow,
    receive_screen: ReceiveScreen,
    send_screen: SendScreen,
    view_stack: adw::ViewStack,
    /// Whether [`CloudsendApplication::start_session`] has already run, so the
    /// session is restored and listened to at most once.
    session_started: Cell<bool>,
    /// The background listen channel of messages and connection-state changes;
    /// closing it ends listening with a graceful websocket close. `None` until
    /// the session is started, or if it failed to restore.
    messages: RefCell<Option<Receiver<ListenEvent>>>,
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
                gettext("Cloudsend keeps running to receive incoming files"),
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
        let ui = self.ui.get_or_init(|| self.build_main_ui());

        // Setup hasn't run yet: present the (empty) main window and overlay the
        // setup form as a modal dialog. Completing it restores the session and
        // dismissing it (Exit/Escape) exits the app, both via `closed` below.
        if !cloudsend_shared::is_set_up() {
            ui.window.present();

            let dialog = SetupDialog::new();
            dialog.connect_closed(glib::clone!(
                #[weak(rename_to = app)]
                self.obj(),
                move |_| {
                    if cloudsend_shared::is_set_up() {
                        app.show_main(None);
                    } else {
                        app.imp().quit();
                    }
                }
            ));
            dialog.present(Some(&ui.window));
            return;
        }

        self.start_session(ui);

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
        if let Some(ui) = self.ui.get()
            && let Some(messages) = ui.messages.borrow().as_ref()
        {
            messages.close();
        }
        self.obj().quit();
    }

    /// Builds the main window and its screens. The session is *not* started here
    /// (it may not exist yet during initial setup); [`Self::start_session`] does
    /// that once setup is known to be complete.
    fn build_main_ui(&self) -> MainUi {
        let receive_screen = ReceiveScreen::new();
        receive_screen.reload_history();
        let send_screen = SendScreen::new();
        let (window, view_stack) =
            build_window(self.obj().upcast_ref(), &receive_screen, &send_screen);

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

        // Once set up, closing the window only hides it; the app keeps running in
        // the background (status icon + hold) and stays connected to receive
        // files, and a Quit from the status icon is what actually exits. Before
        // setup there is no background to fall back to, so closing exits.
        window.connect_close_request(|window| {
            if cloudsend_shared::is_set_up() {
                window.set_visible(false);
                glib::Propagation::Stop
            } else {
                glib::Propagation::Proceed
            }
        });

        MainUi {
            window,
            receive_screen,
            send_screen,
            view_stack,
            session_started: Cell::new(false),
            messages: RefCell::new(None),
        }
    }

    /// Restores the saved session and starts listening for incoming files,
    /// wiring background notifications into the same screens. Runs at most once;
    /// later calls (e.g. a second launch) are no-ops.
    fn start_session(&self, ui: &MainUi) {
        if ui.session_started.replace(true) {
            return;
        }

        let session = match Session::from_saved_state() {
            Ok(session) => session,
            Err(err) => {
                eprintln!("failed to restore session: {err}");
                return;
            }
        };

        let window = ui.window.clone();
        let receive_screen = ui.receive_screen.clone();
        ui.send_screen.set_session(session.clone());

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
                        } => start_download(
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
                            handle_message(&window, &receive_screen, &session, &notifier, message)
                                .await
                        }
                    }
                }
            }
        ));

        *ui.messages.borrow_mut() = Some(messages);
    }
}

pub(crate) fn build_window(
    app: &adw::Application,
    receive_screen: &ReceiveScreen,
    send_screen: &SendScreen,
) -> (adw::ApplicationWindow, adw::ViewStack) {
    let view_stack = adw::ViewStack::new();
    view_stack.add_titled_with_icon(receive_screen, None, &gettext("Receive"), "document-save");
    view_stack.add_titled_with_icon(send_screen, None, &gettext("Send"), "document-send");

    let header = adw::HeaderBar::builder()
        .title_widget(
            &adw::ViewSwitcher::builder()
                .stack(&view_stack)
                .policy(adw::ViewSwitcherPolicy::Wide)
                .build(),
        )
        .build();

    // Standard GNOME primary ("hamburger") menu. Its items fire app-level
    // actions; the accelerators for those are installed in `build_main_ui`.
    let menu = gio::Menu::new();
    menu.append(Some(&gettext("_Preferences")), Some("app.preferences"));
    header.pack_end(
        &gtk::MenuButton::builder()
            .icon_name("open-menu-symbolic")
            .menu_model(&menu)
            .tooltip_text(gettext("Main Menu"))
            .primary(true)
            .build(),
    );

    let toolbar_view = adw::ToolbarView::builder().content(&view_stack).build();
    toolbar_view.add_top_bar(&header);

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title(gettext("File Transfer"))
        .default_width(500)
        .default_height(500)
        .content(&toolbar_view)
        .build();
    (window, view_stack)
}

pub(crate) async fn handle_message(
    window: &adw::ApplicationWindow,
    receive_screen: &ReceiveScreen,
    session: &Session,
    notifier: &Notifier,
    message: SendMessage,
) {
    let SendMessage::File {
        sender,
        transfer_uuid,
        filename,
        file_size,
    } = message
    else {
        return;
    };

    let sender = session.device_name(sender).await;

    let auto_accept = Settings::load().auto_accept;

    if !window.is_visible() {
        // Running in the background: with auto-accept off, the notification's
        // Accept/Reject buttons drive the decision (handled in `build_main_ui`);
        // with it on, skip the prompt and start straight away.
        if auto_accept {
            start_download(
                window,
                receive_screen,
                session,
                notifier,
                transfer_uuid,
                filename,
                file_size,
            );
        } else {
            notifier.notify_incoming(
                transfer_uuid,
                filename.clone(),
                file_size,
                gettext("Accept file?"),
                gettext("%sender wants to send %filename (%file_size)")
                    .replace("%sender", &sender)
                    .replace("%filename", &filename)
                    .replace("%file_size", &format_size(file_size)),
                gettext("Accept"),
                gettext("Reject"),
            );
        }
        return;
    }

    if !auto_accept && !prompt_accept(window, &sender, &filename, file_size).await {
        if let Err(err) = session.reject_transfer(transfer_uuid).await {
            eprintln!("failed to reject transfer: {err}");
        }
        return;
    }

    start_download(
        window,
        receive_screen,
        session,
        notifier,
        transfer_uuid,
        filename,
        file_size,
    );
}

async fn prompt_accept(
    window: &adw::ApplicationWindow,
    sender: &str,
    filename: &str,
    file_size: u64,
) -> bool {
    let alert = adw::AlertDialog::builder()
        .heading(gettext("Accept file?"))
        .body(
            gettext("%sender wants to send %filename (%file_size)")
                .replace("%sender", sender)
                .replace("%filename", filename)
                .replace("%file_size", &cloudsend_shared::format_size(file_size)),
        )
        .default_response("reject")
        .close_response("reject")
        .build();
    alert.add_responses(&[
        ("reject", &gettext("Reject")),
        ("accept", &gettext("Accept")),
    ]);
    alert.set_response_appearance("accept", adw::ResponseAppearance::Suggested);

    alert.choose_future(Some(window)).await == "accept"
}

pub(crate) fn start_download(
    window: &adw::ApplicationWindow,
    receive_screen: &ReceiveScreen,
    session: &Session,
    notifier: &Notifier,
    transfer_uuid: Uuid,
    filename: String,
    file_size: u64,
) {
    let item = TransferItem::new(TransferKind::Active);
    item.set_filename(&filename);
    item.set_file_size(file_size);
    receive_screen.set_active_transfer(&item);

    let progress = session.download(transfer_uuid, filename);

    // Cancelling closes the receiver, which stops the download and discards the
    // partial file on the runtime side.
    item.connect_cancel(glib::clone!(
        #[strong]
        progress,
        move || {
            progress.close();
        }
    ));

    glib::spawn_future_local(glib::clone!(
        #[weak]
        window,
        #[weak]
        receive_screen,
        #[strong]
        notifier,
        #[strong]
        item,
        async move {
            // Set once the file lands in full; an error or cancellation leaves it
            // `None`, so no completion notification is posted for those.
            let mut completed = None;
            loop {
                match progress.recv().await {
                    Ok(Ok(DownloadProgress::Advanced(done))) => item.set_progress(done),
                    Ok(Ok(DownloadProgress::Finished(path))) => {
                        completed = Some(path);
                        break;
                    }
                    Ok(Err(err)) => {
                        eprintln!("download failed: {err}");
                        break;
                    }
                    // Channel closed: the transfer was cancelled.
                    Err(_) => break,
                }
            }
            receive_screen.clear_active_transfer();
            // A finished transfer (success or error) was just recorded; refresh.
            receive_screen.reload_history();

            // Tell the user it's done only when the window is hidden, mirroring
            // the background-only rule for the incoming prompt.
            if let Some(path) = completed
                && !window.is_visible()
            {
                notifier.notify_completed(path);
            }
        }
    ));
}
