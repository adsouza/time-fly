//! Shared native replacement and browser storage. Callers choose scope and recovery.
use std::{io, path::Path};
#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("cannot read saved data: {0}")]
    Read(#[source] io::Error),
    #[error("cannot write saved data: {0}")]
    Write(#[source] io::Error),
    #[error("browser storage is unavailable")]
    Unavailable,
    #[error("browser storage refused the read")]
    ReadDenied,
    #[error("browser storage refused the write")]
    WriteDenied,
}
/// Each writer stages its own file on the destination filesystem. Sharing
/// a temporary path would allow another writer to modify a published inode.
#[cfg(not(target_arch = "wasm32"))]
fn publish(path: &Path, bytes: &[u8]) -> io::Result<()> {
    use std::io::Write;
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(bytes)?;
    tmp.persist(path)?;
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
#[tracing::instrument(level = "debug", skip_all, fields(len = bytes.len()), err(level = "warn"))]
pub(crate) fn cache_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    publish(path, bytes)
}

/// Makes `folder` an empty one, whatever it held.
#[cfg(not(target_arch = "wasm32"))]
#[tracing::instrument(level = "debug", err(level = "warn"))]
pub(crate) fn empty_folder(folder: &Path) -> io::Result<()> {
    remove_folder(folder)?;
    std::fs::create_dir_all(folder)
}

/// Removes `folder` and all it holds, if there is one.
#[cfg(not(target_arch = "wasm32"))]
#[tracing::instrument(level = "debug", err(level = "warn"))]
pub(crate) fn remove_folder(folder: &Path) -> io::Result<()> {
    match std::fs::remove_dir_all(folder) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Removes the file at `path`, and says whether there was one.
#[cfg(not(target_arch = "wasm32"))]
#[tracing::instrument(level = "debug", err(level = "warn"))]
pub(crate) fn remove_file(path: &Path) -> io::Result<bool> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        removed => removed.map(|()| true),
    }
}

/// Puts the folder `new` in the place of `current`, which goes to `aside`. All three are on one
/// disk. A failure leaves `current` where it was.
#[cfg(not(target_arch = "wasm32"))]
#[tracing::instrument(level = "debug", err(level = "warn"))]
pub(crate) fn swap_folder(current: &Path, new: &Path, aside: &Path) -> io::Result<()> {
    std::fs::rename(current, aside)?;
    std::fs::rename(new, current).inspect_err(|_| {
        if let Err(error) = std::fs::rename(aside, current) {
            tracing::error!(%error, ?aside, "the old folder did not go back");
        }
    })
}

/// Replace native state, logging failures once at this seam (spec §20).
#[tracing::instrument(level = "debug", skip(bytes), fields(len = bytes.len()), err(level = "warn"))]
pub(crate) fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    #[cfg(not(target_arch = "wasm32"))]
    return publish(path, bytes);
    #[cfg(target_arch = "wasm32")]
    Err(io::ErrorKind::Unsupported.into())
}

/// Adds `text` to the end of a file, making the file (and its folder) if there is none. One write,
/// so two games adding whole lines at once never mix them.
#[tracing::instrument(level = "debug", skip(text), fields(len = text.len()))]
pub(crate) fn append(path: &Path, text: &str) -> io::Result<()> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::io::Write;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(path)?;
        file.write_all(text.as_bytes())
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (path, text);
        Err(io::ErrorKind::Unsupported.into())
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn concurrent_replacements_publish_only_complete_records() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("state.json");
    let records = [vec![1; 32], vec![2; 64 * 1024]];
    let start = std::sync::Barrier::new(records.len());
    std::thread::scope(|scope| {
        for record in &records {
            let (path, start, records) = (&path, &start, &records);
            scope.spawn(move || {
                start.wait();
                for _ in 0..16 {
                    replace(path, record).unwrap();
                    assert!(records.contains(&std::fs::read(path).unwrap()));
                }
            });
        }
    });
    assert_eq!(root.path().read_dir().unwrap().count(), 1);
}

#[derive(Clone, Copy)]
pub(crate) enum Scope {
    Local,
    #[cfg(target_arch = "wasm32")]
    Tab,
}
impl Scope {
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn storage(self) -> Result<web_sys::Storage, StorageError> {
        let w = web_sys::window().ok_or(StorageError::Unavailable)?;
        match self {
            Self::Local => w.local_storage(),
            Self::Tab => w.session_storage(),
        }
        .ok()
        .flatten()
        .ok_or(StorageError::Unavailable)
    }
    pub(crate) fn read(self, key: &str) -> Result<Option<String>, StorageError> {
        #[cfg(target_arch = "wasm32")]
        return self
            .storage()?
            .get_item(key)
            .map_err(|_| StorageError::ReadDenied);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = key;
            Err(StorageError::Unavailable)
        }
    }
    pub(crate) fn write(self, key: &str, text: &str) -> Result<(), StorageError> {
        #[cfg(target_arch = "wasm32")]
        return self
            .storage()?
            .set_item(key, text)
            .map_err(|_| StorageError::WriteDenied);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (key, text);
            Err(StorageError::Unavailable)
        }
    }
}
