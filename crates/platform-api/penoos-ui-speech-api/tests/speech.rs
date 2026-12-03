//! Speech TTS/ASR contracts.

use penoos_ui_speech_api::{AsrResult, Speech, SpeechError, TtsOptions, Voice};

struct TestSpeech;
impl Speech for TestSpeech {
    fn voices(&self) -> Vec<Voice> {
        vec![Voice {
            id: "en".into(),
            locale: "en-US".into(),
            local: true,
        }]
    }
    fn speak(&mut self, text: &str, _: &TtsOptions) -> Result<u64, SpeechError> {
        if text.len() > 4096 {
            return Err(SpeechError::Limit("text exceeds 4096 characters".into()));
        }
        Ok(7)
    }
    fn stop(&mut self, _: u64) -> Result<(), SpeechError> {
        Ok(())
    }
    fn listen(
        &mut self,
        locale: &str,
        mut on_result: Box<dyn FnMut(AsrResult)>,
    ) -> Result<u64, SpeechError> {
        if locale.is_empty() {
            return Err(SpeechError::Limit("locale is empty".into()));
        }
        on_result(AsrResult {
            text: "hello".into(),
            confidence: 0.9,
            final_result: true,
        });
        Ok(9)
    }
}

#[test]
fn tts_is_bounded_and_stops_by_id() {
    let mut speech = TestSpeech;
    assert_eq!(speech.speak("hello", &TtsOptions::default()).unwrap(), 7);
    assert!(
        speech
            .speak(&"x".repeat(4097), &TtsOptions::default())
            .is_err()
    );
    assert!(speech.stop(7).is_ok());
}

#[test]
fn asr_reports_final_text_and_requires_a_locale() {
    let mut speech = TestSpeech;
    let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let sink = seen.clone();
    assert_eq!(
        speech
            .listen("en-US", Box::new(move |r| sink.borrow_mut().push(r)))
            .unwrap(),
        9
    );
    assert_eq!(seen.borrow()[0].text, "hello");
    assert!(speech.listen("", Box::new(|_| {})).is_err());
}
