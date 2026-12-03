//! Durable and recoverable state (doc 05 §11).
//!
//! `Persisted<T>` writes a versioned JSON snapshot after a write. `Recoverable<T>` writes a
//! snapshot plus a checksum-protected journal and replays actions after a crash. Both store
//! through `KeyValueStore`, so the same code works with local storage, IndexedDB, a native file,
//! or `MemoryStore` in tests.

use std::fmt;
use std::rc::Rc;
use std::sync::Arc;

use penoos_ui_json::{Decode, DecodeError, Encode, Value, parse, to_json_string};
use penoos_ui_platform::{KeyValueStore, StorageError};
use penoos_ui_reactive::Signal;

/// The current state of a durable store.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PersistStatus {
    /// Reading the snapshot and migrations.
    Hydrating,
    /// State is ready and the latest write was complete.
    Ready,
    /// A snapshot or replay ran; the status is for the caller to show once.
    Recovered,
    /// Storage failed or the payload was bad. The store still works in memory.
    Failed,
    /// Storage is available but writes are failing. The store keeps working in memory.
    Degraded,
}

/// Why persistence could not complete.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PersistError {
    /// The JSON payload is malformed or has no object shape.
    Parse(String),
    /// The state cannot be decoded.
    Decode(String),
    /// A migration failed.
    Migration {
        /// The version before the migration step.
        from: u64,
        /// The version that could not be reached.
        to: u64,
        /// The migration's reason.
        reason: String,
    },
    /// The storage backend failed.
    Storage(StorageError),
    /// A snapshot or journal write failed.
    Write(String),
}

impl fmt::Display for PersistError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(m) => write!(f, "cannot parse persisted JSON: {m}"),
            Self::Decode(m) => write!(f, "cannot decode persisted state: {m}"),
            Self::Migration { from, to, reason } => {
                write!(
                    f,
                    "cannot migrate persisted state from {from} to {to}: {reason}"
                )
            }
            Self::Storage(e) => write!(f, "persisted storage failed: {e}"),
            Self::Write(m) => write!(f, "cannot write persisted state: {m}"),
        }
    }
}

impl std::error::Error for PersistError {}

/// A migration step, including the version it leaves behind.
pub type Migration = Arc<dyn Fn(&mut Value) -> Result<(), String>>;

/// The result of replaying a recoverable store.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecoveryReport {
    /// Journal entries replayed after the snapshot.
    pub replayed: u64,
    /// Entries discarded because of a bad checksum or after an error.
    pub discarded: u64,
    /// Whether a snapshot existed.
    pub snapshot_loaded: bool,
}

fn checksum(seq: u64, action: &str, args: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for text in [seq.to_string(), action.to_owned(), args.to_owned()] {
        for b in text.bytes() {
            hash ^= u64::from(b);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
        hash ^= 0xff;
    }
    hash
}

fn envelope(version: u64, payload: &Value) -> Value {
    Value::object([
        ("version", Value::Number(version as f64)),
        ("payload", payload.clone()),
    ])
}

fn decode_payload<T: Decode>(payload: &Value) -> Result<T, PersistError> {
    T::decode(payload).map_err(|e: DecodeError| PersistError::Decode(e.to_string()))
}

fn encode_value<T: Encode>(value: &T) -> Value {
    value.encode()
}

/// The storage key of a snapshot.
pub fn snapshot_key(key: &str) -> String {
    format!("{key}#snapshot")
}

/// The storage key of the journal.
pub fn journal_key(key: &str) -> String {
    format!("{key}#journal")
}

/// The storage key of a backup payload.
pub fn backup_key(key: &str, version: u64) -> String {
    format!("{key}#backup-{version}")
}

fn apply_migrations(
    mut value: Value,
    mut from: u64,
    to: u64,
    migrations: &[(u64, Migration)],
) -> Result<Value, PersistError> {
    while from < to {
        let next = from + 1;
        if let Some((_, migrate)) = migrations.iter().find(|(v, _)| *v == next) {
            migrate(&mut value).map_err(|reason| PersistError::Migration {
                from,
                to: next,
                reason,
            })?;
        } else {
            return Err(PersistError::Migration {
                from,
                to: next,
                reason: "no migration step exists".to_owned(),
            });
        }
        from = next;
    }
    Ok(value)
}

/// A persisted store: one JSON snapshot plus a status signal.
pub struct Persisted<T>
where
    T: Encode + Decode + Clone + PartialEq + 'static,
{
    key: String,
    version: u64,
    migrations: Vec<(u64, Migration)>,
    storage: Rc<dyn KeyValueStore>,
    state: Signal<T>,
    status: Signal<PersistStatus>,
}

impl<T> Clone for Persisted<T>
where
    T: Encode + Decode + Clone + PartialEq + 'static,
{
    fn clone(&self) -> Self {
        Self {
            key: self.key.clone(),
            version: self.version,
            migrations: self.migrations.clone(),
            storage: Rc::clone(&self.storage),
            state: self.state,
            status: self.status,
        }
    }
}

impl<T> Persisted<T>
where
    T: Encode + Decode + Clone + PartialEq + 'static,
{
    /// Creates a durable store. Call `hydrate` before the first render.
    pub fn new(storage: Rc<dyn KeyValueStore>, key: &str, version: u64, default: T) -> Self {
        Self {
            key: namespaced_key(key),
            version,
            migrations: Vec::new(),
            storage,
            state: Signal::new(default),
            status: Signal::new(PersistStatus::Hydrating),
        }
    }

    /// Adds migration `from =>` this store's next version. Steps must be consecutive.
    pub fn migrate(
        mut self,
        from: u64,
        migrate: impl Fn(&mut Value) -> Result<(), String> + 'static,
    ) -> Self {
        self.migrations.push((from + 1, Arc::new(migrate)));
        self
    }

    /// Returns the current value.
    pub fn get(&self) -> T {
        self.state.get()
    }

    /// Replaces the value and writes a complete snapshot.
    pub fn set(&self, value: T) {
        self.state.set(value.clone());
        let _ = self.save_value(&value);
    }

    /// The status signal's current value.
    pub fn status(&self) -> PersistStatus {
        self.status.get()
    }

    /// Reads and migrates the snapshot. If it is malformed or a migration fails, the raw value
    /// is backed up and the store keeps its default.
    pub fn hydrate(&self) -> Result<PersistStatus, PersistError> {
        let key = snapshot_key(&self.key);
        let Some(raw) = self.storage.get(&key) else {
            self.status.set(PersistStatus::Ready);
            return Ok(PersistStatus::Ready);
        };
        let root = match parse(&raw) {
            Ok(v) => v,
            Err(e) => {
                self.backup(&raw, 0);
                self.status.set(PersistStatus::Failed);
                return Err(PersistError::Parse(e.to_string()));
            }
        };
        let from = match root.get("version").and_then(Value::as_f64) {
            Some(v) if v >= 0.0 && v.fract() == 0.0 => v as u64,
            _ => {
                self.backup(&raw, 0);
                self.status.set(PersistStatus::Failed);
                return Err(PersistError::Parse(
                    "snapshot has no integer `version`".to_owned(),
                ));
            }
        };
        let payload = match root.get("payload") {
            Some(p) => p,
            None => {
                self.backup(&raw, from);
                self.status.set(PersistStatus::Failed);
                return Err(PersistError::Parse("snapshot has no `payload`".to_owned()));
            }
        };
        let migrated = match apply_migrations(payload.clone(), from, self.version, &self.migrations)
        {
            Ok(v) => v,
            Err(e) => {
                self.backup(&raw, from);
                self.status.set(PersistStatus::Failed);
                return Err(e);
            }
        };
        let decoded = match decode_payload::<T>(&migrated) {
            Ok(v) => v,
            Err(e) => {
                self.backup(&raw, from);
                self.status.set(PersistStatus::Failed);
                return Err(e);
            }
        };
        self.state.set(decoded);
        if from != self.version {
            if let Err(e) = self.save_value(&self.state.get()) {
                self.status.set(PersistStatus::Degraded);
                return Err(e);
            }
            self.status.set(PersistStatus::Recovered);
            Ok(PersistStatus::Recovered)
        } else {
            self.status.set(PersistStatus::Ready);
            Ok(PersistStatus::Ready)
        }
    }

    /// Resets the value to `default` and removes the snapshot and journal.
    pub fn reset(&self, default: T) {
        self.state.set(default);
        self.storage.remove(&snapshot_key(&self.key));
        self.storage.remove(&journal_key(&self.key));
        self.status.set(PersistStatus::Ready);
    }

    fn backup(&self, raw: &str, version: u64) {
        let _ = self.storage.set(&backup_key(&self.key, version), raw);
    }

    fn save_value(&self, value: &T) -> Result<(), PersistError> {
        let payload = encode_value(value);
        let envelope = envelope(self.version, &payload);
        let text = to_json_string(&envelope).map_err(|e| PersistError::Write(e.to_string()))?;
        match self.storage.set(&snapshot_key(&self.key), &text) {
            Ok(()) => {
                self.status.set(PersistStatus::Ready);
                Ok(())
            }
            Err(e) => {
                self.status.set(PersistStatus::Degraded);
                Err(PersistError::Storage(e))
            }
        }
    }
}

fn namespaced_key(key: &str) -> String {
    key.to_owned()
}

/// A recoverable store: it writes journal entries before applying actions and snapshots every
/// `snapshot_every` actions.
pub struct Recoverable<T>
where
    T: Encode + Decode + Clone + PartialEq + 'static,
{
    state: Persisted<T>,
    seq: std::cell::Cell<u64>,
    snapshot_every: u64,
    actions_since_snapshot: std::cell::Cell<u64>,
}

impl<T> Clone for Recoverable<T>
where
    T: Encode + Decode + Clone + PartialEq + 'static,
{
    fn clone(&self) -> Self {
        Self {
            state: self.state.clone(),
            seq: std::cell::Cell::new(self.seq.get()),
            snapshot_every: self.snapshot_every,
            actions_since_snapshot: std::cell::Cell::new(self.actions_since_snapshot.get()),
        }
    }
}

impl<T> Recoverable<T>
where
    T: Encode + Decode + Clone + PartialEq + 'static,
{
    /// Creates a recoverable store with a snapshot every 100 actions.
    pub fn new(storage: Rc<dyn KeyValueStore>, key: &str, version: u64, default: T) -> Self {
        Self {
            state: Persisted::new(storage, key, version, default),
            seq: std::cell::Cell::new(0),
            snapshot_every: 100,
            actions_since_snapshot: std::cell::Cell::new(0),
        }
    }

    /// Changes how many actions follow a snapshot.
    pub fn snapshot_every(mut self, every: u64) -> Self {
        self.snapshot_every = every.max(1);
        self
    }

    /// The current state.
    pub fn get(&self) -> T {
        self.state.get()
    }

    /// The status.
    pub fn status(&self) -> PersistStatus {
        self.state.status()
    }

    /// Writes a journal entry before applying `action`, whose result is a state write that
    /// `apply` performs in memory.
    pub fn perform(
        &self,
        action: &str,
        args: &str,
        apply: impl FnOnce(&str, &str),
    ) -> Result<(), PersistError> {
        self.seq.set(self.seq.get().saturating_add(1));
        let seq = self.seq.get();
        let entry = journal_entry(seq, action, args);
        let key = journal_key(&self.state.key);
        let old = self.state.storage.get(&key).unwrap_or_default();
        let text = if old.is_empty() {
            entry
        } else {
            format!("{old}\n{entry}")
        };
        self.state
            .storage
            .set(&key, &text)
            .map_err(PersistError::Storage)?;
        apply(action, args);
        self.actions_since_snapshot
            .set(self.actions_since_snapshot.get() + 1);
        if self.actions_since_snapshot.get() >= self.snapshot_every {
            self.checkpoint()?;
        }
        Ok(())
    }

    /// Writes a snapshot and trims the journal.
    pub fn checkpoint(&self) -> Result<(), PersistError> {
        self.state.save_value(&self.state.state.get())?;
        self.state.storage.remove(&journal_key(&self.state.key));
        self.actions_since_snapshot.set(0);
        Ok(())
    }

    /// Loads a snapshot and replays journal entries after it.
    pub fn hydrate(&self, replay: impl Fn(&str, &str)) -> Result<RecoveryReport, PersistError> {
        let status = self.state.hydrate()?;
        let mut report = RecoveryReport {
            snapshot_loaded: matches!(status, PersistStatus::Ready | PersistStatus::Recovered),
            ..RecoveryReport::default()
        };
        let Some(raw) = self.state.storage.get(&journal_key(&self.state.key)) else {
            if matches!(status, PersistStatus::Recovered) {
                self.state.status.set(PersistStatus::Recovered);
            }
            return Ok(report);
        };
        for line in raw.lines().filter(|l| !l.is_empty()) {
            let Ok((seq, action, args, sum)) = parse_journal(line) else {
                report.discarded += 1;
                continue;
            };
            if checksum(seq, &action, &args) != sum {
                report.discarded += 1;
                break;
            }
            replay(&action, &args);
            report.replayed += 1;
            self.seq.set(seq);
        }
        self.state.status.set(PersistStatus::Recovered);
        Ok(report)
    }
}

fn journal_entry(seq: u64, action: &str, args: &str) -> String {
    let sum = checksum(seq, action, args);
    format!(
        "{{\"seq\":{},\"action\":{},\"args\":{},\"checksum\":\"{:016x}\"}}",
        seq,
        json_string(action),
        json_string(args),
        sum
    )
}

fn json_string(text: &str) -> String {
    to_json_string(&Value::String(text.to_owned())).unwrap_or_else(|_| "\"\"".to_owned())
}

fn parse_journal(line: &str) -> Result<(u64, String, String, u64), ()> {
    let root = parse(line).map_err(|_| ())?;
    let seq = root.get("seq").and_then(Value::as_f64).ok_or(())?;
    if seq < 0.0 || seq.fract() != 0.0 {
        return Err(());
    }
    let action = root
        .get("action")
        .and_then(Value::as_str)
        .ok_or(())?
        .to_owned();
    let args = root
        .get("args")
        .and_then(Value::as_str)
        .ok_or(())?
        .to_owned();
    let sum = root.get("checksum").and_then(Value::as_str).ok_or(())?;
    let sum = u64::from_str_radix(sum, 16).map_err(|_| ())?;
    Ok((seq as u64, action, args, sum))
}

/// Clears the snapshot and journal for one scope key.
pub fn clear_persisted(storage: &dyn KeyValueStore, key: &str) {
    storage.remove(&snapshot_key(&namespaced_key(key)));
    storage.remove(&journal_key(&namespaced_key(key)));
}
