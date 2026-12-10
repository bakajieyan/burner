use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::thread::sleep;
use std::time::{Duration, SystemTime};

const LOCK_STALE_AFTER: Duration = Duration::from_secs(30);
const LOCK_ATTEMPTS: u32 = 120;

/// Exclusive lock on `.burner/state.lock`; released on drop.
pub struct StateLock<'a> {
    path: PathBuf,
    _guard: MutexGuard<'a, ()>,
}

impl<'a> StateLock<'a> {
    fn try_acquire(
        path: &Path,
        attempt: u32,
        guard: MutexGuard<'a, ()>,
    ) -> std::io::Result<Result<Self, MutexGuard<'a, ()>>> {
        match OpenOptions::new().write(true).create_new(true).open(path) {
            Ok(mut f) => {
                let _ = writeln!(f, "{}", std::process::id());
                Ok(Ok(Self {
                    path: path.to_path_buf(),
                    _guard: guard,
                }))
            }
            Err(e)
                if matches!(
                    e.kind(),
                    ErrorKind::AlreadyExists | ErrorKind::PermissionDenied
                ) =>
            {
                clear_stale_or_wait(path, attempt);
                Ok(Err(guard))
            }
            Err(e) => Err(e),
        }
    }
}

impl Drop for StateLock<'_> {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

pub(crate) fn acquire_state_lock<'a>(
    mutex: &'a Mutex<()>,
    path: &Path,
) -> std::io::Result<StateLock<'a>> {
    let mut guard = Some(mutex.lock().unwrap_or_else(|p| p.into_inner()));
    (0..LOCK_ATTEMPTS)
        .find_map(|attempt| acquire_step(path, attempt, &mut guard))
        .unwrap_or_else(|| {
            Err(std::io::Error::new(
                ErrorKind::WouldBlock,
                "state.lock is held by another burner process",
            ))
        })
}

fn acquire_step<'a>(
    path: &Path,
    attempt: u32,
    slot: &mut Option<MutexGuard<'a, ()>>,
) -> Option<std::io::Result<StateLock<'a>>> {
    let guard = slot.take()?;
    match StateLock::try_acquire(path, attempt, guard) {
        Ok(Ok(lock)) => Some(Ok(lock)),
        Ok(Err(returned)) => {
            *slot = Some(returned);
            None
        }
        Err(e) => Some(Err(e)),
    }
}

fn backoff_ms(attempt: u32) -> u64 {
    2u64.saturating_mul(1u64 << attempt.min(5)).min(50)
}

fn clear_stale_or_wait(path: &Path, attempt: u32) {
    let stale = fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|m| SystemTime::now().duration_since(m).ok())
        .is_some_and(|age| age > LOCK_STALE_AFTER);
    if stale {
        let _ = fs::remove_file(path);
    } else {
        sleep(Duration::from_millis(backoff_ms(attempt)));
    }
}

fn try_rename_once(src: &Path, dst: &Path, attempt: u32) -> Option<std::io::Result<()>> {
    match fs::rename(src, dst) {
        Ok(()) => Some(Ok(())),
        Err(e) if e.kind() == ErrorKind::PermissionDenied && attempt < 7 => {
            sleep(Duration::from_millis(backoff_ms(attempt)));
            None
        }
        Err(e) => Some(Err(e)),
    }
}

pub(crate) fn rename_with_retry(src: &Path, dst: &Path) -> std::io::Result<()> {
    (0..8)
        .find_map(|attempt| try_rename_once(src, dst, attempt))
        .unwrap_or_else(|| fs::rename(src, dst))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backoff_scales_and_caps_at_fifty_ms() {
        assert_eq!(backoff_ms(0), 2);
        assert_eq!(backoff_ms(1), 4);
        assert_eq!(backoff_ms(4), 32);
        assert_eq!(backoff_ms(5), 50);
        assert_eq!(backoff_ms(10), 50);
    }

    #[test]
    fn state_lock_creates_and_drops_lock_file() {
        let dir = std::env::temp_dir().join(format!("burner-lock-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let lock_path = dir.join("state.lock");
        let mutex = Mutex::new(());
        {
            let _lock = acquire_state_lock(&mutex, &lock_path).unwrap();
            assert!(lock_path.exists());
        }
        assert!(!lock_path.exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rename_with_retry_moves_file_and_errors_on_missing_src() {
        let dir = std::env::temp_dir().join(format!("burner-rename-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let src = dir.join("a.tmp");
        let dst = dir.join("b.json");
        fs::write(&src, b"ok").unwrap();
        rename_with_retry(&src, &dst).unwrap();
        assert_eq!(fs::read_to_string(&dst).unwrap(), "ok");
        assert!(rename_with_retry(&dir.join("missing"), &dst).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
