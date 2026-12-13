//! Keep the guard in main until the whole capture (including a batch) has shut down.
//! The lock is independent of the executable name, worktree and TIMEFLY_LOG_DIR.

#[must_use]
pub struct Guard {
    _locks: Vec<std::fs::File>,
}

pub fn acquire() -> Result<Guard, String> {
    #[cfg(target_os = "macos")]
    {
        let home = std::env::home_dir().ok_or("no home directory for the capture lock")?;
        let held = |key| std::env::var_os(key).as_deref() == Some(std::ffi::OsStr::new("1"));
        native::acquire_in(
            &home,
            held("CODEX_LOCAL_BUILD_LOCKED"),
            held("CODEX_LOCAL_SCREENSHOT_LOCKED"),
        )
    }
    #[cfg(not(target_os = "macos"))]
    Ok(Guard { _locks: vec![] })
}

#[cfg(any(target_os = "macos", all(test, unix)))]
mod native {
    use std::fs::{self, File, TryLockError};
    use std::path::Path;

    use super::Guard;

    pub(super) fn acquire_in(
        home: &Path,
        build_held: bool,
        screenshot_held: bool,
    ) -> Result<Guard, String> {
        let mut locks = Vec::new();
        // Join the Mac's optional build queue in the same order as serial-screenshot.
        // Reopening a lock held by the parent would deadlock.
        let queue = home.join(".codex/build-tools");
        if queue
            .try_exists()
            .map_err(|e| format!("{}: {e}", queue.display()))?
        {
            if !build_held {
                locks.push(lock(&queue.join("local.lock"))?);
            }
            if !screenshot_held {
                locks.push(lock(&queue.join("screenshot.lock"))?);
            }
        }

        // Always serialize the renderers themselves, even on Macs without the
        // queue or when siblings inherit both lock markers from one script.
        let dir = home.join("Library/Application Support/Time Fly");
        fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        locks.push(lock(&dir.join("capture.lock"))?);
        Ok(Guard { _locks: locks })
    }

    fn lock(path: &Path) -> Result<File, String> {
        // macOS File::lock and /usr/bin/lockf -k both use flock. Keep the file
        // in place so waiters share the same inode, even after a crash.
        let error = |e| format!("cannot lock {}: {e}", path.display());
        let file = File::options()
            .create(true)
            .append(true)
            .open(path)
            .map_err(error)?;
        match file.try_lock() {
            Ok(()) => (),
            Err(TryLockError::WouldBlock) => {
                eprintln!("Time Fly capture waiting for {}", path.display());
                file.lock().map_err(error)?;
            }
            Err(TryLockError::Error(e)) => return Err(error(e)),
        }
        Ok(file)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn assert_held(path: &Path) {
            let file = File::open(path).unwrap();
            assert!(matches!(file.try_lock(), Err(TryLockError::WouldBlock)));
        }

        #[test]
        fn direct_capture_joins_the_build_queue_and_releases_both_locks() {
            let home = tempfile::tempdir().unwrap();
            let queue = home.path().join(".codex/build-tools");
            fs::create_dir_all(&queue).unwrap();
            let guard = acquire_in(home.path(), false, false).unwrap();
            let paths = [queue.join("local.lock"), queue.join("screenshot.lock")];
            for path in &paths {
                assert_held(path);
            }
            drop(guard);
            for path in paths {
                File::open(path).unwrap().try_lock().unwrap();
            }
        }

        #[test]
        fn standalone_and_wrapped_captures_always_take_the_same_app_lock() {
            let home = tempfile::tempdir().unwrap();
            let path = home
                .path()
                .join("Library/Application Support/Time Fly/capture.lock");
            let standalone = acquire_in(home.path(), false, false).unwrap();
            assert_held(&path);
            drop(standalone);
            let queue = home.path().join(".codex/build-tools");
            fs::create_dir_all(&queue).unwrap();
            let _wrapped = acquire_in(home.path(), true, true).unwrap();
            assert_held(&path);
            assert!(queue.read_dir().unwrap().next().is_none());
        }
    }
}
