//! Async string key-value store over IndexedDB.
//!
//! Each operation runs in its own transaction. A write resolves only after the
//! transaction commits, so a resolved `put` survives a page reload.

use js_sys::{Array, Function, Promise};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Event, IdbDatabase, IdbObjectStore, IdbRequest, IdbTransaction, IdbTransactionMode};

use crate::error::{describe, WebError};

/// An open IndexedDB database with one object store of string keys and values.
pub struct IndexedDb {
    db: IdbDatabase,
    store: String,
}

impl IndexedDb {
    /// Opens (creating when needed) database `name` and its object store `store`.
    ///
    /// # Errors
    ///
    /// Returns [`WebError::Missing`] when IndexedDB is unavailable, and
    /// [`WebError::Js`] when the open request fails.
    pub async fn open(name: &str, store: &str) -> Result<Self, WebError> {
        let factory = web_sys::window()
            .ok_or(WebError::Missing("window"))?
            .indexed_db()
            .map_err(WebError::from_js)?
            .ok_or(WebError::Missing("indexedDB"))?;
        let request = factory.open_with_u32(name, 1).map_err(WebError::from_js)?;

        let upgrade_request = request.clone();
        let store_name = store.to_owned();
        let on_upgrade = Closure::once_into_js(move |_: Event| {
            if let Ok(db) = upgrade_request
                .result()
                .and_then(|v| v.dyn_into::<IdbDatabase>())
            {
                // A store that already exists is left as is; creation only runs on the first open.
                let _ = db.create_object_store(&store_name);
            }
        });
        request.set_onupgradeneeded(Some(on_upgrade.unchecked_ref()));

        let base: &IdbRequest = request.as_ref();
        let result = await_request(base.clone()).await?;
        let db = result
            .dyn_into::<IdbDatabase>()
            .map_err(|_| WebError::Missing("IdbDatabase"))?;
        Ok(Self {
            db,
            store: store.to_owned(),
        })
    }

    /// Returns the stored value for `key`, or `None` when absent.
    pub async fn get(&self, key: &str) -> Result<Option<String>, WebError> {
        let (_tx, store) = self.transaction(IdbTransactionMode::Readonly)?;
        let request = store
            .get(&JsValue::from_str(key))
            .map_err(WebError::from_js)?;
        let value = await_request(request).await?;
        Ok(value.as_string())
    }

    /// Stores `value` under `key`, replacing any previous value. Resolves after commit.
    pub async fn put(&self, key: &str, value: &str) -> Result<(), WebError> {
        let (tx, store) = self.transaction(IdbTransactionMode::Readwrite)?;
        let done = transaction_done(&tx);
        let request = store
            .put_with_key(&JsValue::from_str(value), &JsValue::from_str(key))
            .map_err(WebError::from_js)?;
        await_request(request).await?;
        done.await
    }

    /// Removes `key`. Removing a missing key is not an error. Resolves after commit.
    pub async fn delete(&self, key: &str) -> Result<(), WebError> {
        let (tx, store) = self.transaction(IdbTransactionMode::Readwrite)?;
        let done = transaction_done(&tx);
        let request = store
            .delete(&JsValue::from_str(key))
            .map_err(WebError::from_js)?;
        await_request(request).await?;
        done.await
    }

    /// Returns every key in the store, in ascending order.
    pub async fn keys(&self) -> Result<Vec<String>, WebError> {
        let (_tx, store) = self.transaction(IdbTransactionMode::Readonly)?;
        let request = store.get_all_keys().map_err(WebError::from_js)?;
        let value = await_request(request).await?;
        Ok(Array::from(&value)
            .iter()
            .filter_map(|k| k.as_string())
            .collect())
    }

    fn transaction(
        &self,
        mode: IdbTransactionMode,
    ) -> Result<(IdbTransaction, IdbObjectStore), WebError> {
        let tx = self
            .db
            .transaction_with_str_and_mode(&self.store, mode)
            .map_err(WebError::from_js)?;
        let store = tx.object_store(&self.store).map_err(WebError::from_js)?;
        Ok((tx, store))
    }
}

/// Resolves with the request result on success and rejects with the DOM error otherwise.
///
/// The listeners are attached synchronously, before the caller yields, so no event is missed.
async fn await_request(request: IdbRequest) -> Result<JsValue, WebError> {
    let promise = Promise::new(&mut |resolve: Function, reject: Function| {
        let ok_request = request.clone();
        let on_success = Closure::once_into_js(move |_: Event| {
            let value = ok_request.result().unwrap_or(JsValue::UNDEFINED);
            let _ = resolve.call1(&JsValue::NULL, &value);
        });
        let err_request = request.clone();
        let on_error = Closure::once_into_js(move |_: Event| {
            let reason = err_request
                .error()
                .ok()
                .flatten()
                .map(|e| e.message())
                .unwrap_or_else(|| "IndexedDB request failed".to_owned());
            let _ = reject.call1(&JsValue::NULL, &JsValue::from_str(&reason));
        });
        request.set_onsuccess(Some(on_success.unchecked_ref()));
        request.set_onerror(Some(on_error.unchecked_ref()));
    });
    JsFuture::from(promise)
        .await
        .map_err(|e| WebError::Js(describe(&e)))
}

/// Resolves when the transaction commits, and rejects if it errors or aborts.
///
/// Call this before the awaited request so the commit listener is in place.
async fn transaction_done(tx: &IdbTransaction) -> Result<(), WebError> {
    let promise = Promise::new(&mut |resolve: Function, reject: Function| {
        let on_complete = Closure::once_into_js(move |_: Event| {
            let _ = resolve.call0(&JsValue::NULL);
        });
        let on_failure = Closure::once_into_js(move |_: Event| {
            let _ = reject.call1(
                &JsValue::NULL,
                &JsValue::from_str("IndexedDB transaction failed"),
            );
        });
        tx.set_oncomplete(Some(on_complete.unchecked_ref()));
        tx.set_onerror(Some(on_failure.unchecked_ref()));
        tx.set_onabort(Some(on_failure.unchecked_ref()));
    });
    JsFuture::from(promise)
        .await
        .map(|_| ())
        .map_err(|e| WebError::Js(describe(&e)))
}
