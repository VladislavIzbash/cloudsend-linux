use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

/// gettext text domain; .mo files are named `<DOMAIN>.mo`.
const DOMAIN: &str = "cloudsend";
/// Source directory holding the `<lang>.po` translation catalogs.
const PO_DIR: &str = "../i18n/locales";

fn main() {
    glib_build_tools::compile_resources(
        &["resources"],
        "resources/resources.gresource.xml",
        "compiled.gresource",
    );

    compile_translations();
}

/// Compiles every `<lang>.po` in [`PO_DIR`] into the gettext layout
/// `$OUT_DIR/locale/<lang>/LC_MESSAGES/<DOMAIN>.mo`, which can be passed to
/// `bindtextdomain` at runtime.
fn compile_translations() {
    // Catches locales being added or removed (dir mtime). Per-.po watches
    // below catch edits to existing catalogs, which don't bump the dir mtime.
    println!("cargo:rerun-if-changed={PO_DIR}");

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR not set");
    let locale_dir = Path::new(&out_dir).join("locale");
    // Expose the locale root to the crate so it can bindtextdomain to it.
    println!("cargo:rustc-env=LOCALE_DIR={}", locale_dir.display());

    let entries = fs::read_dir(PO_DIR)
        .unwrap_or_else(|e| panic!("failed to read {PO_DIR}: {e}"));

    for entry in entries {
        let path = entry.expect("failed to read dir entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("po") {
            continue;
        }

        let lang = path
            .file_stem()
            .and_then(|s| s.to_str())
            .expect("po file has no valid stem");

        println!("cargo:rerun-if-changed={}", path.display());

        let dest_dir = locale_dir.join(lang).join("LC_MESSAGES");
        fs::create_dir_all(&dest_dir)
            .unwrap_or_else(|e| panic!("failed to create {}: {e}", dest_dir.display()));

        let mo_path = dest_dir.join(format!("{DOMAIN}.mo"));

        let status = Command::new("msgfmt")
            .arg("--check")
            .arg("-o")
            .arg(&mo_path)
            .arg(&path)
            .status()
            .expect("failed to run msgfmt (is gettext installed?)");

        if !status.success() {
            panic!("msgfmt failed to compile {}", path.display());
        }
    }
}
