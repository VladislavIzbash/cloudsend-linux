use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::ActionRowExt;
use cloudsend_shared::setup::{SetupModel, SetupModelEvent};
use gtk::glib::object::ObjectExt;
use gtk::glib::subclass::SignalId;
use gtk::glib::{self, clone};
use gtk::prelude::{BoxExt, ButtonExt, EditableExt, GtkWindowExt, ListBoxRowExt, WidgetExt};

const MARGIN: i32 = 16;

pub fn setup_window(app: &adw::Application) {
    let header_bar = adw::HeaderBar::new();
    header_bar.set_show_end_title_buttons(false);

    let login_button = gtk::Button::builder()
        .label("Login")
        .css_classes(["suggested-action"])
        .build();
    header_bar.pack_end(&login_button);
    let back_button = gtk::Button::builder().label("Cancel").build();
    header_bar.pack_start(&back_button);

    let vbox = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(12)
        .margin_start(MARGIN)
        .margin_end(MARGIN)
        .margin_top(MARGIN)
        .margin_bottom(MARGIN)
        .build();

    let lb = gtk::ListBox::builder()
        .css_classes(["boxed-list"])
        .selection_mode(gtk::SelectionMode::None)
        .build();
    let base_url = adw::EntryRow::builder()
        .title("Server base url (e.g. http://192.168.24.13:2000)")
        .build();
    lb.append(&base_url);
    let device_name = adw::EntryRow::builder().title("Device name").build();
    lb.append(&device_name);
    let auth_enabled = adw::SwitchRow::builder().title("Authentication").build();
    lb.append(&auth_enabled);
    let username = adw::EntryRow::builder()
        .title("Username")
        .sensitive(false)
        .build();
    lb.append(&username);

    let password = adw::PasswordEntryRow::builder()
        .title("Password")
        .sensitive(false)
        .build();
    lb.append(&password);

    vbox.append(&lb);

    let loading_ind = gtk::Box::builder().spacing(8).visible(false).build();
    loading_ind.append(&adw::Spinner::builder().build());
    loading_ind.append(&gtk::Label::builder().label("Logging in").build());
    vbox.append(&loading_ind);

    let error_text = gtk::Label::builder()
        .label("Error: ")
        .css_classes(["error"])
        .halign(gtk::Align::Start)
        .opacity(0.)
        .build();
    vbox.append(&error_text);

    let toolbar_view = adw::ToolbarView::builder().content(&vbox).build();
    toolbar_view.add_top_bar(&header_bar);

    auth_enabled
        .bind_property("active", &username, "sensitive")
        .build();
    auth_enabled
        .bind_property("active", &password, "sensitive")
        .build();

    // let model = Rc::new(RefCell::new(SetupModel::new(clone!(
    //     #[weak] base_url,
    //     #[weak] device_name,
    //     #[weak] auth_enabled,
    //     #[weak] username,
    //     #[weak] password,
    //     move |state| {
    //         if base_url.text() != state.base_url {
    //             base_url.set_text(&state.base_url);
    //         }
    //         if device_name.text() != state.device_name {
    //             device_name.set_text(&state.device_name);
    //         }
    //         if auth_enabled.is_active() != state.auth_enabled {
    //             device_name.set_property("active", state.auth_enabled);
    //         }
    //         if username.text() != state.username {
    //             username.set_text(&state.username);
    //         }
    //         if password.text() != state.password {
    //             password.set_text(&state.password);
    //         }
    //         dbg!(state.auth_enabled);
    //         username.set_sensitive(state.username_password_enabled);
    //         password.set_sensitive(state.username_password_enabled);
    //     }
    // ))));

    // base_url.connect_changed(clone!(
    //     #[strong] model,
    //     move |field| {
    //         model
    //             .borrow_mut()
    //             .event(SetupModelEvent::BaseUrlChange(field.text().to_string()))
    //     },
    // ));
    // device_name.connect_changed(clone!(
    //     #[strong] model,
    //     move |field| model
    //         .borrow_mut()
    //         .event(SetupModelEvent::DeviceNameChange(field.text().to_string())),
    // ));
    // auth_enabled.connect_notify(Some("active"), clone!(
    //     #[strong] model,
    //     move |field, _| model
    //         .borrow_mut()
    //         .event(SetupModelEvent::AuthChange(field.is_active())),
    // ));
    // username.connect_changed(clone!(
    //     #[strong] model,
    //     move |field| model
    //         .borrow_mut()
    //         .event(SetupModelEvent::UsernameChange(field.text().to_string())),
    // ));
    // password.connect_changed(clone!(
    //     #[strong] model,
    //     move |field| model
    //         .borrow_mut()
    //         .event(SetupModelEvent::PasswordChange(field.text().to_string())),
    // ));

    let (tx, rx) = async_channel::bounded(1);

    login_button.connect_clicked(clone!(#[weak] error_text, #[weak] loading_ind, move |_| {
        error_text.set_visible(false);
        loading_ind.set_visible(true);
        glib::spawn_future_local(clone!(
            #[weak] base_url,
            #[weak] username,
            #[weak] password,
            #[strong] tx,
            async move {
                cloudsend_shared::do_initial_setup(
                    tx,
                    base_url.text().to_string(),
                    username.text().to_string(),
                    password.text().to_string(),
                );
            }
        ));
    }));

    glib::spawn_future_local(clone!(
        #[weak] loading_ind,
        #[weak] error_text,
        async move {
            dbg!("waiting");

            match rx.recv().await {
                Ok(_) => error_text.set_text("Success"),
                Err(_) => error_text.set_text("Error"),
            }
            dbg!("received");
            error_text.set_opacity(1.);
            error_text.set_visible(true);
            loading_ind.set_visible(false);
        }
    ));

    let window = adw::Window::builder()
        .application(app)
        .title("Initial setup")
        .content(&toolbar_view)
        .build();

    back_button.connect_clicked(clone!(
        #[weak] window,
        move |_| window.close()
    ));

    window.present();
}
