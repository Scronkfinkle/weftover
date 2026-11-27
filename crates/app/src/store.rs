//! Settings and crash recovery, kept in the user's data folder.

use crate::disk;
#[cfg(not(target_arch = "wasm32"))]
use std::fs::{self, File, TryLockError};
use std::path::{Path, PathBuf};
use web_time::{Instant, SystemTime, UNIX_EPOCH};

#[cfg(not(target_arch = "wasm32"))]
const OLD_NAME: &str = "thread-think";
pub const MAX_LARGER: u8 = 3;
const MAX_RECENT: usize = 8;
const AUTOSAVE_SECONDS: u64 = if cfg!(target_arch = "wasm32") { 3 } else { 15 };

#[derive(Default, Clone, PartialEq, Eq, Debug)]
pub struct Settings {
    pub dark: bool,
    /// Steps larger than normal text.
    pub larger: u8,
    pub recent: Vec<PathBuf>,
    /// The tour has been offered once already.
    pub toured: bool,
    /// Lengths in inches rather than centimetres.
    pub inches: bool,
}

impl Settings {
    pub fn load(dir: &Path) -> Self {
        let mut s = Self::default();
        for line in
            String::from_utf8_lossy(&disk::read(&dir.join("settings")).unwrap_or_default()).lines()
        {
            match line.split_once('=') {
                Some(("dark", v)) => s.dark = v == "true",
                Some(("toured", v)) => s.toured = v == "true",
                Some(("inches", v)) => s.inches = v == "true",
                Some(("larger", v)) => s.larger = v.parse().unwrap_or(0).min(MAX_LARGER),
                Some(("recent", v)) if s.recent.len() < MAX_RECENT => s.recent.push(v.into()),
                _ => {}
            }
        }
        s
    }

    /// Losing settings is not worth interrupting anyone for.
    pub fn save(&self, dir: &Path) {
        let mut text = format!(
            "dark={}\nlarger={}\ntoured={}\ninches={}\n",
            self.dark, self.larger, self.toured, self.inches
        );
        for p in self
            .recent
            .iter()
            .filter_map(|p| p.to_str())
            .filter(|p| !p.contains('\n'))
        {
            text += &format!("recent={p}\n");
        }
        let _ = disk::write(&dir.join("settings"), text.as_bytes());
    }

    pub fn opened(&mut self, path: &Path) {
        #[cfg(not(target_arch = "wasm32"))]
        let path = &fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
        self.recent.retain(|p| p != path);
        self.recent.insert(0, path.to_owned());
        self.recent.truncate(MAX_RECENT);
    }
}

#[cfg(target_arch = "wasm32")]
pub fn data_dir() -> Option<PathBuf> {
    Some("weftover".into())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn data_dir() -> Option<PathBuf> {
    let base = dirs::data_dir()?;
    Some(carry_over(&base.join(OLD_NAME), base.join("weftover")))
}

#[cfg(not(target_arch = "wasm32"))]
/// The program used to be called Thread Think. Its settings, blocks and
/// recovery copies move across once, unless an old copy is still running.
fn carry_over(old: &Path, new: PathBuf) -> PathBuf {
    let running = || {
        fs::read_dir(old.join("recovery"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "lock"))
            .any(|p| File::open(p).is_ok_and(|f| f.try_lock().is_err()))
    };
    if new.exists() || !old.exists() {
        return new;
    }
    // Sharing the old folder is safe, and the move is tried again next time.
    if running() || fs::rename(old, &new).is_err() {
        return old.to_owned();
    }
    new
}

/// A draft left behind by a session that did not close normally.
#[derive(Clone)]
pub struct Found {
    draft: PathBuf,
    lock: PathBuf,
    /// Display name of the file it came from.
    pub name: String,
    pub saved: Option<SystemTime>,
}

impl Found {
    pub fn read(&self) -> std::io::Result<Vec<u8>> {
        disk::read(&self.draft)
    }

    pub fn discard(&self) {
        let _ = disk::remove(&self.draft);
        let _ = disk::remove(&self.lock);
    }
}

/// Keeps a copy of unsaved work. The lock file is held open for the life of
/// the session, so another session can tell a crash from a running program.
pub struct Recovery {
    draft: PathBuf,
    lock_path: PathBuf,
    #[cfg(not(target_arch = "wasm32"))]
    _lock: File,
    revision: Option<u64>,
    last: Instant,
}

impl Recovery {
    pub fn start(dir: &Path) -> Option<Self> {
        let dir = dir.join("recovery");
        #[cfg(not(target_arch = "wasm32"))]
        fs::create_dir_all(&dir).ok()?;
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()?
            .as_nanos();
        #[cfg(not(target_arch = "wasm32"))]
        let base = format!("{stamp}-{}", std::process::id());
        #[cfg(target_arch = "wasm32")]
        let base = stamp.to_string();
        let lock_path = dir.join(format!("{base}.lock"));
        #[cfg(not(target_arch = "wasm32"))]
        let lock = File::create_new(&lock_path).ok()?;
        #[cfg(not(target_arch = "wasm32"))]
        lock.try_lock().ok()?;
        Some(Self {
            draft: dir.join(format!("{base}.wif")),
            lock_path,
            #[cfg(not(target_arch = "wasm32"))]
            _lock: lock,
            revision: None,
            last: Instant::now(),
        })
    }

    /// Whether a found copy is this session's.
    pub fn owns(&self, found: &Found) -> bool {
        self.draft == found.draft
    }

    pub fn pending(&self, revision: u64) -> bool {
        self.revision != Some(revision)
    }

    pub fn due(&self, revision: u64) -> bool {
        self.pending(revision) && self.last.elapsed().as_secs() >= AUTOSAVE_SECONDS
    }

    pub fn store(&mut self, revision: u64, name: &str, wif: &str) -> Result<(), String> {
        self.last = Instant::now();
        // A leading comment, which the reader skips.
        let text = format!("; recovered: {}\r\n{wif}", name.replace(['\r', '\n'], " "));
        disk::write(&self.draft, text.as_bytes())?;
        self.revision = Some(revision);
        Ok(())
    }

    /// Called when there is nothing unsaved.
    pub fn clear(&mut self) {
        if self.revision.take().is_some() {
            let _ = disk::remove(&self.draft);
        }
    }

    pub fn find(dir: &Path) -> Vec<Found> {
        let mut out = Vec::new();
        for draft in abandoned(&dir.join("recovery")) {
            let lock = draft.with_extension("lock");
            let Ok(text) = disk::read(&draft) else {
                let _ = disk::remove(&lock);
                continue;
            };
            let first = String::from_utf8_lossy(text.split(|b| *b == b'\n').next().unwrap_or(&[]))
                .into_owned();
            let name = first
                .trim()
                .strip_prefix("; recovered: ")
                .unwrap_or("Untitled")
                .to_owned();
            #[cfg(not(target_arch = "wasm32"))]
            let saved = fs::metadata(&draft).and_then(|m| m.modified()).ok();
            #[cfg(target_arch = "wasm32")]
            let saved = None;
            out.push(Found {
                draft,
                lock,
                name,
                saved,
            });
        }
        out.sort_by_key(|f| std::cmp::Reverse(f.saved));
        out
    }
}

impl Drop for Recovery {
    fn drop(&mut self) {
        // A panic unwinds through here too, and must not destroy the copy.
        if !std::thread::panicking() {
            self.clear();
            let _ = disk::remove(&self.lock_path);
        }
    }
}

/// Copies whose session has ended.
#[cfg(not(target_arch = "wasm32"))]
fn abandoned(dir: &Path) -> Vec<PathBuf> {
    disk::list(dir)
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "lock"))
        .filter(|lock| {
            let file = File::open(lock);
            file.is_ok_and(|f| {
                !matches!(
                    f.try_lock(),
                    Err(TryLockError::WouldBlock | TryLockError::Error(_))
                )
            })
        })
        .map(|lock| lock.with_extension("wif"))
        .collect()
}

/// A browser cannot say whether another tab is still open, so all are offered.
#[cfg(target_arch = "wasm32")]
fn abandoned(dir: &Path) -> Vec<PathBuf> {
    disk::list(dir)
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "wif"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("weftover-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn settings_round_trip() {
        let dir = temp("settings");
        let mut s = Settings {
            dark: true,
            ..Default::default()
        };
        for i in 0..12 {
            s.opened(Path::new(&format!("/nowhere/{i}.wif")));
        }
        s.opened(Path::new("/nowhere/11.wif"));
        assert_eq!(s.recent.len(), MAX_RECENT);
        s.save(&dir);
        assert_eq!(Settings::load(&dir), s);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn only_crashed_sessions_are_offered() {
        let dir = temp("recovery");
        let mut live = Recovery::start(&dir).unwrap();
        live.store(1, "scarf.wif", "[WIF]\r\n").unwrap();
        assert!(Recovery::find(&dir).is_empty(), "still running");
        // Simulate a crash: the lock is released but nothing is cleaned up.
        let (draft, lock) = (live.draft.clone(), live.lock_path.clone());
        let copy = fs::read(&draft).unwrap();
        drop(live);
        assert!(!draft.exists(), "a clean exit leaves nothing");
        fs::write(&draft, copy).unwrap();
        fs::write(&lock, "").unwrap();
        let found = Recovery::find(&dir);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "scarf.wif");
        found[0].discard();
        assert!(Recovery::find(&dir).is_empty());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn data_from_the_old_name_moves_once() {
        let base = std::env::temp_dir().join(format!("weftover-move-{}", std::process::id()));
        let (old, new) = (base.join("old"), base.join("new"));
        fs::create_dir_all(old.join("recovery")).unwrap();
        fs::write(old.join("settings"), "dark=true\n").unwrap();
        let lock = File::create(old.join("recovery/1.lock")).unwrap();
        lock.try_lock().unwrap();
        assert_eq!(carry_over(&old, new.clone()), old, "still running");
        drop(lock);
        assert_eq!(carry_over(&old, new.clone()), new);
        assert!(Settings::load(&new).dark && !old.exists());
        // A stray old folder never replaces the new one.
        fs::create_dir_all(&old).unwrap();
        assert_eq!(carry_over(&old, new.clone()), new);
        assert!(old.exists() && Settings::load(&new).dark);
        fs::remove_dir_all(&base).unwrap();
    }
}
