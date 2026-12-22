Songs on Home come without a length, so one added with Play next or Add to queue had a blank length in Up next, even when the app already knew it. It now takes the length from the downloads, the queue, or a recently opened album or playlist, with no extra requests.

Fixes #1182

### Kind

- [x] Fix: something was broken and now works as intended
- [ ] New or changed: a feature, or a change to how something looks or works

### Changes

- **A song queued without a length gets the one the app already has** (`host_entry` in `src/ui/jam.rs`). Play next, Add to queue, a song dragged into Up next and a whole album or playlist all go through it, so one lookup covers them. A length the song came with is kept.
- **Where it looks**: `downloads::duration`, then the new `Queue::duration` (`src/ui/queue.rs`) and `Lists::duration` (`src/ui/lists.rs`). They match by the song's id, never by its title.
- A test for each of the two new lookups.

### Checked

- [x] `cargo clippy --locked --all-targets -- -D warnings`
- [x] `cargo test --locked`: 1874 passed, 0 failed, 53 ignored, on main at 6e67f0a with this change. One test needs `localhost.` to resolve, which it didn't on the test machine, so I added it to the hosts file.
- Ran the app on: Linux (Ubuntu 24.04, X11, on a virtual display)
- Account: signed out
- What I tried, with main and this change side by side on the live Home page:
  - Opened a song's album, went back to Home and added the song with Add to queue and with Play next. On main both rows are blank. Now both show 4:02, as the album does.
  - Added a song whose album I hadn't opened: still blank, also when the opened album has another artist's song of the same name.
- And with a made-up Home page and queue:
  - A song that's already in the queue, and one that's only in the downloads, get their length from a song row and from a Listen again card.
  - A song without a length, dragged from Library › Downloads into Up next, gets the queue's.

### Screenshots

| Before | After |
| --- | --- |
| ![Two songs added from Home without a length](https://raw.githubusercontent.com/cramangako/ytm-rs/55e5d8cf15f96ee13b4d0871d2fe7d02c48a0ac6/queue-length-before.png) | ![The same two songs show 4:02](https://raw.githubusercontent.com/cramangako/ytm-rs/55e5d8cf15f96ee13b4d0871d2fe7d02c48a0ac6/queue-length-after.png) |

The covers are blank because the test machine couldn't load images.

### Not covered

- A song whose length the app hasn't seen still shows none. Looking it up would take a request.
- In a jam, a song a guest adds still comes in as the guest's app sent it.
- Not tried: sound (the test machine can't reach YouTube's audio servers), a signed-in account, Windows and macOS.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_011tX6Bv3dWGDuijip753oHo
