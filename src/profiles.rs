//! Local profiles (Settings › Account › Profiles): each has a data folder of its own, and so
//! its own settings, sign-ins, queue and listening history. The first is the app's data
//! folder itself, so nothing moves when there's another; the others are in `profiles` in it.
//! Which there are and which one opens is in `profiles.json`, written at the first change.
//! One is open at a time, from launch to exit: switching restarts the app.

use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

const FILE: &str = "profiles.json";
const DIR: &str = "profiles";
/// The id of the first profile, whose folder is the app's data folder itself.
const FIRST: &str = "";
/// The most characters in a name.
const NAME_MAX: usize = 40;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    /// Empty: the first one, not named yet.
    pub name: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    /// The id of the one that opens at the next launch.
    open: String,
    list: Vec<Profile>,
    /// Ids of deleted ones whose folder may still be there.
    deleted: Vec<String>,
}

#[derive(Clone)]
pub struct Profiles {
    base: PathBuf,
    /// The id of the one this run has open.
    running: String,
    saved: Saved,
    /// The list is there but couldn't be read, so it isn't written over.
    unread: bool,
}

/// What the credential store keeps for a profile, by its names there (see `vault`): deleted
/// with it.
const SECRETS: &[&str] = &[
    crate::webmusic::VAULT,
    crate::lastfm::VAULT,
    crate::listenbrainz::VAULT,
    crate::transfer::VAULT,
    crate::sources::VAULT,
    crate::proxy::VAULT,
    crate::dns::VAULT,
    crate::aerilink::VAULT,
    crate::aerilink::SOURCES_VAULT,
];

/// The profiles as this run started.
pub fn at_launch() -> &'static Profiles {
    static AT_LAUNCH: OnceLock<Profiles> = OnceLock::new();
    AT_LAUNCH.get_or_init(|| Profiles::load(&crate::base_dir()))
}

impl Profiles {
    pub fn load(base: &Path) -> Self {
        let path = base.join(FILE);
        let (mut saved, unread) = match std::fs::read(&path) {
            Ok(bytes) => {
                let saved = serde_json::from_slice(&bytes).unwrap_or_else(|e| {
                    // Kept aside: the next change would write over the only record of the others.
                    log::warn!("the list of profiles is damaged, opening the first one: {e}");
                    let _ = std::fs::rename(&path, path.with_extension("json.bad"));
                    Saved::default()
                });
                (saved, false)
            }
            Err(e) => (Saved::default(), e.kind() != io::ErrorKind::NotFound),
        };
        // An id is a folder's name, so none may lead out of `profiles`.
        let named = |id: &str| !id.is_empty() && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit());
        let mut seen = HashSet::new();
        saved.list.retain(|p| (p.id == FIRST || named(&p.id)) && seen.insert(p.id.clone()));
        if !seen.contains(FIRST) {
            saved.list.insert(0, Profile { id: FIRST.to_owned(), name: String::new() });
        }
        saved.deleted.retain(|id| named(id) && !seen.contains(id) && folder(base, id).exists());
        if !saved.list.iter().any(|p| p.id == saved.open) {
            saved.open = FIRST.to_owned();
        }
        Self { base: base.to_owned(), running: saved.open.clone(), saved, unread }
    }

    /// Every profile, the first one first.
    pub fn list(&self) -> &[Profile] {
        &self.saved.list
    }

    pub fn is_running(&self, id: &str) -> bool {
        self.running == id
    }

    /// The data folder of the one this run has open.
    pub fn data_dir(&self) -> PathBuf {
        folder(&self.base, &self.running)
    }

    /// Add one, with nothing in it yet.
    pub fn add(&mut self, name: &str) -> io::Result<()> {
        let name = given_name(name)?;
        // Not one there was before: the credential store may still have something of its.
        let mut at = crate::unix_ms();
        while folder(&self.base, &format!("{at:x}")).exists() {
            at += 1;
        }
        let id = format!("{at:x}");
        let dir = folder(&self.base, &id);
        std::fs::create_dir_all(&dir)?;
        self.change(|s| s.list.push(Profile { id, name })).inspect_err(|_| {
            let _ = std::fs::remove_dir(&dir);
        })
    }

    pub fn rename(&mut self, id: &str, name: &str) -> io::Result<()> {
        let name = given_name(name)?;
        let at = self.find(id)?;
        self.change(|s| s.list[at].name = name)
    }

    /// Have the next launch open this one. This run goes on with its own.
    pub fn open_next(&mut self, id: &str) -> io::Result<()> {
        self.find(id)?;
        self.change(|s| s.open = id.to_owned())
    }

    /// Not the first, whose folder has the others in it, nor the one that's open.
    pub fn can_delete(&self, id: &str) -> bool {
        id != FIRST && !self.is_running(id)
    }

    /// Take one off the list. What it kept goes with [`Self::erase_deleted`].
    pub fn delete(&mut self, id: &str) -> io::Result<()> {
        let at = self.find(id)?;
        if !self.can_delete(id) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let running = self.running.clone();
        self.change(|s| {
            let gone = s.list.remove(at).id;
            if s.open == gone {
                s.open = running;
            }
            s.deleted.push(gone);
        })
    }

    /// Erase what the deleted ones kept: their folders, and their sign-ins in the credential
    /// store. Disk work, which may take a while; what the app closes on is done at the next
    /// launch.
    pub fn erase_deleted(&self) {
        for id in &self.saved.deleted {
            let dir = folder(&self.base, id);
            for name in SECRETS {
                crate::vault::delete(name, &dir);
            }
            // Last, as it being there is what says there's more to do.
            if let Err(e) = std::fs::remove_dir_all(&dir)
                && e.kind() != io::ErrorKind::NotFound
            {
                log::warn!("couldn't erase all of a deleted profile: {e}");
            }
        }
    }

    fn find(&self, id: &str) -> io::Result<usize> {
        self.saved.list.iter().position(|p| p.id == id).ok_or_else(|| io::ErrorKind::NotFound.into())
    }

    /// Make a change once it's saved, so the list never shows what the next launch won't have.
    fn change(&mut self, change: impl FnOnce(&mut Saved)) -> io::Result<()> {
        if self.unread {
            return Err(io::Error::other("the list couldn't be read when the app started"));
        }
        let mut to = self.saved.clone();
        change(&mut to);
        crate::cache::write_atomic(&self.base.join(FILE), &serde_json::to_vec_pretty(&to)?)?;
        self.saved = to;
        Ok(())
    }
}

fn folder(base: &Path, id: &str) -> PathBuf {
    if id == FIRST { base.to_owned() } else { base.join(DIR).join(id) }
}

/// A name as it's kept: one line, and a short one. Empty when there's nothing in it.
pub fn clean_name(name: &str) -> String {
    let line = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let short: String = line.chars().filter(|c| !c.is_control()).take(NAME_MAX).collect();
    short.trim_end().to_owned()
}

fn given_name(name: &str) -> io::Result<String> {
    Some(clean_name(name)).filter(|n| !n.is_empty()).ok_or_else(|| io::ErrorKind::InvalidInput.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A data folder for one test, gone with it.
    struct Base(PathBuf);

    impl Base {
        fn new(test: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("ytm-rs-profiles-{test}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn load(&self) -> Profiles {
            Profiles::load(&self.0)
        }

        /// With a second profile of this name: the profiles, and its id.
        fn with(&self, name: &str) -> (Profiles, String) {
            let mut p = self.load();
            p.add(name).unwrap();
            let id = p.list().last().expect("a profile was added").id.clone();
            (p, id)
        }
    }

    impl Drop for Base {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn names(p: &Profiles) -> Vec<&str> {
        p.list().iter().map(|p| p.name.as_str()).collect()
    }

    #[test]
    fn what_there_was_is_the_first_profile_and_stays_where_it_is() {
        let base = Base::new("first");
        std::fs::write(base.0.join("app.ron"), "settings").unwrap();
        let p = base.load();
        assert_eq!(p.list(), [Profile { id: String::new(), name: String::new() }]);
        assert!(p.is_running(FIRST));
        assert_eq!(p.data_dir(), base.0);
        // Nothing is written until something changes.
        assert_eq!(std::fs::read_dir(&base.0).unwrap().count(), 1);
    }

    #[test]
    fn an_added_profile_has_an_empty_folder_of_its_own() {
        let base = Base::new("add");
        let (mut p, one) = base.with("Sam");
        p.add("Alex").unwrap();
        let p = base.load();
        assert_eq!(names(&p), ["", "Sam", "Alex"]);
        let two = &p.list()[2].id;
        assert_ne!(&one, two);
        for id in [&one, two] {
            assert_eq!(std::fs::read_dir(base.0.join(DIR).join(id)).unwrap().count(), 0);
        }
        // The one that was open still is.
        assert!(p.is_running(FIRST) && p.data_dir() == base.0);
    }

    #[test]
    fn a_switch_is_for_the_next_launch() {
        let base = Base::new("switch");
        let (mut p, id) = base.with("Sam");
        p.open_next(&id).unwrap();
        // What this run saves as it closes still goes where it was read from.
        assert!(p.is_running(FIRST) && p.data_dir() == base.0);
        let mut p = base.load();
        assert!(p.is_running(&id));
        assert_eq!(p.data_dir(), base.0.join(DIR).join(&id));
        p.open_next(FIRST).unwrap();
        assert_eq!(base.load().data_dir(), base.0);
        // Not to one there isn't.
        assert!(p.open_next("nobody").is_err());
        assert_eq!(base.load().data_dir(), base.0);
    }

    #[test]
    fn any_profile_can_be_renamed() {
        let base = Base::new("rename");
        let (mut p, id) = base.with("Sam");
        p.rename(FIRST, "  Alex\n").unwrap();
        p.rename(&id, "Robin").unwrap();
        assert_eq!(names(&base.load()), ["Alex", "Robin"]);
        // A blank name changes nothing, and adds nothing.
        assert!(p.rename(&id, "  ").is_err() && p.add(" \t").is_err());
        assert_eq!(names(&base.load()), ["Alex", "Robin"]);
    }

    #[test]
    fn a_name_is_one_short_line() {
        assert_eq!(clean_name("  Sam \n"), "Sam");
        assert_eq!(clean_name("Sam\nand\tAlex"), "Sam and Alex");
        assert_eq!(clean_name(&"é".repeat(200)), "é".repeat(NAME_MAX));
        assert_eq!(clean_name(&format!("{} b", "a".repeat(NAME_MAX - 1))), "a".repeat(NAME_MAX - 1));
    }

    #[test]
    fn a_deleted_profile_leaves_nothing_behind() {
        let base = Base::new("delete");
        let (mut p, gone) = base.with("Sam");
        p.add("Alex").unwrap();
        let kept = p.list()[2].id.clone();
        let dir = |id: &str| if id.is_empty() { base.0.clone() } else { base.0.join(DIR).join(id) };
        for id in [FIRST, &gone, &kept] {
            std::fs::write(dir(id).join("app.ron"), "settings").unwrap();
            for name in SECRETS {
                crate::vault::set(name, &dir(id), b"signed in").unwrap();
            }
        }
        p.delete(&gone).unwrap();
        p.erase_deleted();
        assert_eq!(names(&base.load()), ["", "Alex"]);
        assert!(!dir(&gone).exists());
        for name in SECRETS {
            assert!(crate::vault::get(name, &dir(&gone)).is_none(), "{name} is still saved");
        }
        // The others keep all of theirs.
        for id in [FIRST, &kept] {
            assert!(dir(id).join("app.ron").exists());
            for name in SECRETS {
                assert_eq!(crate::vault::get(name, &dir(id)).as_deref(), Some(&b"signed in"[..]), "{name}");
                crate::vault::delete(name, &dir(id));
            }
        }
    }

    #[test]
    fn the_first_and_the_open_profile_cant_be_deleted() {
        let base = Base::new("keep");
        let (mut p, id) = base.with("Sam");
        assert!(p.delete(FIRST).is_err());
        p.open_next(&id).unwrap();
        let mut p = base.load();
        assert!(p.delete(&id).is_err() && p.delete(FIRST).is_err() && p.delete("nobody").is_err());
        p.erase_deleted();
        assert!(base.load().data_dir().is_dir());
        assert_eq!(names(&base.load()), ["", "Sam"]);
    }

    /// One picked for the next launch, then deleted before it: the first one opens.
    #[test]
    fn a_deleted_profile_doesnt_open() {
        let base = Base::new("deleted-next");
        let (mut p, id) = base.with("Sam");
        p.open_next(&id).unwrap();
        p.delete(&id).unwrap();
        assert!(base.load().is_running(FIRST));
    }

    #[test]
    fn a_delete_cut_short_is_finished_at_the_next_launch() {
        let base = Base::new("cut-short");
        let (mut p, id) = base.with("Sam");
        let dir = base.0.join(DIR).join(&id);
        std::fs::write(dir.join("app.ron"), "settings").unwrap();
        // The app closed before the files were gone.
        p.delete(&id).unwrap();
        assert!(dir.exists());
        base.load().erase_deleted();
        assert!(!dir.exists());
        // Done: it isn't looked for again.
        assert!(base.load().saved.deleted.is_empty());
    }

    #[test]
    fn a_damaged_list_opens_the_first_profile_and_is_kept() {
        let base = Base::new("damaged");
        let (mut p, id) = base.with("Sam");
        p.open_next(&id).unwrap();
        std::fs::write(base.0.join(FILE), b"{\"open\": \"").unwrap();
        let mut p = base.load();
        assert!(p.is_running(FIRST) && p.list().len() == 1);
        // Nobody's folder goes for it, and the next change doesn't take the list's place.
        p.erase_deleted();
        p.add("Alex").unwrap();
        assert!(base.0.join(DIR).join(&id).is_dir());
        assert_eq!(std::fs::read(base.0.join("profiles.json.bad")).unwrap(), b"{\"open\": \"");
    }

    /// There but not readable for now, e.g. with another program holding it: it's left as it is.
    #[test]
    fn a_list_that_couldnt_be_read_isnt_written_over() {
        let base = Base::new("unread");
        let (_, id) = base.with("Sam");
        let file = base.0.join(FILE);
        let list = std::fs::read(&file).unwrap();
        std::fs::remove_file(&file).unwrap();
        std::fs::create_dir(&file).unwrap();
        let mut p = base.load();
        assert!(p.is_running(FIRST) && p.list().len() == 1);
        std::fs::remove_dir(&file).unwrap();
        std::fs::write(&file, &list).unwrap();
        assert!(p.add("Alex").is_err());
        assert_eq!(std::fs::read(&file).unwrap(), list);
        assert_eq!(base.load().list()[1].id, id);
    }

    /// Whatever the file says, a profile's folder is one in `profiles`, and one that's
    /// listed isn't erased.
    #[test]
    fn a_list_changed_by_hand_doesnt_lead_out_of_the_folder() {
        let base = Base::new("by-hand");
        std::fs::create_dir_all(base.0.join("thumbs")).unwrap();
        std::fs::create_dir_all(base.0.join(DIR).join("a1")).unwrap();
        let list = r#"{"open": "../thumbs", "deleted": ["../thumbs", "", "..", "a1"],
            "list": [{"id": "../thumbs", "name": "Out"}, {"id": "a1", "name": "Sam"}, {"id": "a1", "name": "Again"}]}"#;
        std::fs::write(base.0.join(FILE), list).unwrap();
        let p = base.load();
        assert_eq!(names(&p), ["", "Sam"]);
        assert_eq!(p.data_dir(), base.0);
        p.erase_deleted();
        assert!(base.0.join("thumbs").is_dir() && base.0.join(DIR).join("a1").is_dir());
    }

    /// The list can't be saved: nothing is said to have changed that the next launch won't have.
    #[test]
    fn a_change_that_cant_be_saved_isnt_made() {
        let base = Base::new("unsaved");
        let (mut p, id) = base.with("Sam");
        std::fs::remove_file(base.0.join(FILE)).unwrap();
        std::fs::create_dir(base.0.join(FILE)).unwrap();
        assert!(p.rename(&id, "Robin").is_err() && p.delete(&id).is_err() && p.open_next(&id).is_err());
        p.erase_deleted();
        assert_eq!(names(&p), ["", "Sam"]);
        assert!(base.0.join(DIR).join(&id).is_dir());
    }
}
