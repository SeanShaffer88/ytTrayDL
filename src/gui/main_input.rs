//! In-memory state for the explicit manual-link editor. No OS access or I/O.
#![cfg_attr(not(windows), allow(dead_code))]
use yttraydl::url_detect::{parse_batch_input, BatchInput, BatchInputError, MAX_BATCH_BYTES};

pub(super) struct MainInput {
    pub text: String,
    pub preview: Result<BatchInput, BatchInputError>,
    pub feedback: Option<String>,
    cleared: Option<String>,
}
impl Default for MainInput {
    fn default() -> Self {
        Self {
            text: String::new(),
            preview: Ok(BatchInput::default()),
            feedback: None,
            cleared: None,
        }
    }
}
impl MainInput {
    pub fn refresh(&mut self) {
        self.preview = parse_batch_input(&self.text);
    }
    pub fn append_paste(&mut self, text: &str) {
        let separator = if !self.text.is_empty() && !self.text.ends_with('\n') {
            "\n"
        } else {
            ""
        };
        if self
            .text
            .len()
            .saturating_add(separator.len())
            .saturating_add(text.len())
            > MAX_BATCH_BYTES
        {
            self.feedback = Some("Paste would exceed 64 KiB. Your current text was kept.".into());
            return;
        }
        self.text.push_str(separator);
        self.text.push_str(text);
        self.feedback = None;
        self.refresh();
    }
    pub fn clear(&mut self) {
        if !self.text.is_empty() {
            self.cleared = Some(std::mem::take(&mut self.text));
            self.feedback = None;
            self.refresh();
        }
    }
    pub fn can_undo_clear(&self) -> bool {
        self.text.is_empty() && self.cleared.is_some()
    }
    pub fn undo_clear(&mut self) {
        if self.can_undo_clear() {
            self.text = self.cleared.take().unwrap();
            self.feedback = None;
            self.refresh();
        }
    }
    pub fn accepted(&mut self, remaining: String, feedback: String) {
        self.cleared = None;
        self.text = remaining;
        self.feedback = Some(feedback);
        self.refresh();
    }
}
