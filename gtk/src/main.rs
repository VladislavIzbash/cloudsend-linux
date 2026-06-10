use adw::prelude::*;
use cloudsend_shared::Session;
use cloudsend_shared::client::types::subscription::SendMessage;
use cloudsend_shared::notify::Notifier;
use cloudsend_shared::session::DownloadProgress;
use cloudsend_shared::settings::Settings;
use gtk::{gio, glib};
use uuid::Uuid;

use crate::application::CloudsendApplication;
use crate::receive::{ReceiveScreen, TransferItem, TransferKind};
use crate::send::SendScreen;

// Re-exported from the shared crate so the screens keep using `crate::format_size`.
pub(crate) use cloudsend_shared::format_size;

mod application;
mod preferences;
mod receive;
mod send;
mod setup;

pub(crate) const APP_ID: &str = "ru.vizbash.cloudsend";

fn main() {
    gio::resources_register_include!("compiled.gresource").expect("failed to register resources");
    CloudsendApplication::new().run();
}

pub(crate) fn build_window(
    app: &adw::Application,
    receive_screen: &ReceiveScreen,
    send_screen: &SendScreen,
) -> (adw::ApplicationWindow, adw::ViewStack) {
    let view_stack = adw::ViewStack::new();
    view_stack.add_titled_with_icon(receive_screen, None, "Receive", "document-save");
    view_stack.add_titled_with_icon(send_screen, None, "Send", "document-send");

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
    menu.append(Some("_Preferences"), Some("app.preferences"));
    header.pack_end(
        &gtk::MenuButton::builder()
            .icon_name("open-menu-symbolic")
            .menu_model(&menu)
            .tooltip_text("Main Menu")
            .primary(true)
            .build(),
    );

    let toolbar_view = adw::ToolbarView::builder().content(&view_stack).build();
    toolbar_view.add_top_bar(&header);

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("File Transfer")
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
            notifier.notify_incoming(transfer_uuid, &sender, &filename, file_size);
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
        .heading("Accept file?")
        .body(format!(
            "{sender} wants to send {filename} ({})",
            format_size(file_size),
        ))
        .default_response("reject")
        .close_response("reject")
        .build();
    alert.add_responses(&[("reject", "Reject"), ("accept", "Accept")]);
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
