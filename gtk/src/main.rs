use adw::prelude::*;
use cloudsend_shared::client::types::subscription::SendMessage;
use gtk::{gio, glib};

use crate::receive::ReceiveScreen;

mod setup;
mod receive;

const APP_ID: &str = "ru.vizbash.cloudsend";

fn main() {
    gio::resources_register_include!("compiled.gresource").expect("failed to register resources");

    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_activate(|app| {
        if cloudsend_shared::is_set_up() {
            main_window(app);
        } else {
            setup::SetupWindow::new(app).present();
        }
    });
    app.run();
}

pub fn main_window(app: &adw::Application) {
    let view_stack = adw::ViewStack::new();
    
    view_stack.add_titled_with_icon(&ReceiveScreen::new(), None, "Receive", "document-save");
    view_stack.add_titled_with_icon(&gtk::Label::builder().label("Send").build(), None, "Send", "document-send");

    let toolbar_view = adw::ToolbarView::builder()
        .content(&view_stack)
        .build();
    toolbar_view.add_top_bar(
        &adw::HeaderBar::builder()
            .title_widget(
                &adw::ViewSwitcher::builder()
                    .stack(&view_stack)
                    .policy(adw::ViewSwitcherPolicy::Wide)
                    .build()
            )
            .build()      
    );

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("File Transfer")
        .default_width(500)
        .default_height(400)
        .content(&toolbar_view)
        .build();
    
    let session = match cloudsend_shared::Session::from_saved_state() {
        Ok(session) => session,
        Err(err) => {
            eprintln!("failed to initialize client: {err}");
            window.present();
            return;
        }
    };

    let messages = session.listen();

    window.connect_close_request(glib::clone!(#[strong] messages, move |_| {
        messages.close();
        glib::Propagation::Proceed
    }));

    glib::spawn_future_local(glib::clone!(#[weak] window, async move {
        while let Ok(message) = messages.recv().await {
            let message = match message {
                Ok(message) => message,
                Err(err) => {
                    eprintln!("listen connection ended: {err}");
                    break;
                }
            };

            // Only file transfers prompt the user for now; ignore text messages.
            let SendMessage::File { sender, transfer_uuid, filename, file_size } = message else {
                continue;
            };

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

            let response = alert.choose_future(Some(&window)).await;
            if response == "reject" {
                if let Err(err) = session.reject_transfer(transfer_uuid).await {
                    eprintln!("failed to reject transfer: {err}");
                }
            }
            // "accept": downloading is not implemented yet, so just close the dialog.
        }
    }));

    window.present();
}

/// Formats a byte count into a short human-readable string, e.g. `4.2 GiB`.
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
