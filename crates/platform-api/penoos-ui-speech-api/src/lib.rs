//! Platform-neutral TTS and ASR contracts.

use std::fmt;

/// Speech permission status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeechPermission {
    /// Not asked.
    Unknown,
    /// Permission granted.
    Granted,
    /// Permission denied.
    Denied,
}

/// A voice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Voice {
    /// Voice id.
    pub id: String,
    /// Language tag.
    pub locale: String,
    /// Whether it is installed locally.
    pub local: bool,
}

/// TTS options.
#[derive(Clone, Debug, PartialEq)]
pub struct TtsOptions {
    /// Voice id.
    pub voice: Option<String>,
    /// Speed, 0.5 to 2.0.
    pub rate: f32,
    /// Pitch, 0.5 to 2.0.
    pub pitch: f32,
    /// Volume, 0.0 to 1.0.
    pub volume: f32,
}

impl Default for TtsOptions {
    fn default() -> Self {
        Self {
            voice: None,
            rate: 1.0,
            pitch: 1.0,
            volume: 1.0,
        }
    }
}

/// An ASR result.
#[derive(Clone, Debug, PartialEq)]
pub struct AsrResult {
    /// Recognized text.
    pub text: String,
    /// Confidence from 0 to 1.
    pub confidence: f32,
    /// Whether the utterance is complete.
    pub final_result: bool,
}

/// Speech error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpeechError {
    /// Permission is not granted.
    Permission,
    /// Text or result is too large.
    Limit(String),
    /// The platform backend failed.
    Backend(String),
}

impl fmt::Display for SpeechError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Permission => f.write_str("speech permission is not granted"),
            Self::Limit(s) => write!(f, "speech limit: {s}"),
            Self::Backend(s) => write!(f, "speech backend: {s}"),
        }
    }
}

impl std::error::Error for SpeechError {}

/// TTS and ASR backend contract.
pub trait Speech {
    /// Returns available voices.
    fn voices(&self) -> Vec<Voice>;

    /// Speaks `text`; no text over 4096 characters is accepted.
    fn speak(&mut self, text: &str, options: &TtsOptions) -> Result<u64, SpeechError>;

    /// Stops utterance `id`.
    fn stop(&mut self, id: u64) -> Result<(), SpeechError>;

    /// Starts a bounded utterance. The backend invokes `on_result` for partial and final text.
    fn listen(
        &mut self,
        locale: &str,
        on_result: Box<dyn FnMut(AsrResult)>,
    ) -> Result<u64, SpeechError>;
}
