//! Embedded local AI model registry and inference budgets.
//!
//! No model runtime or network dependency lives in this crate. It validates model records,
//! consent, licence, size and energy budgets before a runtime loads a model. A runtime that
//! implements [`Inference`] runs the model offline and reports measurable use.

use std::collections::BTreeMap;
use std::fmt;

/// Consent for running a model on this device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Consent {
    /// The app has not asked or the user has not decided.
    Unknown,
    /// The user asked to run this model here.
    Granted,
    /// The user refused.
    Denied,
}

/// Model licence status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Licence {
    /// An allowed open or redistributable licence.
    Allowed,
    /// The licence needs a manual review.
    ReviewRequired,
    /// The licence does not allow the requested use.
    Denied,
}

/// Limits that keep a model from freezing or draining the device.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Budget {
    /// Maximum resident memory in MiB.
    pub max_memory_mib: u64,
    /// Maximum inference time in milliseconds.
    pub max_ms: u64,
    /// Maximum energy in millijoules, where 0 means no energy budget.
    pub max_energy_mj: u64,
}

impl Default for Budget {
    fn default() -> Self {
        Self {
            max_memory_mib: 1024,
            max_ms: 5_000,
            max_energy_mj: 0,
        }
    }
}

/// A model available offline.
#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    /// Stable model id.
    pub id: String,
    /// Human-readable name.
    pub name: String,
    /// Pinned SHA-256 of the exact bytes.
    pub sha256: String,
    /// File size in bytes.
    pub bytes: u64,
    /// Licence.
    pub licence: Licence,
}

/// A model registry error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistryError {
    /// The id or SHA-256 is invalid.
    Invalid(String),
    /// The model is duplicate or unknown.
    Duplicate(String),
    /// The model is not in the registry.
    Unknown(String),
    /// Consent or licence blocks the model.
    Consent(String),
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(s) => write!(f, "invalid model record: {s}"),
            Self::Duplicate(s) => write!(f, "model `{s}` is already registered"),
            Self::Unknown(s) => write!(f, "model `{s}` is not registered"),
            Self::Consent(s) => write!(f, "model `{s}` is blocked by consent or licence"),
        }
    }
}

impl std::error::Error for RegistryError {}

/// A model registry.
#[derive(Clone, Debug, Default)]
pub struct Registry {
    models: BTreeMap<String, Model>,
    consent: BTreeMap<String, Consent>,
}

impl Registry {
    /// An empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers `model` after checking the hash and licence.
    pub fn register(&mut self, model: Model) -> std::result::Result<(), RegistryError> {
        if model.id.is_empty()
            || model.id.len() > 128
            || model.sha256.len() != 64
            || !model.sha256.chars().all(|c| c.is_ascii_hexdigit())
        {
            return Err(RegistryError::Invalid(model.id));
        }
        if model.licence == Licence::Denied {
            return Err(RegistryError::Consent(model.id));
        }
        if self.models.contains_key(&model.id) {
            return Err(RegistryError::Duplicate(model.id));
        }
        self.consent
            .entry(model.id.clone())
            .or_insert(Consent::Unknown);
        self.models.insert(model.id.clone(), model);
        Ok(())
    }

    /// Sets consent for `id`.
    pub fn consent(
        &mut self,
        id: &str,
        consent: Consent,
    ) -> std::result::Result<(), RegistryError> {
        if !self.models.contains_key(id) {
            return Err(RegistryError::Unknown(id.to_owned()));
        }
        self.consent.insert(id.to_owned(), consent);
        Ok(())
    }

    /// Returns a model only after consent and licence allow it.
    pub fn allowed(&self, id: &str) -> std::result::Result<&Model, RegistryError> {
        let model = self
            .models
            .get(id)
            .ok_or_else(|| RegistryError::Unknown(id.to_owned()))?;
        if model.licence == Licence::Denied
            || self.consent.get(id).copied().unwrap_or(Consent::Unknown) != Consent::Granted
        {
            return Err(RegistryError::Consent(id.to_owned()));
        }
        Ok(model)
    }

    /// The model ids.
    pub fn ids(&self) -> Vec<String> {
        self.models.keys().cloned().collect()
    }
}

/// Usage reported after an inference.
#[derive(Clone, Debug, PartialEq)]
pub struct Usage {
    /// Resident memory in MiB.
    pub memory_mib: u64,
    /// Time in milliseconds.
    pub ms: u64,
    /// Energy in millijoules.
    pub energy_mj: u64,
}

/// An inference result.
#[derive(Clone, Debug, PartialEq)]
pub struct InferenceResult {
    /// Model output.
    pub text: String,
    /// Measured use.
    pub usage: Usage,
}

/// A runtime that can run a model offline.
pub trait Inference {
    /// Runs `prompt` with `model`, returns an error outside its budget.
    fn infer(
        &mut self,
        model: &Model,
        prompt: &str,
        budget: Budget,
    ) -> std::result::Result<InferenceResult, String>;
}
