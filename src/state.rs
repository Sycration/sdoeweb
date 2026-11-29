//! The state a page carries between requests: the project text, the undo
//! and redo history and the page settings. It travels as one opaque form
//! field (JSON, deflated, base64); the server keeps nothing.

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use flate2::{Compression, read::DeflateDecoder, write::DeflateEncoder};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::{Read, Write};

/// Most steps kept in each direction.
const HISTORY_STEPS: usize = 40;
/// Largest decoded state accepted.
const MAX_DECODED: u64 = 256 << 20;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct State {
    /// Project file text; empty for a new project.
    #[serde(default)]
    pub project: String,
    /// Earlier project texts, oldest first.
    #[serde(default)]
    pub undo: Vec<String>,
    /// Undone project texts, the next redo last.
    #[serde(default)]
    pub redo: Vec<String>,
    /// Form values kept across pages (selected method, plot settings, …).
    #[serde(default)]
    pub ui: BTreeMap<String, String>,
    /// Page shown last.
    #[serde(default)]
    pub tab: String,
}

impl State {
    pub fn decode(s: &str) -> Result<State, String> {
        let raw = URL_SAFE_NO_PAD.decode(s.trim()).map_err(|_| "the page state is damaged".to_string())?;
        let mut json = Vec::new();
        DeflateDecoder::new(&raw[..])
            .take(MAX_DECODED)
            .read_to_end(&mut json)
            .map_err(|_| "the page state is damaged".to_string())?;
        serde_json::from_slice(&json).map_err(|_| "the page state is damaged".to_string())
    }

    pub fn encode(&self) -> String {
        let json = serde_json::to_vec(self).unwrap_or_default();
        let mut enc = DeflateEncoder::new(Vec::new(), Compression::new(6));
        let _ = enc.write_all(&json);
        let raw = enc.finish().unwrap_or_default();
        URL_SAFE_NO_PAD.encode(raw)
    }

    /// Records `previous` as an undo step; a new change drops the redo steps.
    pub fn push_undo(&mut self, previous: String) {
        self.undo.push(previous);
        self.redo.clear();
    }

    /// Drops the oldest history steps until the encoded state fits `max_bytes`
    /// (at least the project itself stays). Returns the encoded state.
    pub fn encode_within(&mut self, max_bytes: usize) -> String {
        while self.undo.len() > HISTORY_STEPS {
            self.undo.remove(0);
        }
        while self.redo.len() > HISTORY_STEPS {
            self.redo.remove(0);
        }
        let mut out = self.encode();
        while out.len() > max_bytes && (!self.undo.is_empty() || !self.redo.is_empty()) {
            if self.undo.len() >= self.redo.len() {
                self.undo.remove(0);
            } else {
                self.redo.remove(0);
            }
            out = self.encode();
        }
        out
    }
}
