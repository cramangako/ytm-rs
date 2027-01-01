People who share a computer can each have their own Aeri: Settings › Account has a **Profiles** section to add, rename, switch and delete local profiles. Each one has its own settings, sign-ins, queue and listening history, so one person's plays don't end up in another's Last.fm or recommendations.

Refs #1121

### Kind

- [ ] Fix: something was broken and now works as intended
- [x] New or changed: a feature, or a change to how something looks or works

### Changes

- **Each profile has its own data folder** (`src/profiles.rs`). `data_dir()` is now the open profile's folder, so everything kept there is separate, scrobbles waiting to be sent included. Sign-ins were already saved per data folder.
- **What there is now becomes the first profile and stays where it is.** The others are in `profiles` in the data folder, and `profiles.json` lists them. Nothing is written until a profile is added or renamed.
- **Switching restarts Aeri**, which then opens the profile used last. One profile is open at a time, and opening Aeri again still brings up the window that's there.
- **Deleting a profile asks first**, then removes its folder and its sign-ins in the credential store. If the app closes before that's done, it finishes at the next launch. Downloaded songs stay. The first profile and the open one can't be deleted.
- **Profiles aren't locked**, and the section says so: anyone using the computer can switch to any of them.
- Two things are shared. Sing's models are downloaded once for all profiles. And with more than one profile, Aeri doesn't offer to move the downloads from the `ytm-rs` folder, as the other profiles would still look for their songs there.
- A line in the README.

### Checked

- [x] `cargo clippy --locked --all-targets -- -D warnings`
- [x] `cargo test --locked`: 2550 passed, 0 failed, 56 ignored. 13 are new, for the profiles. One older test needs `localhost.` to resolve, which it didn't on the test machine, so I added it to the hosts file.
- Ran the app on: Linux (Ubuntu 24.04, X11, on a virtual display)
- Account: signed out, with a made-up saved ListenBrainz login in each profile
- What I tried, with real clicks and keys:
  - Added a profile, switched to it and back: each kept its own ListenBrainz login, queue and "Keep the window on top".
  - Quit and opened Aeri again: it's in the profile used last. Opened it a second time while running: still one copy.
  - Renamed and deleted a profile, and canceled a delete.
  - With the normal data folder, the portable one and `YTM_DATA_DIR`.
  - A damaged `profiles.json`: the first profile opens and the file is kept as `profiles.json.bad`. A list that can't be saved: it says so and nothing changes.
  - The settings search, a 40-character name and the app's smallest window.
  - After merging the latest `main`: the section, its menu and windows, and a switch again.

### Screenshots

Before and after:

![Settings › Account with only the sign-in](https://raw.githubusercontent.com/cramangako/ytm-rs/e479768577fe6efd14471ff15411fca873511a88/profiles-before.png)

![The same with the Profiles section, listing Alex and Sam](https://raw.githubusercontent.com/cramangako/ytm-rs/e479768577fe6efd14471ff15411fca873511a88/profiles-after.png)

![The windows to name a new profile and to delete one](https://raw.githubusercontent.com/cramangako/ytm-rs/e479768577fe6efd14471ff15411fca873511a88/profiles-dialogs.png)

### Not covered

- Switching from the avatar menu and asking who's listening at startup, both from the issue. They could come after this.
- Not tried: real Google and Last.fm sign-ins, a system keyring (the test machine has none, so sign-ins were in files), Wayland, Windows and macOS.
- "Open when you sign in" is one entry for the whole computer, so it opens the profile used last, but each profile shows its own setting for it.
- Clear history only clears the open profile's, while its text says every play noted on this computer.
- yt-dlp and Node.js are downloaded again for each profile that needs them.
- The new text is in English until it's translated.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
