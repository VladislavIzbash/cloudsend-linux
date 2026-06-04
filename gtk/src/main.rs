use adw::ffi::AdwHeaderBar;
use adw::ffi::AdwToolbarView;
use adw::ffi::AdwToolbarViewClass;
use gtk::glib;
use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, Box, Button, Label, Orientation};
use std::cell::RefCell;
use std::rc::Rc;

use crate::screens::main::main_window;
use crate::screens::setup::setup_window;

const APP_ID: &str = "com.cloudsend.gtk";

mod screens;

fn main() {
    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_activate(setup_window);
    app.run();
}
