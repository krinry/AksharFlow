use aksharflow_core::adaptive::StartingLevel;
use aksharflow_core::keymap::{KeyInputEvent, LayoutKind, layout_keycaps};
use aksharflow_core::session::SessionEngine;
use aksharflow_core::storage::{AppSettings, MemoryStorage};
use serde_json::to_string;
use wasm_bindgen::prelude::*;

fn js_err(err: impl ToString) -> JsValue {
    JsValue::from_str(&err.to_string())
}

fn parse_layout(layout: &str) -> Result<LayoutKind, JsValue> {
    match layout {
        "en_qwerty" => Ok(LayoutKind::EnQwerty),
        "hi_inscript" => Ok(LayoutKind::HiInscript),
        "hi_remington_gail" => Ok(LayoutKind::HiRemingtonGail),
        other => Err(js_err(format!("Unknown layout: {other}"))),
    }
}

fn json_ok<T: serde::Serialize>(val: &T) -> Result<String, JsValue> {
    to_string(val).map_err(js_err)
}

#[wasm_bindgen]
pub struct WasmEngine {
    inner: SessionEngine,
}

#[wasm_bindgen]
impl WasmEngine {
    /// Creates a new browser-hosted typing engine, optionally restoring a v1 JSON backup.
    #[wasm_bindgen(constructor)]
    pub fn new(backup_json: Option<String>) -> Result<WasmEngine, JsValue> {
        let storage = match backup_json {
            Some(raw) if !raw.trim().is_empty() => {
                MemoryStorage::from_backup_json(&raw).unwrap_or_else(|_| MemoryStorage::new())
            }
            _ => MemoryStorage::new(),
        };
        let inner = SessionEngine::with_storage(storage).map_err(js_err)?;
        Ok(Self { inner })
    }

    pub fn get_bootstrap_state(&mut self, words_per_line: Option<u32>) -> Result<String, JsValue> {
        let boot = self
            .inner
            .bootstrap(words_per_line.map(|n| n as usize))
            .map_err(js_err)?;
        json_ok(&boot)
    }

    pub fn start_session(
        &mut self,
        layout: &str,
        words_per_line: Option<u32>,
    ) -> Result<String, JsValue> {
        let layout = parse_layout(layout)?;
        let count = words_per_line.map(|n| n as usize);
        self.inner.start_session(layout, count).map_err(js_err)?;
        let boot = self.inner.bootstrap(count).map_err(js_err)?;
        json_ok(&boot)
    }

    pub fn start_weak_key_drill(
        &mut self,
        layout: &str,
        focus_key_ids_json: &str,
        words_per_line: Option<u32>,
    ) -> Result<String, JsValue> {
        let layout = parse_layout(layout)?;
        let keys: Vec<String> = serde_json::from_str(focus_key_ids_json).map_err(js_err)?;
        let boot = self
            .inner
            .start_weak_key_drill(layout, keys, words_per_line.map(|n| n as usize))
            .map_err(js_err)?;
        json_ok(&boot)
    }

    pub fn start_exam_session(
        &mut self,
        layout: &str,
        passage_content: &str,
        duration_secs: u32,
        allow_backspace: bool,
    ) -> Result<String, JsValue> {
        let layout = parse_layout(layout)?;
        let snap = self
            .inner
            .start_exam_session(layout, passage_content.to_string(), duration_secs, allow_backspace)
            .map_err(js_err)?;
        json_ok(&snap)
    }

    pub fn get_jungle_roadmap(&self, layout: &str) -> Result<String, JsValue> {
        let layout = parse_layout(layout)?;
        let roadmap = self.inner.get_jungle_roadmap(layout).map_err(js_err)?;
        json_ok(&roadmap)
    }

    pub fn start_jungle_lesson(
        &mut self,
        layout: &str,
        lesson_id: &str,
    ) -> Result<String, JsValue> {
        let layout = parse_layout(layout)?;
        let snap = self
            .inner
            .start_jungle_lesson(layout, lesson_id)
            .map_err(js_err)?;
        json_ok(&snap)
    }

    pub fn complete_jungle_lesson(
        &mut self,
        net_wpm: Option<f64>,
        accuracy: Option<f64>,
        errors: Option<u32>,
        keystrokes: Option<u32>,
    ) -> Result<String, JsValue> {
        let res = self
            .inner
            .complete_jungle_lesson(net_wpm, accuracy, errors, keystrokes)
            .map_err(js_err)?;
        json_ok(&res)
    }

    pub fn resolve_game_keystroke(
        &mut self,
        event_json: &str,
        candidate_words_json: &str,
    ) -> Result<String, JsValue> {
        let event: KeyInputEvent = serde_json::from_str(event_json).map_err(js_err)?;
        let candidates: Vec<String> = serde_json::from_str(candidate_words_json).map_err(js_err)?;
        let res = self
            .inner
            .resolve_game_keystroke(&event, candidates)
            .map_err(js_err)?;
        json_ok(&res)
    }

    pub fn process_key_event(&mut self, event_json: &str) -> Result<String, JsValue> {
        let event: KeyInputEvent = serde_json::from_str(event_json).map_err(js_err)?;
        let delta = self.inner.process_key(&event).map_err(js_err)?;
        json_ok(&delta)
    }

    pub fn finish_session(&mut self) -> Result<String, JsValue> {
        let summary = self.inner.finish_session().map_err(js_err)?;
        json_ok(&summary)
    }

    pub fn get_analytics(&self, layout: &str) -> Result<String, JsValue> {
        let layout = parse_layout(layout)?;
        let analytics = self.inner.analytics(layout).map_err(js_err)?;
        json_ok(&analytics)
    }

    pub fn update_settings(&mut self, settings_json: &str) -> Result<String, JsValue> {
        let settings: AppSettings = serde_json::from_str(settings_json).map_err(js_err)?;
        let saved = self.inner.update_settings(settings).map_err(js_err)?;
        json_ok(&saved)
    }

    pub fn export_backup_json(&self) -> Result<String, JsValue> {
        self.inner.export_backup_json().map_err(js_err)
    }

    pub fn import_backup_json(&mut self, raw_json: &str, replace: bool) -> Result<String, JsValue> {
        let boot = self
            .inner
            .import_backup_json(raw_json, replace)
            .map_err(js_err)?;
        json_ok(&boot)
    }

    pub fn reset_layout_progress(&mut self, layout: &str) -> Result<String, JsValue> {
        let layout = parse_layout(layout)?;
        let boot = self.inner.reset_layout_progress(layout).map_err(js_err)?;
        json_ok(&boot)
    }

    pub fn apply_starting_level(&mut self, layout: &str, level: &str) -> Result<String, JsValue> {
        let layout = parse_layout(layout)?;
        let parsed_level = match level {
            "intermediate" => StartingLevel::Intermediate,
            "exam_speed" => StartingLevel::ExamSpeed,
            _ => StartingLevel::Beginner,
        };
        let boot = self
            .inner
            .apply_starting_level(layout, parsed_level)
            .map_err(js_err)?;
        json_ok(&boot)
    }

    pub fn list_exam_passages(&self) -> Result<String, JsValue> {
        let passages = self.inner.list_exam_passages().map_err(js_err)?;
        json_ok(&passages)
    }

    pub fn save_custom_passage(
        &mut self,
        title: &str,
        language: &str,
        content: &str,
    ) -> Result<String, JsValue> {
        let saved = self
            .inner
            .save_custom_passage(title.to_string(), language.to_string(), content.to_string())
            .map_err(js_err)?;
        json_ok(&saved)
    }

    pub fn list_custom_passages(&self) -> Result<String, JsValue> {
        let passages = self.inner.list_custom_passages().map_err(js_err)?;
        json_ok(&passages)
    }

    pub fn get_layout_keycaps(&self, layout: &str) -> Result<String, JsValue> {
        let layout = parse_layout(layout)?;
        json_ok(&layout_keycaps(layout))
    }
}
