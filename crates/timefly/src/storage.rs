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
/// A download can race another process filling the same cache. Give each writer
/// its own temporary file on the destination filesystem, then publish atomically.
#[cfg(not(target_arch = "wasm32"))]
#[tracing::instrument(level = "debug", skip_all, fields(len = bytes.len()), err(level = "warn"))]
pub(crate) fn cache_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    use std::io::Write;
    let dir = path.parent().expect("cache file has a parent");
    std::fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(bytes)?;
    tmp.persist(path)?;
    Ok(())
}

/// Replace native state, logging failures once at this seam (spec §20).
#[tracing::instrument(level = "debug", skip(bytes), fields(len = bytes.len()), err(level = "warn"))]
pub(crate) fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_added_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(tmp, path)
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
