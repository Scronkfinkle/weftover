#[cfg(not(target_arch = "wasm32"))]
use std::{
    fs,
    io::Write,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};
use weftover_core::render::Image;

/// Writes beside the target and renames over it, so a crash or full disk
/// cannot destroy the previous version.
#[cfg(not(target_arch = "wasm32"))]
pub fn save_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let path = fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
    let mut name = path
        .file_name()
        .ok_or("That is not a file name.")?
        .to_owned();
    name.push(format!(".{}.tmp", std::process::id()));
    let temp = path.with_file_name(name);
    let write = || {
        let mut f = fs::File::create(&temp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        if let Ok(meta) = fs::metadata(&path) {
            fs::set_permissions(&temp, meta.permissions())?;
        }
        fs::rename(&temp, &path)
    };
    write().map_err(|e| {
        let _ = fs::remove_file(&temp);
        format!("Could not save {}: {e}", path.display())
    })
}

pub fn encode_png(image: &Image) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, image.width as u32, image.height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .and_then(|mut w| w.write_image_data(&image.rgb))
        .map_err(|e| format!("Could not make the image: {e}"))?;
    Ok(out)
}

/// File dialogs report trouble only to the log, so that is listened to.
#[cfg(not(target_arch = "wasm32"))]
struct Listener;

#[cfg(not(target_arch = "wasm32"))]
static DIALOG_FAILED: AtomicBool = AtomicBool::new(false);

#[cfg(not(target_arch = "wasm32"))]
impl log::Log for Listener {
    fn enabled(&self, m: &log::Metadata<'_>) -> bool {
        m.level() == log::Level::Error && m.target().starts_with("rfd")
    }

    fn log(&self, r: &log::Record<'_>) {
        // The last resort, so by then nothing has opened.
        if self.enabled(r.metadata()) && r.args().to_string().contains("with zenity") {
            DIALOG_FAILED.store(true, Ordering::Relaxed);
        }
    }

    fn flush(&self) {}
}

#[cfg(not(target_arch = "wasm32"))]
pub fn listen_for_dialogs() {
    if log::set_logger(&Listener).is_ok() {
        log::set_max_level(log::LevelFilter::Error);
    }
}

/// Whether a file dialog has failed to open since this was last asked.
#[cfg(not(target_arch = "wasm32"))]
pub fn dialog_failed() -> bool {
    DIALOG_FAILED.swap(false, Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saving_replaces_and_leaves_no_temp_file() {
        let dir = std::env::temp_dir().join(format!("weftover-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("a.wif");
        save_atomic(&file, b"one").unwrap();
        save_atomic(&file, b"two").unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"two");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_dir_all(&dir).unwrap();
    }
}
