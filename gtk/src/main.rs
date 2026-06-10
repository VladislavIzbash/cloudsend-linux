use std::path::PathBuf;

use adw::prelude::*;
use cloudsend_shared::Session;
use cloudsend_shared::client::types::subscription::SendMessage;
use cloudsend_shared::session::DownloadProgress;
use gtk::{gio, glib};
use uuid::Uuid;

use crate::receive::{ReceiveScreen, TransferItem, TransferKind};
use crate::send::SendScreen;

mod receive;
mod send;
mod setup;

const APP_ID: &str = "ru.vizbash.cloudsend";

fn main() {
    gio::resources_register_include!("compiled.gresource").expect("failed to register resources");

    let app = adw::Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::HANDLES_COMMAND_LINE)
        .build();

    // Register `--send <FILE>` so GTK parses it as a known option.
    app.add_main_option(
        "send",
        glib::Char::from(0),
        glib::OptionFlags::NONE,
        glib::OptionArg::String,
        "Open ready to send the given file",
        Some("FILE"),
    );

    // Handling the command line (rather than `activate`) lets us read the parsed
    // `--send` option right where the window is built, with no shared state.
    app.connect_command_line(move |app, cmd| {
        let send_file = cmd
            .options_dict()
            .lookup::<String>("send")
            .ok()
            .flatten()
            .map(PathBuf::from);
        if cloudsend_shared::is_set_up() {
            main_window(app, send_file);
        } else {
            setup::SetupWindow::new(app).present();
        }
        glib::ExitCode::SUCCESS
    });

    app.run();
}

pub fn main_window(app: &adw::Application, send_file: Option<PathBuf>) {
    let receive_screen = ReceiveScreen::new();
    receive_screen.reload_history();
    let send_screen = SendScreen::new();
    let (window, view_stack) = build_window(app, &receive_screen, &send_screen);

    // Launched to send a specific file: open on the Send tab with the file
    // preselected, so choosing a device goes straight to the transfer.
    if let Some(path) = send_file {
        send_screen.set_preselected_file(gio::File::for_path(path));
        view_stack.set_visible_child(&send_screen);
    }

    let session = match Session::from_saved_state() {
        Ok(session) => session,
        Err(err) => {
            eprintln!("failed to restore session: {err}");
            window.present();
            return;
        }
    };

    send_screen.set_session(session.clone());

    let messages = session.listen();
    window.connect_close_request(glib::clone!(
        #[strong]
        messages,
        move |_| {
            messages.close();
            glib::Propagation::Proceed
        }
    ));

    glib::spawn_future_local(glib::clone!(
        #[weak]
        window,
        #[weak]
        receive_screen,
        async move {
            while let Ok(message) = messages.recv().await {
                match message {
                    Ok(message) => {
                        handle_message(&window, &receive_screen, &session, message).await
                    }
                    Err(err) => {
                        eprintln!("listen connection ended: {err}");
                        break;
                    }
                }
            }
        }
    ));

    window.present();
}

fn build_window(
    app: &adw::Application,
    receive_screen: &ReceiveScreen,
    send_screen: &SendScreen,
) -> (adw::ApplicationWindow, adw::ViewStack) {
    let view_stack = adw::ViewStack::new();
    view_stack.add_titled_with_icon(receive_screen, None, "Receive", "document-save");
    view_stack.add_titled_with_icon(send_screen, None, "Send", "document-send");

    let toolbar_view = adw::ToolbarView::builder().content(&view_stack).build();
    toolbar_view.add_top_bar(
        &adw::HeaderBar::builder()
            .title_widget(
                &adw::ViewSwitcher::builder()
                    .stack(&view_stack)
                    .policy(adw::ViewSwitcherPolicy::Wide)
                    .build(),
            )
            .build(),
    );

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("File Transfer")
        .default_width(500)
        .default_height(500)
        .content(&toolbar_view)
        .build();
    (window, view_stack)
}

async fn handle_message(
    window: &adw::ApplicationWindow,
    receive_screen: &ReceiveScreen,
    session: &Session,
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

    if !prompt_accept(window, sender, &filename, file_size).await {
        if let Err(err) = session.reject_transfer(transfer_uuid).await {
            eprintln!("failed to reject transfer: {err}");
        }
        return;
    }

    start_download(receive_screen, session, transfer_uuid, filename, file_size);
}

async fn prompt_accept(
    window: &adw::ApplicationWindow,
    sender: Uuid,
    filename: &str,
    file_size: u64,
) -> bool {
    let alert = adw::AlertDialog::builder()
        .heading("Accept file?")
        .body(format!(
            "Device ({sender}) wants to send {filename} ({})",
            format_size(file_size),
        ))
        .default_response("reject")
        .close_response("reject")
        .build();
    alert.add_responses(&[("reject", "Reject"), ("accept", "Accept")]);
    alert.set_response_appearance("accept", adw::ResponseAppearance::Suggested);

    alert.choose_future(Some(window)).await == "accept"
}

fn start_download(
    receive_screen: &ReceiveScreen,
    session: &Session,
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
        receive_screen,
        #[strong]
        item,
        async move {
            loop {
                match progress.recv().await {
                    Ok(Ok(DownloadProgress::Advanced(done))) => item.set_progress(done),
                    Ok(Ok(DownloadProgress::Finished)) => break,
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
        }
    ));
}

fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} {}", UNITS[unit])
    } else {
        format!("{size:.1} {}", UNITS[unit])
    }
}
