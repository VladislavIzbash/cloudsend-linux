use std::pin::Pin;

use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;

use crate::bridge::session::ffi::State;

#[cxx_qt::bridge]
pub mod ffi {
    #[qenum(Session)]
    enum State {
        Uninit,
        Connected,
        Connecting,
    }

    extern "C++" {
        include!("cxx-qt-lib/qstring.h");

        type QString = cxx_qt_lib::QString;
    }
    
    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(State, state, READ, NOTIFY)]
        type Session = super::SessionRust;

        #[qsignal]
        fn login_success(self: Pin<&mut Session>);

        #[qinvokable]
        fn login(
            self: Pin<&mut Session>, 
            base_url: &QString, 
            device_name: &QString, 
            auth_enabled: bool,
            login: &QString,
            password: &QString,
        );
    }
}

pub struct SessionRust {
    session: Option<cloudsend_shared::Session>,
    state: State,
}

impl Default for SessionRust {
    fn default() -> Self {
        Self { session: None, state: State::Uninit }
    }
}

impl ffi::Session {
    fn login(
        self: Pin<&mut ffi::Session>, 
        base_url: &QString, 
        device_name: &QString, 
        auth_enabled: bool,
        login: &QString,
        password: &QString,
    ) {
        cloudsend_shared::setup::run_setup()
        self.state_changed();
    }
}


