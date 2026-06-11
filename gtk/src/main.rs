use adw::prelude::*;
use gettextrs::LocaleCategory;
use gtk::gio;

use crate::application::CloudsendApplication;

mod application;
mod preferences;
mod receive;
mod send;
mod setup;

pub(crate) const APP_ID: &str = "ru.vizbash.cloudsend";
/// gettext text domain; must match `DOMAIN` in build.rs.
pub(crate) const TEXT_DOMAIN: &str = "cloudsend";

fn main() {
    gio::resources_register_include!("compiled.gresource").expect("failed to register resources");
    init_gettext();
    CloudsendApplication::new().run();
}

/// Wires up gettext so `gettext()` calls resolve against the compiled `.mo`
/// catalogs. With the `devel` feature the catalogs are bound to the build dir
/// (running from the source tree); otherwise no directory is bound and gettext
/// falls back to its default system search path (e.g. `/usr/share/locale`).
fn init_gettext() {
    // Honor the user's environment (LANG/LC_*) for locale selection.
    gettextrs::setlocale(LocaleCategory::LcAll, "");

    #[cfg(feature = "devel")]
    if let Err(err) = gettextrs::bindtextdomain(TEXT_DOMAIN, env!("LOCALE_DIR")) {
        eprintln!("failed to bind text domain: {err}");
    }

    if let Err(err) = gettextrs::bind_textdomain_codeset(TEXT_DOMAIN, "UTF-8") {
        eprintln!("failed to set text domain codeset: {err}");
    }
    if let Err(err) = gettextrs::textdomain(TEXT_DOMAIN) {
        eprintln!("failed to set text domain: {err}");
    }
}

