use std::pin::Pin;

use cloudsend_shared::setup::{Credentials, SetupParams};
use cloudsend_shared::spawn_on_runtime_cb;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use cxx_qt::Threading;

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

        #[qobject]
        #[qml_element]
        type LoginController = super::LoginControllerRust;

        #[qsignal]
        fn success(self: Pin<&mut LoginController>);

        #[qsignal]
        fn error(self: Pin<&mut LoginController>);

        #[qinvokable]
        fn login(
            self: Pin<&mut LoginController>, 
            base_url: &QString, 
            device_name: &QString, 
            auth_enabled: bool,
            login: &QString,
            password: &QString,
        );
    }

    impl cxx_qt::Threading for LoginController {}
}

impl ffi::LoginController {
    fn login(
        self: Pin<&mut ffi::LoginController>, 
        base_url: &QString, 
        device_name: &QString, 
        auth_enabled: bool,
        login: &QString,
        password: &QString,
    ) {
        let params = SetupParams {
            base_url: base_url.to_string(),
            device_name: device_name.to_string(),
            auth: if auth_enabled {
                Some(Credentials {
                    username: login.to_string(),
                    password: password.to_string(),
                })
            } else {
                None
            },
        };

        let qt_thread = self.qt_thread();
        spawn_on_runtime_cb(
            cloudsend_shared::setup::run_setup(params),
            move |res| {
                qt_thread.queue(move |this| {
                    if res.is_ok() {
                        this.success();
                    } else {
                        this.error();
                    }
                }).unwrap();
            }
        );
    }
}

#[derive(Default)]
pub struct LoginControllerRust;

pub struct SessionRust {
    session: Option<cloudsend_shared::Session>,
    state: State,
}

impl Default for SessionRust {
    fn default() -> Self {
        Self { session: None, state: State::Uninit }
    }
}

// impl ffi::Session {
//     fn login(
//         self: Pin<&mut ffi::Session>, 
//         base_url: &QString, 
//         device_name: &QString, 
//         auth_enabled: bool,
//         login: &QString,
//         password: &QString,
//     ) {
//         let params = SetupParams {
//             base_url: base_url.to_string(),
//             device_name: device_name.to_string(),
//             auth: if auth_enabled {
//                 Some(Credentials {
//                     username: login.to_string(),
//                     password: password.to_string(),
//                 })
//             } else {
//                 None
//             },
//         };

//         let qt_thread = self.qt_thread();
//         spawn_on_runtime_cb(
//             cloudsend_shared::setup::run_setup(params),
//             move |res| {
//                 qt_thread.queue(move |this| {
//                     if res.is_ok() {
//                         this.login_success();
//                     } else {
//                         this.login_error();
//                     }
//                 }).unwrap();
//             }
//         );
//     }
// }


