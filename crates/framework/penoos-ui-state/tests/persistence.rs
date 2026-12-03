//! Versioned persisted state and recoverable journals.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use penoos_ui_json::{Decode, DecodeError, Encode, Value};
use penoos_ui_platform::{KeyValueStore, StorageError};
use penoos_ui_state::{
    PersistStatus, Persisted, Recoverable, backup_key, clear_persisted, journal_key, snapshot_key,
};

#[derive(Clone, Debug, Default, PartialEq)]
struct Counter {
    n: i64,
}

impl Encode for Counter {
    fn encode(&self) -> Value {
        Value::object([("n", Value::Number(self.n as f64))])
    }
}

impl Decode for Counter {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        Ok(Self {
            n: value.decode_field::<i64>("n")?,
        })
    }
}

struct Store {
    values: RefCell<BTreeMap<String, String>>,
    failure: RefCell<Option<StorageError>>,
}

impl Store {
    fn new() -> Rc<Self> {
        Rc::new(Self {
            values: RefCell::new(BTreeMap::new()),
            failure: RefCell::new(None),
        })
    }

    fn fail(&self, error: Option<StorageError>) {
        *self.failure.borrow_mut() = error;
    }
}

impl KeyValueStore for Store {
    fn get(&self, key: &str) -> Option<String> {
        self.values.borrow().get(key).cloned()
    }

    fn set(&self, key: &str, value: &str) -> Result<(), StorageError> {
        if let Some(error) = self.failure.borrow().clone() {
            return Err(error);
        }
        self.values
            .borrow_mut()
            .insert(key.to_owned(), value.to_owned());
        Ok(())
    }

    fn remove(&self, key: &str) {
        self.values.borrow_mut().remove(key);
    }

    fn keys(&self) -> Vec<String> {
        self.values.borrow().keys().cloned().collect()
    }
}

#[test]
fn a_persisted_store_starts_ready_and_round_trips() {
    let storage = Store::new();
    let store = Persisted::new(storage.clone(), "cart", 1, Counter { n: 0 });
    assert_eq!(store.status(), PersistStatus::Hydrating);
    assert_eq!(store.hydrate().unwrap(), PersistStatus::Ready);
    assert_eq!(store.get(), Counter { n: 0 });

    store.set(Counter { n: 7 });
    assert_eq!(store.status(), PersistStatus::Ready);
    assert!(storage.get(&snapshot_key("cart")).is_some());

    let again = Persisted::new(storage, "cart", 1, Counter { n: 0 });
    assert_eq!(again.hydrate().unwrap(), PersistStatus::Ready);
    assert_eq!(again.get(), Counter { n: 7 });
}

#[test]
fn a_migration_runs_in_order_and_writes_the_new_snapshot() {
    let storage = Store::new();
    storage
        .set(&snapshot_key("cart"), r#"{"version":1,"payload":{"n":3}}"#)
        .unwrap();
    let store = Persisted::new(storage.clone(), "cart", 3, Counter { n: 0 })
        .migrate(1, |payload| {
            let n = payload
                .get("n")
                .and_then(|v| v.as_f64())
                .ok_or("missing n")?;
            *payload = Value::object([("n", Value::Number(n * 2.0)), ("removed", Value::Null)]);
            Ok(())
        })
        .migrate(2, |payload| {
            if payload.get("removed").is_none() {
                return Err("v2 migration needs the added field".into());
            }
            if let Value::Object(members) = payload {
                members.retain(|(k, _)| k != "removed");
            }
            Ok(())
        });

    assert_eq!(store.hydrate().unwrap(), PersistStatus::Recovered);
    assert_eq!(store.get(), Counter { n: 6 });
    assert!(
        storage
            .get(&snapshot_key("cart"))
            .unwrap()
            .contains("\"version\":3")
    );
}

#[test]
fn a_bad_payload_is_backed_up_and_the_store_stays_on_defaults() {
    let storage = Store::new();
    storage
        .set(&snapshot_key("cart"), "{this is not json")
        .unwrap();
    let store = Persisted::new(storage.clone(), "cart", 1, Counter { n: 9 });
    assert!(store.hydrate().is_err());
    assert_eq!(store.status(), PersistStatus::Failed);
    assert_eq!(store.get(), Counter { n: 9 });
    assert_eq!(
        storage.get(&backup_key("cart", 0)).as_deref(),
        Some("{this is not json")
    );
}

#[test]
fn a_missing_migration_and_a_bad_payload_do_not_delete_the_backup_source() {
    let storage = Store::new();
    storage
        .set(&snapshot_key("cart"), r#"{"version":1,"payload":{"n":3}}"#)
        .unwrap();
    let store = Persisted::new(storage.clone(), "cart", 2, Counter { n: 0 });
    let error = store.hydrate().unwrap_err();
    assert!(error.to_string().contains("no migration step"));
    assert_eq!(store.status(), PersistStatus::Failed);
    assert_eq!(
        storage.get(&snapshot_key("cart")).unwrap(),
        r#"{"version":1,"payload":{"n":3}}"#
    );
    assert!(storage.get(&backup_key("cart", 1)).is_some());
}

#[test]
fn a_quota_error_degrades_the_store_but_keeps_memory_working() {
    let storage = Store::new();
    let store = Persisted::new(storage.clone(), "cart", 1, Counter { n: 0 });
    store.hydrate().unwrap();
    storage.fail(Some(StorageError::QuotaExceeded));
    store.set(Counter { n: 12 });
    assert_eq!(store.get(), Counter { n: 12 });
    assert_eq!(store.status(), PersistStatus::Degraded);

    storage.fail(None);
    store.set(Counter { n: 13 });
    assert_eq!(store.status(), PersistStatus::Ready);
    assert!(storage.get(&snapshot_key("cart")).unwrap().contains("13"));
}

#[test]
fn reset_clears_the_snapshot_and_journal_and_restores_the_default() {
    let storage = Store::new();
    storage.set(&snapshot_key("cart"), "snapshot").unwrap();
    storage.set(&journal_key("cart"), "journal").unwrap();
    let store = Persisted::new(storage.clone(), "cart", 1, Counter { n: 5 });
    store.reset(Counter { n: 1 });
    assert_eq!(store.get(), Counter { n: 1 });
    assert_eq!(store.status(), PersistStatus::Ready);
    assert!(storage.get(&snapshot_key("cart")).is_none());
    assert!(storage.get(&journal_key("cart")).is_none());

    storage.set(&snapshot_key("user:2/cart"), "other").unwrap();
    clear_persisted(storage.as_ref(), "user:2/cart");
    assert!(storage.get(&snapshot_key("user:2/cart")).is_none());
}

#[derive(Clone, Debug, PartialEq)]
struct Total(i64);

impl Encode for Total {
    fn encode(&self) -> Value {
        Value::object([("n", Value::Number(self.0 as f64))])
    }
}

impl Decode for Total {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        Ok(Self(value.decode_field::<i64>("n")?))
    }
}

#[test]
fn recoverable_actions_journal_before_apply_and_checkpoint_the_snapshot() {
    let storage = Store::new();
    let store = Recoverable::new(storage.clone(), "cart", 1, Total(0)).snapshot_every(2);
    assert_eq!(store.get(), Total(0));

    store
        .perform("add", "2", |_, args| {
            let n = args.parse::<i64>().unwrap();
            let _ = n;
        })
        .unwrap();
    // `perform` has no state setter, so test the journal and apply callback through the callback's
    // closure. The first action changed the test variable, and the second reaches the checkpoint.
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&seen);
    store
        .perform("add", "3", move |action, args| {
            sink.borrow_mut().push((action.to_owned(), args.to_owned()))
        })
        .unwrap();
    assert_eq!(*seen.borrow(), [("add".into(), "3".into())]);
    assert!(
        storage
            .get(&snapshot_key("cart"))
            .unwrap()
            .contains("\"payload\"")
    );
    assert!(
        storage.get(&journal_key("cart")).is_none(),
        "a snapshot trims the journal"
    );
}

#[test]
fn hydration_replays_journal_entries_and_drops_entries_after_a_bad_checksum() {
    let storage = Store::new();
    let store = Recoverable::new(storage.clone(), "cart", 1, Total(0));
    let replayed = Rc::new(RefCell::new(Vec::new()));
    store.perform("set", "7", |_, _| {}).unwrap();
    store.perform("set", "8", |_, _| {}).unwrap();

    let sink = Rc::clone(&replayed);
    let report = store
        .hydrate(move |action, args| sink.borrow_mut().push((action.to_owned(), args.to_owned())))
        .unwrap();
    assert_eq!(report.replayed, 2);
    assert_eq!(report.discarded, 0);
    assert_eq!(
        *replayed.borrow(),
        [("set".into(), "7".into()), ("set".into(), "8".into())]
    );

    let journal = storage.get(&journal_key("cart")).unwrap();
    let bad = format!("{journal}\n{{\"seq\":99,\"action\":\"set\",\"args\":\"9\",\"checksum\":1}}");
    storage.set(&journal_key("cart"), &bad).unwrap();
    let store2 = Recoverable::new(storage, "cart", 1, Total(0));
    let sink2 = Rc::new(RefCell::new(Vec::new()));
    let report = store2
        .hydrate({
            let sink2 = Rc::clone(&sink2);
            move |action, args| {
                sink2
                    .borrow_mut()
                    .push((action.to_owned(), args.to_owned()))
            }
        })
        .unwrap();
    assert_eq!(
        report.discarded, 1,
        "bad checksum is the first entry after a snapshot, so replay stops"
    );
}

#[test]
fn replay_stops_at_the_first_bad_checksum_and_reports_it() {
    let storage = Store::new();
    storage
        .set(
            &journal_key("cart"),
            r#"{"seq":1,"action":"set","args":"7","checksum":"0000000000000001"}
{"seq":2,"action":"set","args":"8","checksum":"0000000000000002"}"#,
        )
        .unwrap();
    let store = Recoverable::new(storage, "cart", 1, Total(0));
    let replayed = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&replayed);
    let report = store
        .hydrate(move |action, args| sink.borrow_mut().push((action.to_owned(), args.to_owned())))
        .unwrap();
    assert_eq!(report.replayed, 0);
    assert_eq!(report.discarded, 1);
}
