use cxx_qt_lib::{QByteArray, QGuiApplication, QQmlApplicationEngine, QQuickStyle, QString};
use cxx_qt_lib_extras::QApplication;
use std::env;

use crate::bridge::ffi;

pub mod bridge;


fn main() {
    ffi::QQmlDebuggingEnabler::enableDebugging(true);

    let mut app = QApplication::new();
    let mut engine = QQmlApplicationEngine::new();

    unsafe { 
        let domain = QString::from("cloudsend").to_utf8();

        ffi::setupLocalizedContext(engine.as_mut_ptr().cast());

        ffi::KLocalizedString::setApplicationDomain(&domain);

        println!("{}", env!("LOCALE_DIR"));
        #[cfg(feature = "devel")]
        ffi::KLocalizedString::addDomainLocaleDir(&domain, &env!("LOCALE_DIR").into());
    };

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
