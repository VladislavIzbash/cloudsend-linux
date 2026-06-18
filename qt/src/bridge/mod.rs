pub mod util;
pub mod session;
pub mod history;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QtQml/QQmlDebuggingEnabler>);
        include!("cxx-qt-lib/qstring.h");

        type QString = cxx_qt_lib::QString;

        type QQmlDebuggingEnabler;

        #[Self = "QQmlDebuggingEnabler"]
        fn enableDebugging(print_warning: bool);
    }

    unsafe extern "C++" {
        include!(<KLocalization>);
        include!(<KLocalizedQmlContext>);
        include!(<KLocalizedString>);
        include!("cxx-qt-lib/qbytearray.h");

        type QQmlEngine;
        type KLocalizedQmlContext;
        type KLocalizedString;
        type QByteArray = cxx_qt_lib::QByteArray;

        #[namespace = "KLocalization"]
        unsafe fn setupLocalizedContext(engine: *mut QQmlEngine) -> *mut KLocalizedQmlContext;

        #[Self = "KLocalizedString"]
        fn setApplicationDomain(domain: &QByteArray);

        #[Self = "KLocalizedString"]
        fn addDomainLocaleDir(domain: &QByteArray, path: &QString);      
    } 

    unsafe extern "C++" {
        include!(<QtCore/QSysInfo>);
 
        type QSysInfo;

        #[Self = "QSysInfo"]
        fn machineHostName() -> QString;
    }
    
    unsafe extern "C++" {
        include!("mime.h");
        
        #[rust_name = "icon_name_for_file"]
        fn iconNameForFile(path: &QString) -> QString;
    }
}
