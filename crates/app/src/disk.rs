//! The few file operations the program needs. In a browser the "files" are
//! entries in local storage, so nothing leaves the computer.

pub use imp::*;

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use std::path::{Path, PathBuf};
    use std::{fs, io};

    pub fn read(path: &Path) -> io::Result<Vec<u8>> {
        fs::read(path)
    }

    pub fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        crate::files::save_atomic(path, bytes)
    }

    pub fn remove(path: &Path) -> io::Result<()> {
        fs::remove_file(path)
    }

    pub fn list(dir: &Path) -> Vec<PathBuf> {
        fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .collect()
    }

    pub fn exists(path: &Path) -> bool {
        path.exists()
    }
}

#[cfg(target_arch = "wasm32")]
mod imp {
    use std::io;
    use std::path::{Path, PathBuf};

    fn storage() -> io::Result<web_sys::Storage> {
        web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .ok_or_else(|| io::Error::other("this browser keeps no data for this page"))
    }

    fn key(path: &Path) -> String {
        path.to_string_lossy().into_owned()
    }

    pub fn read(path: &Path) -> io::Result<Vec<u8>> {
        match storage()?.get_item(&key(path)) {
            Ok(Some(text)) => Ok(text.into_bytes()),
            _ => Err(io::ErrorKind::NotFound.into()),
        }
    }

    pub fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
        let text = String::from_utf8_lossy(bytes);
        storage()
            .map_err(|e| e.to_string())?
            .set_item(&key(path), &text)
            .map_err(|_| "This browser has no room left for Weftover's data.".to_owned())
    }

    pub fn remove(path: &Path) -> io::Result<()> {
        storage()?
            .remove_item(&key(path))
            .map_err(|_| io::Error::other("could not remove it"))
    }

    pub fn list(dir: &Path) -> Vec<PathBuf> {
        let Ok(s) = storage() else { return Vec::new() };
        (0..s.length().unwrap_or(0))
            .filter_map(|i| s.key(i).ok().flatten())
            .map(PathBuf::from)
            .filter(|p| p.parent() == Some(dir))
            .collect()
    }

    pub fn exists(path: &Path) -> bool {
        read(path).is_ok()
    }
}
