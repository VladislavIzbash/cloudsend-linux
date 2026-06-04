use async_channel::{Receiver, Sender};

pub enum SetupModelEvent {
    BaseUrlChange(String),
    DeviceNameChange(String),
    AuthChange(bool),
    UsernameChange(String),
    PasswordChange(String),
}

pub struct SetupModelState {
    pub base_url: String,
    pub device_name: String,
    pub auth_enabled: bool,
    pub username: String,
    pub password: String,
    pub username_password_enabled: bool,
}

pub struct SetupModel {
    state: SetupModelState,
    invalidate: Box<dyn FnMut(&SetupModelState)>,
}

impl SetupModel {
    pub fn new(mut invalidate: impl FnMut(&SetupModelState) + 'static) -> Self {
        let state = SetupModelState {
            base_url: String::new(),
            device_name: String::new(),
            auth_enabled: false,
            username: String::new(),
            password: String::new(),
            username_password_enabled: false,
        };

        invalidate(&state);

        Self {
            state,
            invalidate: Box::new(invalidate),
        }
    }

    pub fn event(&mut self, event: SetupModelEvent) {
        match event {
            SetupModelEvent::BaseUrlChange(v) => self.state.base_url = v,
            SetupModelEvent::DeviceNameChange(v) => self.state.device_name = v,
            SetupModelEvent::AuthChange(v) => {
                self.state.auth_enabled = v;
                self.state.username_password_enabled = v;
            }
            SetupModelEvent::UsernameChange(v) => self.state.username = v,
            SetupModelEvent::PasswordChange(v) => self.state.password = v,
        }
        (self.invalidate)(&self.state);
    }
}
