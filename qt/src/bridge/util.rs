#[cxx_qt::bridge]
pub mod ffi {
    extern "C++" {
        include!("cxx-qt-lib/qstring.h");

        type QString = cxx_qt_lib::QString;
    }

    #[auto_cxx_name]
    extern "RustQt" {

        // Tiny QObject singleton so QML can reach standard Qt system APIs.
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        type Util = super::UtilRust;

        // Exposed to QML as `SystemInfo.hostName()`.
        #[qinvokable]
        fn host_name(self: &Util) -> QString;

        #[qinvokable]
        fn is_initialized(self: &Util) -> bool;
    }
}

#[derive(Default)]
pub struct UtilRust;

impl ffi::Util {
    fn host_name(&self) -> cxx_qt_lib::QString {
        super::ffi::QSysInfo::machineHostName()
    }

    fn is_initialized(&self) -> bool {
        cloudsend_shared::is_set_up()
    }
}