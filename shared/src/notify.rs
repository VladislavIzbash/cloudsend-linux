//! Toolkit-agnostic desktop notifications for incoming and completed transfers.
//!
//! Like [`background`](crate::background), this depends on no UI toolkit: it
//! talks to the freedesktop notification daemon directly (via notify-rust over
//! zbus) and reports the user's button presses as [`TransferDecision`]s over an
//! async channel the UI loop polls.
//!
//! Using the raw `org.freedesktop.Notifications` interface, rather than a
//! GNotification, is deliberate: a button press comes back as a D-Bus signal to
//! this already-running process, so the desktop never tries to "activate" the
//! app and so never shows launch feedback (the spinning-cursor) for a click that
//! opens no window.

use std::path::{Path, PathBuf};

use async_channel::{Receiver, Sender};
use notify_rust::{Hint, Notification, Timeout, Urgency};
use uuid::Uuid;

use crate::format_size;

/// What the user chose on an incoming-file notification. The UI maps
/// [`Accept`](Self::Accept) to starting the download and [`Reject`](Self::Reject)
/// to rejecting the transfer; dismissing the notification counts as a reject.
pub enum TransferDecision {
    Accept {
        transfer_uuid: Uuid,
        filename: String,
        file_size: u64,
    },
    Reject {
        transfer_uuid: Uuid,
    },
}

/// Posts desktop notifications and forwards the user's responses. It is just a
/// channel sender, so it is cloned freely; every response arrives on the single
/// [`Receiver`] returned by [`start`].
#[derive(Clone)]
pub struct Notifier {
    tx: Sender<TransferDecision>,
}

/// Creates a [`Notifier`] and the receiver of the [`TransferDecision`]s its
/// incoming notifications produce.
pub fn start() -> (Notifier, Receiver<TransferDecision>) {
    let (tx, rx) = async_channel::unbounded();
    (Notifier { tx }, rx)
}

impl Notifier {
    /// Posts the incoming-file notification with Accept/Reject buttons. It never
    /// times out, so it stays until the user answers; when they do (or dismiss
    /// it) the matching [`TransferDecision`] is sent on the channel.
    pub fn notify_incoming(
        &self,
        transfer_uuid: Uuid,
        sender_name: &str,
        filename: &str,
        file_size: u64,
    ) {
        let tx = self.tx.clone();
        let body = format!(
            "{sender_name} wants to send {filename} ({})",
            format_size(file_size),
        );
        let filename = filename.to_owned();

        // notify-rust's show()/wait_for_action are blocking (they drive a zbus
        // connection inline), so run them on the runtime's blocking pool rather
        // than tying up an async worker until the user reacts.
        crate::runtime().spawn_blocking(move || {
            let handle = Notification::new()
                .summary("Incoming file")
                .body(&body)
                .appname("Cloudsend")
                .icon("document-send")
                .action("accept", "Accept")
                .action("reject", "Reject")
                // Critical + Never so the banner stays put until the user
                // answers: GNOME (and most daemons) won't auto-expire a critical
                // notification, where a normal one slides away after a few
                // seconds even with no timeout — losing the Accept/Reject buttons.
                .hint(Hint::Urgency(Urgency::Critical))
                .timeout(Timeout::Never)
                .show();

            let handle = match handle {
                Ok(handle) => handle,
                Err(err) => {
                    eprintln!("failed to show incoming notification: {err}");
                    return;
                }
            };

            // Fires once with the chosen action key, or "__closed" if dismissed.
            handle.wait_for_action(|action| {
                let decision = match action {
                    "accept" => TransferDecision::Accept {
                        transfer_uuid,
                        filename,
                        file_size,
                    },
                    // An explicit reject, or the notification being dismissed.
                    _ => TransferDecision::Reject { transfer_uuid },
                };
                let _ = tx.send_blocking(decision);
            });
        });
    }

    /// Posts the transfer-complete notification with an Open button that opens
    /// the saved file in its default application. Self-contained: opening is
    /// handled here, so it needs nothing from the channel.
    pub fn notify_completed(&self, path: PathBuf) {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();

        crate::runtime().spawn_blocking(move || {
            let handle = Notification::new()
                .summary("File received")
                .body(&name)
                .appname("Cloudsend")
                .icon("document-send")
                .action("open", "Open")
                // Give the user a reasonable window to hit Open before the
                // banner slides away. Honoured by most daemons; GNOME may clamp
                // it to its own banner policy and keep it in the list regardless.
                .timeout(Timeout::Milliseconds(10_000))
                .show();

            let handle = match handle {
                Ok(handle) => handle,
                Err(err) => {
                    eprintln!("failed to show completion notification: {err}");
                    return;
                }
            };

            handle.wait_for_action(|action| {
                if action == "open"
                    && let Err(err) = open_file(&path)
                {
                    eprintln!("failed to open received file: {err}");
                }
            });
        });
    }
}

/// Opens `path` in the user's default application via `xdg-open`.
fn open_file(path: &Path) -> std::io::Result<()> {
    std::process::Command::new("xdg-open")
        .arg(path)
        .spawn()
        .map(|_| ())
}
