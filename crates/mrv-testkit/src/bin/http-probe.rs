//! `http-probe <port>`: runs [`mrv_testkit::HttpProbe`] until killed, for the
//! desktop e2e tests (`GET /__count` reports the requests so far).

fn main() -> std::io::Result<()> {
    let port = std::env::args()
        .nth(1)
        .and_then(|p| p.parse().ok())
        .unwrap_or(47_321);
    let probe = mrv_testkit::HttpProbe::start(port)?;
    println!("http-probe listening on {}", probe.addr());
    loop {
        std::thread::park();
    }
}
