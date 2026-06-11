//! Toolkit-agnostic background-app integration: a Freedesktop status icon and
//! the xdg background portal.
//!
//! Neither piece depends on gtk or qt — both are plain D-Bus services driven on
//! the shared tokio [`runtime`](crate::runtime). User actions on the status icon
//! are delivered as [`BackgroundEvent`]s over an async channel that whichever
//! toolkit owns the UI loop can poll (glib's `spawn_future_local`, qt's event
//! loop, …) and turn into "present the window" / "quit" on its own widgets.

use async_channel::{Receiver, Sender};
use ksni::{Tray, TrayMethods};

use crate::error::AppResult;

/// Something the user did on the status icon that the UI should act on.
///
/// The shared crate deliberately knows nothing about windows or toolkits, so it
/// reports intent rather than acting: the UI maps [`Show`](Self::Show) to
/// raising its window and [`Quit`](Self::Quit) to tearing the app down.
#[derive(Debug, Clone, Copy)]
pub enum BackgroundEvent {
    /// Raise/show the main window (left-click on the icon, or "Show" in the menu).
    Show,
    /// Exit the application ("Quit" in the menu).
    Quit,
}

/// The `StatusNotifierItem` we register on the bus. It holds only the static
/// presentation plus the sender it pushes [`BackgroundEvent`]s through; its
/// callbacks run on the tray's own task, so they `try_send` (the channel is
/// unbounded) and never block.
struct StatusIcon {
    id: String,
    icon_name: String,
    title: String,
    tx: Sender<BackgroundEvent>,
}

impl StatusIcon {
    fn emit(&self, event: BackgroundEvent) {
        // Unbounded channel: the only failure is the UI having dropped the
        // receiver, in which case there is nothing left to notify.
        let _ = self.tx.try_send(event);
    }
}

impl Tray for StatusIcon {
    fn id(&self) -> String {
        self.id.clone()
    }

    fn icon_name(&self) -> String {
        self.icon_name.clone()
    }

    fn title(&self) -> String {
        self.title.clone()
    }

    /// Left-click on the icon: bring the window forward.
    fn activate(&mut self, _x: i32, _y: i32) {
        self.emit(BackgroundEvent::Show);
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::StandardItem;

        vec![
            StandardItem {
                label: "Show".into(),
                activate: Box::new(|this: &mut Self| this.emit(BackgroundEvent::Show)),
                ..Default::default()
            }
            .into(),
            ksni::MenuItem::Separator,
            StandardItem {
                label: "Quit".into(),
                activate: Box::new(|this: &mut Self| this.emit(BackgroundEvent::Quit)),
                ..Default::default()
            }
            .into(),
        ]
    }
}

/// Registers a status-notifier icon on the session bus and returns a receiver of
/// the user's [`BackgroundEvent`]s.
///
/// `app_id` doubles as the tray item id and themed icon name, so it should match
/// the application id used elsewhere (and an icon installed under that name in
/// the icon theme). The icon is driven on the shared runtime and lives for the
/// rest of the process; if registration fails (e.g. no status-notifier host is
/// running) the error is logged and the returned channel simply never emits.
pub fn start_status_icon(app_id: &str, title: &str) -> Receiver<BackgroundEvent> {
    let (tx, rx) = async_channel::unbounded();
    let icon = StatusIcon {
        id: app_id.to_owned(),
        icon_name: "folder-publicshare-symbolic".to_string(),
        title: title.to_owned(),
        tx,
    };

    crate::runtime().spawn(async move {
        match icon.spawn().await {
            // Hold the handle for the process lifetime: dropping it would
            // unregister the icon. We never update it, so just park here.
            Ok(_handle) => std::future::pending::<()>().await,
            Err(err) => eprintln!("failed to register status icon: {err}"),
        }
    });

    rx
}

/// Asks the xdg background portal to let the app keep running once its windows
/// are closed, optionally registering an autostart entry that relaunches it with
/// `command`.
///
/// Returns whether the portal granted background running. On desktops without
/// the portal the request errors out; callers can treat that as "not granted"
/// and fall back to plain `hold()` behaviour. The portal call is driven on the
/// shared runtime so its zbus/tokio machinery has a reactor to run on.
pub async fn request_background(reason: String, command: Vec<String>) -> AppResult<bool> {
    crate::spawn_on_runtime(async move {
        use ashpd::desktop::background::Background;

        let response = Background::request()
            .reason(reason.as_str())
            .auto_start(true)
            .command(&command)
            .dbus_activatable(false)
            .send()
            .await?
            .response()?;

        Ok(response.run_in_background())
    })
    .await
}
