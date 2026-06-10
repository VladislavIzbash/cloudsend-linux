mod imp;

use std::path::PathBuf;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{gio, glib};

glib::wrapper! {
    pub struct CloudsendApplication(ObjectSubclass<imp::CloudsendApplication>)
        @extends adw::Application, gtk::Application, gio::Application,
        @implements gio::ActionGroup, gio::ActionMap;
}

impl CloudsendApplication {
    pub fn new() -> Self {
        let app: Self = glib::Object::builder()
            .property("application-id", crate::APP_ID)
            .property("flags", gio::ApplicationFlags::HANDLES_COMMAND_LINE)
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
        app
    }

    /// Shows the main window, building it on first use and reusing it after.
    /// Falls back to the setup window if setup has not run yet.
    pub fn show_main(&self, send_file: Option<PathBuf>) {
        self.imp().show_main(send_file);
    }
}

impl Default for CloudsendApplication {
    fn default() -> Self {
        Self::new()
    }
}
