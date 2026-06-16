use std::env;

use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    CxxQtBuilder::new_qml_module(
        QmlModule::new("ru.vizbash.cloudsend")
            .qml_files(&["qml/Main.qml"])
    )
    .file("src/main.rs")
    .build();
}
