use std::env;
use std::error::Error;
use std::fs;

use cxx_qt_build::{CxxQtBuilder, QmlModule};
use jsonc_parser::ParseOptions;
use jsonc_parser::cst::CstRootNode;

const SETTINS_PATH: &str = "../.vscode/settings.json";

const QML_FILES: &[&str] = &[
    "qml/Main.qml",
    "qml/SetupDialog.qml",
    "qml/ReceivePage.qml",
    "qml/SendPage.qml",
];

const RUST_BRIDGE_FILES: &[&str] = &[
    "src/bridge/mod.rs",
    "src/bridge/util.rs",
    "src/bridge/session.rs",
    "src/bridge/history.rs",
];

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

fn save_for_rust_analyzer(vars: &[&str]) -> Result<(), Box<dyn Error>> {
    let content = if fs::exists(SETTINS_PATH)? {
        let content = fs::read_to_string(SETTINS_PATH)?;
        content
    } else {
        String::from("{}")
    };

    let root = CstRootNode::parse(&content, &ParseOptions::default())?;

    let extra_env = root.object_value_or_create()
        .unwrap()
        .object_value_or_create("rust-analyzer")
        .unwrap()
        .object_value_or_create("cargo")
        .unwrap()
        .object_value_or_create("extraEnv")
        .unwrap();

    for &var in vars {
        if let Ok(val) = env::var(var) {
            if extra_env.get(var).is_none() {
                extra_env.append(var, jsonc_parser::cst::CstInputValue::String(val));
            }
        }
    }

    fs::write(SETTINS_PATH, root.to_string())?;

    Ok(())
}

fn main() {
    let mut builder = CxxQtBuilder::new_qml_module(
        QmlModule::new("ru.vizbash.cloudsend").qml_files(QML_FILES),
    )
    .crate_include_root(None)
    .files(RUST_BRIDGE_FILES);
        
    let include_dirs = parse_includes(&["KI18N_INCLUDES", "QML_INTEGRATION_INCLUDES"]);
    let cpp_dir = format!("{}/cpp", env!("CARGO_MANIFEST_DIR"));
    builder = unsafe {
        builder.cc_builder(move |cc| {
            cc.include(&cpp_dir);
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

    save_for_rust_analyzer(&[
        "KI18N_INCLUDES", 
        "QML_INTEGRATION_INCLUDES", 
        "KI18N_DIR", 
        "KI18N_LIBNAME", 
        "KI18N_QML_LIBNAME",
    ]).expect("could not update settings.json");
}
