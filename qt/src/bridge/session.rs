use std::pin::Pin;

use async_channel::Receiver;
use cloudsend_shared::client::types::subscription::SendMessage;
use cloudsend_shared::session::{ConnectionState, ListenEvent};
use cloudsend_shared::setup::{Credentials, SetupParams};
use cloudsend_shared::spawn_on_runtime_cb;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use cxx_qt::Threading;
use tokio::task::JoinHandle;

use crate::bridge::session::ffi::TransferListener;

#[cxx_qt::bridge]
pub mod ffi {
    extern "C++" {
        include!("cxx-qt-lib/qstring.h");

        type QString = cxx_qt_lib::QString;
    }
    
    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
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

        #[qinvokable]
        fn listen(self: &Session) -> *mut TransferListener;
    }

    impl cxx_qt::Threading for LoginController {}

    #[qenum(TransferListener)]
    pub enum ConnectionState {
        Connecting,
        Connected,
        Reconnecting,
        Disconnected,
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qproperty(ConnectionState, state, READ, NOTIFY)]
        type TransferListener = super::TransferListenerRust;

        #[qsignal]
        fn new_message(self: Pin<&mut TransferListener>, sender: &QString, filename: &QString, file_size: u32);

        #[qinvokable]
        fn stop(self: Pin<&mut TransferListener>);

    }

    #[namespace = "rust::cxxqtlib1"]
    unsafe extern "C++" {
        include!("cxx-qt-lib/common.h");

        #[cxx_name = "make_unique"]
        fn transfer_listener_new() -> UniquePtr<TransferListener>;
    }

    impl cxx_qt::Threading for TransferListener {}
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
    session: cloudsend_shared::Session,
}

impl Default for SessionRust {
    fn default() -> Self {
        Self { 
            session: cloudsend_shared::Session::from_saved_state()
                .expect("attempt to create session without saved state"), 
        }
    }
}

impl ffi::Session {
    fn listen(&self) -> *mut TransferListener {
        let mut listener = ffi::transfer_listener_new();

        let receiver = self.session.listen();
        listener.pin_mut().start(receiver);

        listener.as_mut_ptr()
    }
}

pub struct TransferListenerRust {
    state: ffi::ConnectionState,
    handle: Option<JoinHandle<()>>,
}

impl Default for TransferListenerRust {
    fn default() -> Self {
        Self { state: ffi::ConnectionState::Connecting, handle: None }
    }
}

impl TransferListener {
    fn start(mut self: Pin<&mut Self>, receiver: Receiver<ListenEvent>) {
        let qt_thread = self.qt_thread();
        let handle = cloudsend_shared::listen_channel(receiver, move |event| {
            qt_thread.queue(move |mut this| {
                match event {
                    ListenEvent::State(connection_state) => {
                        this.as_mut().rust_mut().state = match connection_state {
                            ConnectionState::Connecting => ffi::ConnectionState::Connecting,
                            ConnectionState::Connected => ffi::ConnectionState::Connected,
                            ConnectionState::Reconnecting => ffi::ConnectionState::Reconnecting,
                            ConnectionState::Disconnected => ffi::ConnectionState::Disconnected,
                        };
                        this.state_changed();
                    },
                    ListenEvent::Message(send_message) => {
                        if let SendMessage::File { sender, transfer_uuid, filename, file_size } = send_message {
                            this.new_message(
                                &QString::from(sender.to_string()),
                                &QString::from(filename),
                                file_size as u32,
                            );
                        }
                    },
                }
            }).unwrap();
        });
        self.as_mut().rust_mut().handle = Some(handle);
    }

    fn stop(self: Pin<&mut TransferListener>) {
        if let Some(handle) = &self.handle {
            handle.abort();
        }
    }
}