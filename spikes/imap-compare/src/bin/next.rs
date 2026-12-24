//! The spike session through imap-codec + imap-next (sans-IO).
use std::num::{NonZeroU32, NonZeroU64};
use std::time::{Duration, Instant};

use anyhow::{Result, bail};
use imap_compare::next_driver::Driver;
use imap_compare::tls::{self, PASSWORD, USER};
use imap_next::client::{Client, Event, Options};
use imap_next::imap_types::command::{Command, CommandBody, FetchModifier, SelectParameter};
use imap_next::imap_types::core::{Literal, LiteralMode, Tag, Vec1};
use imap_next::imap_types::extensions::compress::CompressionAlgorithm;
use imap_next::imap_types::extensions::enable::CapabilityEnable;
use imap_next::imap_types::fetch::{MacroOrMessageDataItemNames, MessageDataItemName};
use imap_next::imap_types::flag::{Flag, StoreType, StoreResponse};
use imap_next::imap_types::mailbox::Mailbox;
use imap_next::imap_types::response::{Code, Data, Status, StatusKind};
use imap_next::imap_types::status::{StatusDataItem, StatusDataItemName};
use imap_next::imap_types::extensions::binary::LiteralOrLiteral8;

struct Session {
    client: Client,
    driver: Driver,
    tags: u32,
    data: Vec<Data<'static>>,
}

impl Session {
    fn tag(&mut self) -> Tag<'static> {
        self.tags += 1;
        Tag::unvalidated(format!("n{}", self.tags))
    }

    /// Send one command and collect untagged data until its tagged status.
    async fn run(&mut self, body: CommandBody<'static>) -> Result<Status<'static>> {
        let tag = self.tag();
        let name = body.name();
        self.client.enqueue_command(Command { tag: tag.clone(), body });
        self.data.clear();
        loop {
            match self.driver.next(&mut self.client).await? {
                Event::DataReceived { data } => self.data.push(data),
                Event::StatusReceived { status: Status::Tagged(tagged) } if tagged.tag == tag => {
                    println!("  {name}: {:?} {}", tagged.body.kind, tagged.body.text);
                    return Ok(Status::Tagged(tagged));
                }
                Event::CommandRejected { status, .. } => bail!("{name} rejected: {status:?}"),
                Event::StatusReceived { status } => println!("  untagged status: {status:?}"),
                Event::CommandSent { .. } => {}
                other => println!("  event: {other:?}"),
            }
        }
    }

    async fn ok(&mut self, body: CommandBody<'static>) -> Result<()> {
        let status = self.run(body).await?;
        if let Status::Tagged(tagged) = &status {
            if tagged.body.kind == StatusKind::Ok {
                return Ok(());
            }
        }
        bail!("not OK: {status:?}")
    }

    fn print_data(&self, limit: usize) {
        for data in self.data.iter().take(limit) {
            println!("    * {data:?}");
        }
        if self.data.len() > limit {
            println!("    … {} more", self.data.len() - limit);
        }
    }
}

async fn greet(driver: &mut Driver, client: &mut Client) -> Result<()> {
    match driver.next(client).await? {
        Event::GreetingReceived { greeting } => println!("greeting: {:?} {}", greeting.kind, greeting.text),
        other => bail!("expected a greeting, got {other:?}"),
    }
    Ok(())
}

fn message(n: u32) -> Vec<u8> {
    format!("From: spike@mrv.test\r\nTo: {USER}\r\nSubject: spike {n}\r\n\r\nbody {n}\r\n").into_bytes()
}

async fn append(session: &mut Session, n: u32, mode: LiteralMode) -> Result<()> {
    let mut literal = Literal::try_from(message(n))?;
    literal.set_mode(mode);
    let body = CommandBody::Append {
        mailbox: Mailbox::Inbox,
        flags: vec![],
        date: None,
        message: LiteralOrLiteral8::Literal(literal),
    };
    session.ok(body).await
}

/// Three new messages: one through a synchronizing literal, one through
/// LITERAL+, then `\Seen` on the first and the second expunged, so a
/// QRESYNC select from MODSEQ 1 has both FETCH and VANISHED to report.
async fn seed(session: &mut Session) -> Result<()> {
    append(session, 1, LiteralMode::Sync).await?;
    append(session, 2, LiteralMode::NonSync).await?;
    append(session, 3, LiteralMode::Sync).await?;
    session.ok(CommandBody::select(Mailbox::Inbox)?).await?;
    let last = session.data.iter().find_map(|d| match d { Data::Exists(n) => Some(*n), _ => None }).unwrap_or(3);
    let store = CommandBody::store(format!("{}", last - 2).as_str(), StoreType::Add, StoreResponse::Answer, vec![Flag::Seen], false)?;
    session.ok(store).await?;
    let delete = CommandBody::store(format!("{}", last - 1).as_str(), StoreType::Add, StoreResponse::Silent, vec![Flag::Deleted], false)?;
    session.ok(delete).await?;
    session.ok(CommandBody::Expunge).await?;
    session.print_data(5);
    session.ok(CommandBody::Unselect).await
}

async fn uid_validity(session: &mut Session) -> Result<NonZeroU32> {
    let items = vec![StatusDataItemName::UidValidity, StatusDataItemName::HighestModSeq];
    session.ok(CommandBody::status(Mailbox::Inbox, items)?).await?;
    session.print_data(3);
    for data in &session.data {
        if let Data::Status { items, .. } = data {
            for item in items.iter() {
                if let StatusDataItem::UidValidity(v) = item {
                    return Ok(*v);
                }
            }
        }
    }
    bail!("no UIDVALIDITY in STATUS")
}

async fn qresync(session: &mut Session) -> Result<()> {
    let enable = CommandBody::Enable { capabilities: Vec1::from(CapabilityEnable::try_from("QRESYNC")?) };
    session.ok(enable).await?;
    session.print_data(3);
    let uid_validity = uid_validity(session).await?;
    let select = CommandBody::Select {
        mailbox: Mailbox::Inbox,
        parameters: vec![SelectParameter::QResync {
            uid_validity,
            mod_sequence_value: NonZeroU64::MIN,
            known_uids: None,
            seq_match_data: None,
        }],
    };
    session.ok(select).await?;
    session.print_data(12);
    let fetch = CommandBody::Fetch {
        sequence_set: "1:*".try_into()?,
        macro_or_item_names: MacroOrMessageDataItemNames::MessageDataItemNames(vec![MessageDataItemName::Flags]),
        uid: true,
        modifiers: vec![FetchModifier::ChangedSince(NonZeroU64::MIN), FetchModifier::Vanished],
    };
    session.ok(fetch).await?;
    session.print_data(6);
    Ok(())
}

async fn idle(session: &mut Session, seconds: u64) -> Result<()> {
    let tag = session.tag();
    session.client.enqueue_command(Command { tag: tag.clone(), body: CommandBody::Idle });
    let started = Instant::now();
    let deadline = tokio::time::sleep(Duration::from_secs(seconds));
    tokio::pin!(deadline);
    loop {
        tokio::select! {
            event = session.driver.next(&mut session.client) => match event? {
                Event::IdleAccepted { .. } => println!("  IDLE accepted"),
                Event::IdleDoneSent { .. } => println!("  DONE sent after {:?}", started.elapsed()),
                Event::StatusReceived { status: Status::Tagged(t) } if t.tag == tag => {
                    println!("  IDLE: {:?}", t.body.kind);
                    return Ok(());
                }
                other => println!("  idle event: {other:?}"),
            },
            () = &mut deadline, if started.elapsed() < Duration::from_secs(seconds + 1) => {
                if session.client.set_idle_done().is_none() {
                    bail!("can't send DONE");
                }
                deadline.as_mut().reset(tokio::time::Instant::now() + Duration::from_secs(3600));
            }
        }
    }
}

async fn compress(session: &mut Session) -> Result<()> {
    session.ok(CommandBody::Compress { algorithm: CompressionAlgorithm::Deflate }).await?;
    session.driver.start_compression();
    let before = session.driver.bytes_on_wire;
    session.ok(CommandBody::Noop).await?;
    session.ok(CommandBody::list("", "*")?).await?;
    session.print_data(5);
    println!("  compressed NOOP + LIST: {} bytes on the wire", session.driver.bytes_on_wire - before);
    Ok(())
}

/// LIST-EXTENDED has no command type in imap-types 2.0.0-alpha.8: send it raw.
async fn list_extended(session: &mut Session) -> Result<()> {
    session.driver.write(b"raw1 LIST \"\" \"*\" RETURN (SUBSCRIBED SPECIAL-USE)\r\n").await?;
    loop {
        match session.driver.next(&mut session.client).await? {
            Event::DataReceived { data } => println!("    * {data:?}"),
            Event::StatusReceived { status } => {
                println!("  raw LIST-EXTENDED: {status:?}");
                return Ok(());
            }
            other => println!("  event: {other:?}"),
        }
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let started = Instant::now();
    let mut driver = Driver::new(tls::connect().await?);
    let mut client = Client::new(Options::default());
    greet(&mut driver, &mut client).await?;
    let mut session = Session { client, driver, tags: 0, data: vec![] };
    session.ok(CommandBody::login(USER, PASSWORD)?).await?;
    session.ok(CommandBody::Capability).await?;
    session.print_data(1);
    let codes = session.data.len();
    println!("  ({codes} capability responses)");
    seed(&mut session).await?;
    qresync(&mut session).await?;
    list_extended(&mut session).await?;
    idle(&mut session, 5).await?;
    compress(&mut session).await?;
    session.ok(CommandBody::Logout).await.ok();
    let _ = Code::Alert;
    println!("next: finished in {:?}", started.elapsed());
    Ok(())
}
