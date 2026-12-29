//! Spike for decision 0031 (10.4.1): one new-mail notification through the
//! freedesktop `org.freedesktop.Notifications` interface, called with the
//! `zbus` the app already has, and what the server reports back: a click on
//! the body (`default`), the "Open message" action, or the close.
//!
//! Run with `cargo run -p mrvmail-desktop --example notify_spike`, then click
//! the notification within 20 s.
use std::collections::HashMap;

use futures_util::{Stream, StreamExt};
use zbus::zvariant::Value;
use zbus::{Connection, Message, Proxy};

const NAME: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";

fn main() -> zbus::Result<()> {
    tauri::async_runtime::block_on(spike())
}

async fn spike() -> zbus::Result<()> {
    let conn = Connection::session().await?;
    let proxy = Proxy::new(&conn, NAME, PATH, NAME).await?;
    describe_server(&proxy).await?;
    let mut clicks = proxy.receive_signal("ActionInvoked").await?;
    let mut closes = proxy.receive_signal("NotificationClosed").await?;
    println!("shown as id {}", show(&proxy).await?);
    report(&mut clicks, &mut closes).await
}

/// Prints the first click or close the server reports.
async fn report(
    clicks: &mut (impl Stream<Item = Message> + Unpin),
    closes: &mut (impl Stream<Item = Message> + Unpin),
) -> zbus::Result<()> {
    tokio::select! {
        Some(signal) = clicks.next() => println!("action: {:?}", signal.body().deserialize::<(u32, String)>()?),
        Some(signal) = closes.next() => println!("closed: {:?}", signal.body().deserialize::<(u32, u32)>()?),
    }
    Ok(())
}

async fn describe_server(proxy: &Proxy<'_>) -> zbus::Result<()> {
    let info: (String, String, String, String) = proxy.call("GetServerInformation", &()).await?;
    let caps: Vec<String> = proxy.call("GetCapabilities", &()).await?;
    println!("server: {info:?}\ncapabilities: {caps:?}");
    Ok(())
}

async fn show(proxy: &Proxy<'_>) -> zbus::Result<u32> {
    let hints: HashMap<&str, Value<'_>> = HashMap::from([
        ("category", Value::from("email.arrived")),
        ("sound-name", Value::from("message-new-email")),
        ("desktop-entry", Value::from("mrvmail")),
    ]);
    let actions = ["default", "Open", "open", "Open message"];
    let body = "Ada Lovelace — Notes on the engine\nThe analytical engine weaves algebraic…";
    let args = (
        "mrvmail",
        0u32,
        "mail-unread",
        "Work: 1 new message",
        body,
        &actions[..],
        hints,
        20_000i32,
    );
    proxy.call("Notify", &args).await
}
