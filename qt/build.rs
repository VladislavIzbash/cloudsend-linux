use std::env::{self, VarError};

use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn parse_includes(vars: &[&str]) -> Vec<String> {
    vars.iter()
        .filter_map(|&var| {
            if let Ok(dir) = env::var(var) {
                Some(dir)
            } else {
                println!("cargo:warning={var} not set");
                None
            }
        })
        .flat_map(|dir| {
            dir
                .split('|')
                .filter(|s| !s.is_empty())
                .map(String::from)
                .collect::<Vec<_>>()
        })
        .collect()
}

fn parse_libraries(libs: &[(&str, &str)])  {
    for &(search_path_var, name_var) in libs {
        match (env::var(search_path_var), env::var(name_var)) {
            (Ok(searh_path), Ok(name)) => {
                println!("cargo:rustc-link-search=native={searh_path}");
                println!("cargo:rustc-link-lib=dylib={}", name.replace("::", ""));
            }
            _ => {
                println!("cargo:warning={search_path_var} or {name_var} not set");
            }
        }
    }
}

fn main() {
    let mut builder = CxxQtBuilder::new_qml_module(
        QmlModule::new("ru.vizbash.cloudsend")
            .qml_files(&["qml/Main.qml", "qml/SetupDialog.qml"]),
    )
    .file("src/bridge.rs");

    let include_dirs = parse_includes(&["KI18N_INCLUDES", "QML_INTEGRATION_INCLUDES"]);
    builder = unsafe {
        builder.cc_builder(move |cc| {
            for dir in &include_dirs {
                cc.include(dir);
            }
        })
    };

    parse_libraries(&[
        ("KI18N_DIR", "KI18N_LIBNAME"),
        ("KI18N_DIR", "KI18N_QML_LIBNAME"),
    ]);

    builder.build();

    cloudsend_i18n::compile_translations();
}
