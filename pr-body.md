On Linux, a firewall such as ufw can turn a phone away while pairing with Aeri Link: the computer is in the phone's list, but connecting to it fails, and nothing on the computer says why. The pairing window now says a firewall may be blocking it, and which TCP port to allow.

Refs #1572

### Kind

- [ ] Fix: something was broken and now works as intended
- [x] New or changed: a feature, or a change to how something looks or works

### Changes

- **The pairing window names the port to allow**, on Linux only (`firewall_note` in `src/ui/dialogs.rs`). It's the port Aeri is listening on (`Link::port` in `src/aerilink.rs`), which is another one when 26541 is taken.
- **The README's Linux section has the commands** for ufw and firewalld. Aeri doesn't change the firewall or ask for root.
- Tests for the port that's told, and for how it's written.

### Checked

- [x] `cargo clippy --locked --all-targets -- -D warnings`
- [x] `cargo test --locked`: 2412 passed, 0 failed, 55 ignored. One test needs `localhost.` to resolve, which it didn't on the test machine, so I added it to the hosts file.
- Ran the app on: Linux (Ubuntu 24.04, X11, on a virtual display)
- Account: signed out
- What I tried, with the app in one network namespace and a plain TCP connection from another in the phone's place:
  - ufw on, incoming denied: the connection to 26541 is blocked. After the README's command, it connects.
  - The same with firewalld, in its public zone.
  - Something else on 26541: the window names the port Aeri took instead, the same one `ss` shows.
  - The window at the app's smallest size, and once the code has run out: it all fits.

### Screenshots

Before and after:

![The pairing window with the code and the address](https://raw.githubusercontent.com/cramangako/ytm-rs/29f5907d989583483f7c7128cf7f9ac63c739763/pairing-before.png)

![The same, with a line on the firewall and port 26541](https://raw.githubusercontent.com/cramangako/ytm-rs/29f5907d989583483f7c7128cf7f9ac63c739763/pairing-after.png)

### Not covered

- The issue also asks for ufw and firewalld profiles in the Linux packages. That could be a pull request of its own.
- The phone's "Couldn't reach" message isn't in this repository, so it doesn't name the port yet.
- Not tried: pairing a real phone, Wayland, Windows and macOS (the note doesn't show on those two).
- The new line is in English until it's translated.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
