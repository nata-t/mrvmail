//! New-mail notices on the desktop (10.4.5) through the freedesktop
//! `org.freedesktop.Notifications` interface, called with `zbus` (decision
//! 0031). Each shown notice remembers its message, so a click can open it.
use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use mrv_core::NewMailNotice;
use mrv_types::MessageId;
use zbus::zvariant::Value;
use zbus::{Connection, Proxy};

const NAME: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";

/// What a shown notice is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    /// "Work: 1 new message": a click opens it.
    One(MessageId),
    /// "Work: 3 new messages": a click only brings the app forward.
    Several,
}

/// The session's notification server, and what each notice is about.
pub struct Notifier {
    pub(super) proxy: Proxy<'static>,
    /// Notification id → what it is about.
    shown: Mutex<HashMap<u32, Shown>>,
}

impl Notifier {
    /// Connects to the session bus.
    ///
    /// # Errors
    ///
    /// When there is no session bus or no notification server.
    pub async fn connect() -> zbus::Result<Self> {
        let conn = Connection::session().await?;
        let proxy = Proxy::new(&conn, NAME, PATH, NAME).await?;
        Ok(Self {
            proxy,
            shown: Mutex::new(HashMap::new()),
        })
    }

    // ANCHOR: show_notice
    /// Shows `notice`. A click on it (the `default` action) is reported as
    /// `ActionInvoked`; the server applies Do Not Disturb.
    ///
    /// # Errors
    ///
    /// When the notification server refuses the call.
    pub async fn show(&self, notice: &NewMailNotice) -> zbus::Result<()> {
        let mut hints: HashMap<&str, Value<'_>> = HashMap::from([
            ("category", Value::from("email.arrived")),
            ("desktop-entry", Value::from("mrvmail")),
        ]);
        // `mail.biff.play_sound` (10.4.6): the server plays the theme's
        // new-mail sound, once per notice, and stays quiet under Do Not Disturb.
        if notice.play_sound {
            hints.insert("sound-name", Value::from("message-new-email"));
        }
        // TODO(phase-11.8.6): mark-as-read and delete notification actions
        let actions = ["default", "Open"];
        let body = notice.body.as_str();
        let args = (
            "mrvmail",
            0u32,
            "mail-unread",
            notice.title.as_str(),
            body,
            &actions[..],
            hints,
            -1i32,
        );
        let id: u32 = self.proxy.call("Notify", &args).await?;
        let shown = notice.message.map_or(Shown::Several, Shown::One);
        self.lock().insert(id, shown);
        Ok(())
    }
    // ANCHOR_END: show_notice

    /// What notification `id` was about, once it was clicked or closed.
    pub(super) fn take(&self, id: u32) -> Option<Shown> {
        self.lock().remove(&id)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<u32, Shown>> {
        self.shown.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
