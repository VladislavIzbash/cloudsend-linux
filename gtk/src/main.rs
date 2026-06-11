use adw::prelude::*;
use gtk::gio;

use crate::application::CloudsendApplication;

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

