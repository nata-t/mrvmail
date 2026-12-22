# Run it

## In the browser, no Rust needed

```bash
just dev-web
```

Open <http://localhost:1420/?accounts=none> (the port Vite prints): the
mock transport starts without accounts, so the welcome screen shows. Choose
**Add email account** and try the scripted addresses
(`mock-account-setup.fixtures.ts`):

| Type | What happens |
|---|---|
| `ada@mrv.test` (any address) | Found in the ISPDB; any password but `wrong` signs in |
| the password `wrong` | The login is refused, with its explanation |
| `nobody@example.invalid` | Guessing probes a few hosts, then "Couldn't find settings" and the manual form; **Re-test** with typed hosts finds them |
| `selfsigned@mrv.test` | The certificate dialog, with a fingerprint to trust |

Without `?accounts=none` the demo accounts load and the sidebar shows them
under **Accounts**, with **Add account** below.
Click one to open its settings: change "Check for new messages every",
edit a server (a host ending in `.invalid` fails the check and keeps the
old values), change the password, or **Remove account…**.

![The welcome screen](images/welcome.png)

## In the desktop app, against a real server

```bash
just dovecot-up
MRV_DATA_DIR=./.devdata/phase-06 just dev
```

With an empty data folder the welcome screen shows. Add `alice@mrv.test`:
nothing is published for `mrv.test`, so choose **Configure manually** and
enter `127.0.0.1`, port `10993`, SSL/TLS for incoming, and `127.0.0.1`,
port `10587`, STARTTLS for outgoing. **Continue**, type the password from
`tools/docker/dovecot/users`, trust the self-signed certificate after
comparing its fingerprint, and the account is saved: the password in the
system keychain (`secret-tool search --all service mrvmail 2>/dev/null | grep -v '^secret ='`), the servers in the
database.

From a terminal, `cargo run -p mrv-cli -- account discover someone@posteo.de --json`
prints what the lookup finds for a real provider.

Then open **Settings → Accounts** (or click the account in the sidebar),
set "Check for new messages every" to 5 minutes, try a wrong port (saving
signs in first, shows why it failed and keeps the old port), and remove
the account with "Also remove the saved password" checked: the sidebar
entry goes, and `secret-tool search --all service mrvmail 2>/dev/null | grep -v '^secret ='` finds nothing.
