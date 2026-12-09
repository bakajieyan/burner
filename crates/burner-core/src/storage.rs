use crate::crypto::sha256_hex;
use crate::model::{BurnerState, GuardTelemetryEvent, TrackerSyncOutboxItem};
pub use crate::paths::{is_secret_path, normalize_rel_path};
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, SystemTime};

const LOCK_STALE_AFTER: Duration = Duration::from_secs(30);
const LOCK_ATTEMPTS: u32 = 120;

pub struct BurnerStorage {
    pub workspace_root: PathBuf,
    pub burner_dir: PathBuf,
}

/// Exclusive lock on `.burner/state.lock`; released on drop.
pub struct StateLock {
    path: PathBuf,
}

impl StateLock {
    /// `Ok(None)` means the lock is held; a stale holder is removed, otherwise this waits briefly.
    fn try_acquire(path: &Path, attempt: u32) -> std::io::Result<Option<Self>> {
        match OpenOptions::new().write(true).create_new(true).open(path) {
            Ok(mut f) => {
                let _ = writeln!(f, "{}", std::process::id());
                Ok(Some(Self {
                    path: path.to_path_buf(),
                }))
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                clear_stale_or_wait(path, attempt);
                Ok(None)
            }
            Err(e) => Err(e),
        }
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

impl Drop for StateLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn io_err(e: impl std::fmt::Display) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string())
}

impl BurnerStorage {
    pub fn new(workspace_root: PathBuf) -> Self {
        let burner_dir = workspace_root.join(".burner");
        Self {
            workspace_root,
            burner_dir,
        }
    }

    pub fn ensure_dirs(&self) -> std::io::Result<()> {
        for dir in [
            self.burner_dir.clone(),
            self.blobs_dir(),
            self.outbox_dir(),
            self.staged_dir(),
            self.telemetry_dir(),
        ] {
            fs::create_dir_all(dir)?;
        }
        Ok(())
    }

    pub fn state_path(&self) -> PathBuf {
        self.burner_dir.join("state.json")
    }

    pub fn audit_path(&self) -> PathBuf {
        self.burner_dir.join("audit.jsonl")
    }

    pub fn blobs_dir(&self) -> PathBuf {
        self.burner_dir.join("blobs")
    }

    pub fn outbox_dir(&self) -> PathBuf {
        self.burner_dir.join("outbox")
    }

    pub fn staged_dir(&self) -> PathBuf {
        self.burner_dir.join("staged")
    }

    pub fn telemetry_dir(&self) -> PathBuf {
        self.burner_dir.join("telemetry")
    }

    pub fn guards_log_path(&self) -> PathBuf {
        self.telemetry_dir().join("guards.jsonl")
    }

    pub fn state_exists(&self) -> bool {
        self.state_path().exists()
    }

    pub fn lock(&self) -> std::io::Result<StateLock> {
        self.ensure_dirs()?;
        let path = self.burner_dir.join("state.lock");
        (0..LOCK_ATTEMPTS)
            .find_map(|attempt| StateLock::try_acquire(&path, attempt).transpose())
            .unwrap_or_else(|| {
                Err(std::io::Error::new(
                    std::io::ErrorKind::WouldBlock,
                    "state.lock is held by another burner process",
                ))
            })
    }

    pub fn load_state(&self) -> std::io::Result<BurnerState> {
        let data = fs::read_to_string(self.state_path())?;
        serde_json::from_str(&data).map_err(io_err)
    }

    /// Atomic write via temp file + rename.
    pub fn save_state(&self, state: &BurnerState) -> std::io::Result<()> {
        self.ensure_dirs()?;
        let tmp = self
            .burner_dir
            .join(format!("state.{}.tmp", std::process::id()));
        let json = serde_json::to_string_pretty(state).map_err(io_err)?;
        {
            let mut f = fs::File::create(&tmp)?;
            f.write_all(json.as_bytes())?;
            f.sync_all()?;
        }
        fs::rename(&tmp, self.state_path())
    }

    pub fn write_blob(&self, bytes: &[u8]) -> std::io::Result<String> {
        self.ensure_dirs()?;
        let hash = sha256_hex(bytes);
        let path = self.blobs_dir().join(&hash);
        if !path.exists() {
            fs::write(&path, bytes)?;
        }
        Ok(hash)
    }

    pub fn read_blob(&self, sha256: &str) -> std::io::Result<Vec<u8>> {
        if sha256.len() != 64 || !sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(io_err("invalid blob digest"));
        }
        fs::read(self.blobs_dir().join(sha256))
    }

    pub fn write_staged_manifest(
        &self,
        id: &str,
        manifest: &serde_json::Value,
    ) -> std::io::Result<PathBuf> {
        self.ensure_dirs()?;
        let path = self.staged_dir().join(format!("{id}.json"));
        fs::write(
            &path,
            serde_json::to_string_pretty(manifest).map_err(io_err)?,
        )?;
        Ok(path)
    }

    /// Writes an idempotent outbox item. Returns `false` when the key already exists.
    pub fn write_outbox_item(&self, item: &TrackerSyncOutboxItem) -> std::io::Result<bool> {
        self.ensure_dirs()?;
        let path = self.outbox_dir().join(format!(
            "{}.json",
            &sha256_hex(item.idempotency_key.as_bytes())[..32]
        ));
        if path.exists() {
            return Ok(false);
        }
        fs::write(&path, serde_json::to_string_pretty(item).map_err(io_err)?)?;
        Ok(true)
    }

    pub fn outbox_items(&self) -> std::io::Result<Vec<TrackerSyncOutboxItem>> {
        let dir = self.outbox_dir();
        if !dir.exists() {
            return Ok(Vec::new());
        }
        let mut items = Vec::new();
        for entry in fs::read_dir(dir)? {
            items.extend(read_outbox_item(&entry?.path())?);
        }
        items.sort_by(|a: &TrackerSyncOutboxItem, b| a.created_at.cmp(&b.created_at));
        Ok(items)
    }

    pub fn append_guard_event(&self, event: &GuardTelemetryEvent) -> std::io::Result<()> {
        self.ensure_dirs()?;
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.guards_log_path())?;
        writeln!(f, "{}", serde_json::to_string(event).map_err(io_err)?)
    }

    pub fn read_guard_events(&self) -> std::io::Result<Vec<GuardTelemetryEvent>> {
        let p = self.guards_log_path();
        if !p.exists() {
            return Ok(Vec::new());
        }
        let mut events = Vec::new();
        for line in BufReader::new(fs::File::open(p)?).lines() {
            events.extend(serde_json::from_str::<GuardTelemetryEvent>(&line?).ok());
        }
        Ok(events)
    }

    /// Resolves a workspace-relative path, refusing escapes, `.burner/` internals and secret files.
    pub fn resolve_workspace_file(&self, rel: &str) -> Result<(PathBuf, String), String> {
        let normalized = normalize_rel_path(rel)?;
        if normalized == ".burner" || normalized.starts_with(".burner/") {
            return Err(format!(
                "{normalized}: .burner/ internals cannot be registered as artifacts"
            ));
        }
        if is_secret_path(&normalized) {
            return Err(format!("{normalized}: reading secret files is denied"));
        }
        Ok((self.workspace_root.join(&normalized), normalized))
    }
}

fn read_outbox_item(path: &Path) -> std::io::Result<Option<TrackerSyncOutboxItem>> {
    if !path.extension().is_some_and(|e| e == "json") {
        return Ok(None);
    }
    Ok(serde_json::from_str(&fs::read_to_string(path)?).ok())
}

pub fn next_id(prefix: &str, count: usize) -> String {
    format!("{prefix}-{:04}", count + 1)
}
