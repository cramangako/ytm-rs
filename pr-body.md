In full screen, the close arrow and the ⋯ menu stayed up over the cover and lyrics for good. Now they fade out once nothing has moved for 2.5 seconds, as the pointer does, and come back as soon as the mouse moves or a key is pressed.

Fixes #1265

### Kind

- [ ] Fix: something was broken and now works as intended
- [x] New or changed: a feature, or a change to how something looks or works

### Changes

- **Full screen's header hides in every theme** (`body` and the new `header_quiet` in `src/ui/nowplaying.rs`). It only did in themes with `header_autohide`. Those still slide it away, now fading too. The wait is the pointer's own (`pointer_hide::STILL_SECS`).
- **It stays while it's in use**: the pointer or keyboard focus is on it, or a menu is open. The pointer stays with it.
- **Once gone, its buttons are gone too**, so a tap where the arrow was brings it back rather than closing Now playing.
- The Song/Video switch is part of the header, so it goes and comes back with it.
- A test for when it leaves, comes back and stays.

### Checked

- [x] `cargo clippy --locked --all-targets -- -D warnings`
- [x] `cargo test --locked`: 1978 passed, 0 failed, 53 ignored, on main at 7b8b6f0 with this change. One test needs `localhost.` to resolve, which it didn't on the test machine, so I added it to the hosts file.
- Ran the app on: Linux (Ubuntu 24.04, X11 with Openbox, on a virtual display)
- Account: signed out
- What I tried in full screen, with main beside it for the first three:
  - Left the mouse still: the arrow and ⋯ go. On main they stay. Moving the mouse, or pressing a key, brings them back.
  - Rested the pointer on ⋯, then opened its menu and moved away: they stay until the menu closes, then go.
  - Tabbed to the arrow while it was hidden: it comes back with focus and stays, and Enter closes Now playing.
  - Pressed and let go where the hidden arrow was: it only comes back. A click after that closes Now playing.
  - A theme with `header_autohide`: it still slides.
  - In a window, they stay as before.

### Screenshots

The mouse still for 3 seconds or more, before and after:

![Full screen with the close arrow and the menu still up](https://raw.githubusercontent.com/cramangako/ytm-rs/dea53b016ed12bb70a5fc1d7b87c5297a8f93ea8/fullscreen-idle-before.png)

![The same, without them](https://raw.githubusercontent.com/cramangako/ytm-rs/dea53b016ed12bb70a5fc1d7b87c5297a8f93ea8/fullscreen-idle-after.png)

The cover is blank and the lyrics don't load because the test machine can't reach YouTube.

### Not covered

- They go while a song is paused too, as the pointer does. The controls on the cover stay up then.
- Not tried: a song that's playing, the Song/Video switch (it needs a music video), a real touch screen, a signed-in account, Wayland, Windows and macOS.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
