use adw::prelude::*;
use gtk::gio;

mod screens;
mod window;

const APP_ID: &str = "ru.vizbash.cloudsend";

fn main() {
    gio::resources_register_include!("compiled.gresource").expect("failed to register resources");

    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_activate(|app| {
        window::Window::new(app).present();
    });
    app.run();
}
