use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QQuickStyle};
use cxx_qt_lib_extras::QApplication;
use std::env;

#[cxx_qt::bridge]
mod ffi {
    // unsafe extern "C++Qt" {
    //     include!(<QtQml/QQmlDebuggingEnabler>);

    //     #[qobject]
    //     type QQmlDebuggingEnabler;

    //     #[Self = "QQmlDebuggingEnabler"]
    //     fn enableDebugging(print_warning: bool);
    // }

    unsafe extern "C++" {
        include!("QtQml/QQmlDebuggingEnabler");
        include!("cxx-qt-lib/qstring.h");

        type QString = cxx_qt_lib::QString;

        type QQmlDebuggingEnabler;
        // #[namespace="QQmlDebuggingEnabler"]
        // type StartMode = i32;

        #[Self = "QQmlDebuggingEnabler"]
        fn enableDebugging(print_warning: bool);
    }
}

fn main() {
    ffi::QQmlDebuggingEnabler::enableDebugging(true);

    let mut app = QApplication::new();
    let mut engine = QQmlApplicationEngine::new();

    // To associate the executable to the installed desktop file
    QGuiApplication::set_desktop_file_name(&"ru.vizbash.cloudsend".into());
    // To ensure the style is set correctly

    let style = env::var("QT_QUICK_CONTROLS_STYLE");
    if style.is_err() {
        QQuickStyle::set_style(&"org.kde.desktop".into());
    }


    if let Some(engine) = engine.as_mut() {
        engine.load(&"qrc:/qt/qml/ru/vizbash/cloudsend/qml/Main.qml".into());
    }

    if let Some(app) = app.as_mut() {
        app.exec();
    }
}
