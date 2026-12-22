A playlist of 24 hours or more showed its total length in days and dropped the minutes, so one of 24 hr 45 min read "1 day". It now stays in hours and minutes: "24 hr, 45 min". Shorter lists and albums show what they did before.

Fixes #1243

### Kind

- [ ] Fix: something was broken and now works as intended
- [x] New or changed: a feature, or a change to how something looks or works

### Changes

- **Hours are the largest unit** (`collection_duration` in `src/ui/pages.rs`). The branch for days is gone, and its tests now expect hours and minutes from 24 hours up.
- **The messages for days are removed** (`ui-duration-days` and `ui-duration-days-hours` in `locales/en-US`, `ja-JP` and `ro-RO`). Nothing else used them, and the tests don't allow unused ones.
- **The Romanian plural test checks `sync-added` instead** (`src/i18n.rs`). It used `ui-duration-days`; the new message has the same plural rule, and the test keeps the same counts.

### Checked

- [x] `cargo clippy --locked --all-targets -- -D warnings`
- [x] `cargo test --locked`: 1894 passed, 0 failed, 53 ignored, on main at 54a8bcd with this change. One test needs `localhost.` to resolve, which it didn't on the test machine, so I added it to the hosts file.
- Ran the app on: Linux (Ubuntu 24.04, X11, on a virtual display)
- Account: signed out
- What I tried, with main and this change side by side: opened a made-up playlist (the test machine can't reach YouTube) at four lengths.

| Songs add up to | Before | After |
| --- | --- | --- |
| 1 hr 23 min 20 sec | 1 hr, 23 min | 1 hr, 23 min |
| 24 hr | 1 day | 24 hr |
| 24 hr 45 min | 1 day | 24 hr, 45 min |
| 27 hr 59 min 50 sec | 1 day, 3 hr | 27 hr, 59 min |

### Screenshots

Before:

![Playlist headers reading 1 day, 1 day, and 1 day, 3 hr](https://raw.githubusercontent.com/cramangako/ytm-rs/adc7ccce858609efde174faf43fa4f103c8d8089/collection-duration-before.png)

After:

![The same headers reading 24 hr, then 24 hr, 45 min, then 27 hr, 59 min](https://raw.githubusercontent.com/cramangako/ytm-rs/adc7ccce858609efde174faf43fa4f103c8d8089/collection-duration-after.png)

### Not covered

- Not tried: a real playlist, a signed-in account, the app in Japanese or Romanian, Windows and macOS.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
