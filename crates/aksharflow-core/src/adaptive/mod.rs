use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};
use rand::Rng;
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};

use crate::corpus::Corpus;
use crate::error::AksharError;
use crate::grapheme::normalize_nfc;
use crate::keymap::{FingerId, LayoutKind, PhysicalKey};
use crate::storage::{AppSettings, KeyStatRecord};

pub const MAX_LATENCY_CAP_MS: f64 = 2500.0;
pub const MIN_SAMPLES_FOR_UNLOCK: u32 = 25;
pub const MIN_SAMPLES_FOR_UNLOCK_ADVANCED: u32 = 35;
const EMA_ALPHA: f64 = 0.22;
const ERROR_EMA_ALPHA: f64 = 0.08;
const DECAY_AFTER_DAYS: f64 = 7.0;
const DECAY_PER_DAY_CONF: f64 = 2.0;
const MAX_DECAY_CONF: f64 = 20.0;

/// Practice sub-modes inside Smart Adaptive v2.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta-types", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum AdaptiveSubMode {
    /// High-variety real words weighted toward weak keys and weak bigrams.
    #[default]
    FlowWords,
    /// Keybr-style pronounceable Markov pseudo-words built from unlocked keys.
    ReflexPseudo,
    /// Targeted drills focused on the learner's slowest / most error-prone 2-key transitions.
    BigramSniper,
    /// Real sentences mixed with capitals, numbers, and punctuation once 15+ keys unlock.
    ExamRhythm,
}

/// Starting skill tier so experienced typists don't have to grind Home Row from scratch.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta-types", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum StartingLevel {
    /// Starts with the initial Home Row keys unlocked.
    #[default]
    Beginner,
    /// Unlocks primary unshifted alphabet / Devanagari core keys immediately.
    Intermediate,
    /// Unlocks every key in the layout so fast typists focus purely on weak keys & speed.
    ExamSpeed,
}

/// Persisted telemetry for a 2-key transition (bigram) such as `th`, `qu`, or `क→ि`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta-types", derive(specta::Type))]
pub struct BigramStatRecord {
    pub layout: LayoutKind,
    /// Canonical transition pair formatted as `prev+next` (or `prevnext` for EN ASCII).
    pub pair: String,
    pub hits: u32,
    pub misses: u32,
    pub ema_error_rate: f64,
    pub ema_latency_ms: f64,
    pub weakness_weight: f64,
    pub last_practiced_at: Option<String>,
    pub updated_at: String,
}

/// Static definition of a progressive key unlock step for a layout.
#[derive(Debug, Clone, Copy)]
pub struct UnlockSpec {
    pub key_id: &'static str,
    pub physical_key: PhysicalKey,
    pub shift: bool,
    pub alt_gr: bool,
    pub initial_unlocked: bool,
}

/// Toast/UI notification payload emitted when a learner unlocks a new key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta-types", derive(specta::Type))]
pub struct UnlockedKeyEvent {
    pub layout: LayoutKind,
    pub key_id: String,
    pub physical_code: String,
    pub requires_shift: bool,
    pub requires_alt_gr: bool,
    pub finger: FingerId,
    pub unlock_order: u32,
    pub total_keys: u32,
}

/// Returns the required sample count before a key counts as mastered.
pub const fn min_samples_for_unlock(unlocked_count: usize) -> u32 {
    if unlocked_count >= 16 {
        MIN_SAMPLES_FOR_UNLOCK_ADVANCED
    } else {
        MIN_SAMPLES_FOR_UNLOCK
    }
}

const EN_QWERTY_SEQUENCE: &[UnlockSpec] = &[
    // Home Row (7 letters initially unlocked)
    UnlockSpec { key_id: "a", physical_key: PhysicalKey::KeyA, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "s", physical_key: PhysicalKey::KeyS, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "d", physical_key: PhysicalKey::KeyD, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "f", physical_key: PhysicalKey::KeyF, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "j", physical_key: PhysicalKey::KeyJ, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "k", physical_key: PhysicalKey::KeyK, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "l", physical_key: PhysicalKey::KeyL, shift: false, alt_gr: false, initial_unlocked: true },
    // Progressive tiers ordered by ergonomic comfort & English frequency
    UnlockSpec { key_id: "e", physical_key: PhysicalKey::KeyE, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "n", physical_key: PhysicalKey::KeyN, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "i", physical_key: PhysicalKey::KeyI, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "r", physical_key: PhysicalKey::KeyR, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "t", physical_key: PhysicalKey::KeyT, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "o", physical_key: PhysicalKey::KeyO, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "g", physical_key: PhysicalKey::KeyG, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "h", physical_key: PhysicalKey::KeyH, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "u", physical_key: PhysicalKey::KeyU, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "c", physical_key: PhysicalKey::KeyC, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "m", physical_key: PhysicalKey::KeyM, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "p", physical_key: PhysicalKey::KeyP, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "w", physical_key: PhysicalKey::KeyW, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "y", physical_key: PhysicalKey::KeyY, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "b", physical_key: PhysicalKey::KeyB, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "v", physical_key: PhysicalKey::KeyV, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "x", physical_key: PhysicalKey::KeyX, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "z", physical_key: PhysicalKey::KeyZ, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "q", physical_key: PhysicalKey::KeyQ, shift: false, alt_gr: false, initial_unlocked: false },
];

const HI_INSCRIPT_SEQUENCE: &[UnlockSpec] = &[
    // Home Row (ो े ् ि ु प र क त च ट)
    UnlockSpec { key_id: "ो", physical_key: PhysicalKey::KeyA, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "े", physical_key: PhysicalKey::KeyS, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "्", physical_key: PhysicalKey::KeyD, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "ि", physical_key: PhysicalKey::KeyF, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "ु", physical_key: PhysicalKey::KeyG, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "प", physical_key: PhysicalKey::KeyH, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "र", physical_key: PhysicalKey::KeyJ, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "क", physical_key: PhysicalKey::KeyK, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "त", physical_key: PhysicalKey::KeyL, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "च", physical_key: PhysicalKey::Semicolon, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "ट", physical_key: PhysicalKey::Quote, shift: false, alt_gr: false, initial_unlocked: true },
    // Progressive Tiers
    UnlockSpec { key_id: "ा", physical_key: PhysicalKey::KeyE, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ी", physical_key: PhysicalKey::KeyR, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "न", physical_key: PhysicalKey::KeyV, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "म", physical_key: PhysicalKey::KeyC, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "स", physical_key: PhysicalKey::KeyM, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ल", physical_key: PhysicalKey::KeyN, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ह", physical_key: PhysicalKey::KeyU, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ब", physical_key: PhysicalKey::KeyY, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ग", physical_key: PhysicalKey::KeyI, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "द", physical_key: PhysicalKey::KeyO, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ज", physical_key: PhysicalKey::KeyP, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "व", physical_key: PhysicalKey::KeyB, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "य", physical_key: PhysicalKey::Slash, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ं", physical_key: PhysicalKey::KeyX, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ू", physical_key: PhysicalKey::KeyT, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ै", physical_key: PhysicalKey::KeyW, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ौ", physical_key: PhysicalKey::KeyQ, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ड", physical_key: PhysicalKey::BracketLeft, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "अ", physical_key: PhysicalKey::KeyD, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "आ", physical_key: PhysicalKey::KeyE, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "इ", physical_key: PhysicalKey::KeyF, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ई", physical_key: PhysicalKey::KeyR, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "उ", physical_key: PhysicalKey::KeyG, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ए", physical_key: PhysicalKey::KeyS, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ख", physical_key: PhysicalKey::KeyK, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "थ", physical_key: PhysicalKey::KeyL, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "फ", physical_key: PhysicalKey::KeyH, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "भ", physical_key: PhysicalKey::KeyY, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ध", physical_key: PhysicalKey::KeyO, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "घ", physical_key: PhysicalKey::KeyI, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "श", physical_key: PhysicalKey::KeyM, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ष", physical_key: PhysicalKey::Comma, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ण", physical_key: PhysicalKey::KeyC, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "छ", physical_key: PhysicalKey::Semicolon, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ठ", physical_key: PhysicalKey::Quote, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "झ", physical_key: PhysicalKey::KeyP, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ढ", physical_key: PhysicalKey::BracketLeft, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ञ", physical_key: PhysicalKey::BracketRight, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ृ", physical_key: PhysicalKey::Equal, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ओ", physical_key: PhysicalKey::KeyA, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ऐ", physical_key: PhysicalKey::KeyW, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "औ", physical_key: PhysicalKey::KeyQ, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ऊ", physical_key: PhysicalKey::KeyT, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ँ", physical_key: PhysicalKey::KeyX, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "़", physical_key: PhysicalKey::BracketRight, shift: false, alt_gr: false, initial_unlocked: false },
];

const HI_REMINGTON_SEQUENCE: &[UnlockSpec] = &[
    // Home Row (10 keys: ं े क ि ह ी र ा स य)
    UnlockSpec { key_id: "ं", physical_key: PhysicalKey::KeyA, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "े", physical_key: PhysicalKey::KeyS, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "क", physical_key: PhysicalKey::KeyD, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "ि", physical_key: PhysicalKey::KeyF, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "ह", physical_key: PhysicalKey::KeyG, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "ी", physical_key: PhysicalKey::KeyH, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "र", physical_key: PhysicalKey::KeyJ, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "ा", physical_key: PhysicalKey::KeyK, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "स", physical_key: PhysicalKey::KeyL, shift: false, alt_gr: false, initial_unlocked: true },
    UnlockSpec { key_id: "य", physical_key: PhysicalKey::Semicolon, shift: false, alt_gr: false, initial_unlocked: true },
    // Progressive Tiers
    UnlockSpec { key_id: "म", physical_key: PhysicalKey::KeyE, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "त", physical_key: PhysicalKey::KeyR, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "न", physical_key: PhysicalKey::KeyU, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ल", physical_key: PhysicalKey::KeyY, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "प", physical_key: PhysicalKey::KeyI, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "व", physical_key: PhysicalKey::KeyO, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ज", physical_key: PhysicalKey::KeyT, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "च", physical_key: PhysicalKey::KeyP, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "द", physical_key: PhysicalKey::KeyN, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ग", physical_key: PhysicalKey::KeyX, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ब", physical_key: PhysicalKey::KeyC, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ु", physical_key: PhysicalKey::KeyQ, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ू", physical_key: PhysicalKey::KeyW, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "अ", physical_key: PhysicalKey::KeyV, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "इ", physical_key: PhysicalKey::KeyB, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "उ", physical_key: PhysicalKey::KeyM, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ए", physical_key: PhysicalKey::Comma, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ै", physical_key: PhysicalKey::KeyS, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "्र", physical_key: PhysicalKey::KeyZ, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "र्", physical_key: PhysicalKey::KeyZ, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "क्", physical_key: PhysicalKey::KeyD, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "त्", physical_key: PhysicalKey::KeyR, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "म्", physical_key: PhysicalKey::KeyE, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "स्", physical_key: PhysicalKey::KeyL, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "न्", physical_key: PhysicalKey::KeyU, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "श्", physical_key: PhysicalKey::Quote, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "थ्", physical_key: PhysicalKey::KeyF, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "भ्", physical_key: PhysicalKey::KeyH, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ध्", physical_key: PhysicalKey::Slash, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ख्", physical_key: PhysicalKey::BracketLeft, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ष्", physical_key: PhysicalKey::Quote, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ण्", physical_key: PhysicalKey::Period, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "घ्", physical_key: PhysicalKey::Slash, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "फ", physical_key: PhysicalKey::KeyQ, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ट", physical_key: PhysicalKey::KeyV, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ठ", physical_key: PhysicalKey::KeyB, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ड", physical_key: PhysicalKey::KeyM, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ढ", physical_key: PhysicalKey::Comma, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "छ", physical_key: PhysicalKey::KeyN, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ज्ञ", physical_key: PhysicalKey::KeyK, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "क्ष्", physical_key: PhysicalKey::BracketLeft, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "्", physical_key: PhysicalKey::Equal, shift: true, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ृ", physical_key: PhysicalKey::Equal, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "़", physical_key: PhysicalKey::Backquote, shift: false, alt_gr: false, initial_unlocked: false },
    UnlockSpec { key_id: "ँ", physical_key: PhysicalKey::Comma, shift: false, alt_gr: true, initial_unlocked: false },
];

pub fn unlock_sequence(layout: LayoutKind) -> &'static [UnlockSpec] {
    match layout {
        LayoutKind::EnQwerty => EN_QWERTY_SEQUENCE,
        LayoutKind::HiInscript => HI_INSCRIPT_SEQUENCE,
        LayoutKind::HiRemingtonGail => HI_REMINGTON_SEQUENCE,
    }
}

/// Builds default `KeyStatRecord` rows (Home Row unlocked, remaining keys locked).
pub fn default_key_stats(layout: LayoutKind) -> Vec<KeyStatRecord> {
    let now = Utc::now().to_rfc3339();
    unlock_sequence(layout)
        .iter()
        .enumerate()
        .map(|(idx, spec)| KeyStatRecord {
            layout,
            key_id: spec.key_id.to_string(),
            physical_code: spec.physical_key.as_dom_code().to_string(),
            requires_shift: spec.shift,
            requires_alt_gr: spec.alt_gr,
            unlock_order: idx as u32,
            unlocked: spec.initial_unlocked,
            hits: 0,
            misses: 0,
            ema_latency_ms: 0.0,
            rolling_error_rate: 0.0,
            recent_attempts: 0,
            confidence_score: 0.0,
            weakness_weight: 1.0,
            last_practiced_at: None,
            updated_at: now.clone(),
        })
        .collect()
}

/// Ensures persisted stats match the current layout's unlock sequence (preserving recorded telemetry).
pub fn reconcile_key_stats(layout: LayoutKind, existing: Vec<KeyStatRecord>) -> Vec<KeyStatRecord> {
    let mut by_id: HashMap<String, KeyStatRecord> = existing
        .into_iter()
        .map(|r| (r.key_id.clone(), r))
        .collect();

    let now = Utc::now().to_rfc3339();
    unlock_sequence(layout)
        .iter()
        .enumerate()
        .map(|(idx, spec)| {
            if let Some(mut found) = by_id.remove(spec.key_id) {
                found.unlock_order = idx as u32;
                found.physical_code = spec.physical_key.as_dom_code().to_string();
                found.requires_shift = spec.shift;
                found.requires_alt_gr = spec.alt_gr;
                if spec.initial_unlocked {
                    found.unlocked = true;
                }
                // Backfill rolling fields smoothly for legacy backups/databases.
                let total = found.hits + found.misses;
                if found.recent_attempts == 0 && total > 0 {
                    found.recent_attempts = total.min(40);
                    found.rolling_error_rate = (found.misses as f64 / total as f64).clamp(0.0, 1.0);
                }
                found
            } else {
                KeyStatRecord {
                    layout,
                    key_id: spec.key_id.to_string(),
                    physical_code: spec.physical_key.as_dom_code().to_string(),
                    requires_shift: spec.shift,
                    requires_alt_gr: spec.alt_gr,
                    unlock_order: idx as u32,
                    unlocked: spec.initial_unlocked,
                    hits: 0,
                    misses: 0,
                    ema_latency_ms: 0.0,
                    rolling_error_rate: 0.0,
                    recent_attempts: 0,
                    confidence_score: 0.0,
                    weakness_weight: 1.0,
                    last_practiced_at: None,
                    updated_at: now.clone(),
                }
            }
        })
        .collect()
}

/// Applies the requested starting skill tier to `stats` (non-destructively preserving telemetry).
pub fn apply_starting_level(stats: &mut [KeyStatRecord], level: StartingLevel) {
    let now = Utc::now().to_rfc3339();
    for stat in stats.iter_mut() {
        let should_unlock = match level {
            StartingLevel::Beginner => stat.unlocked,
            StartingLevel::Intermediate => {
                stat.unlocked || (!stat.requires_shift && !stat.requires_alt_gr)
            }
            StartingLevel::ExamSpeed => true,
        };
        if should_unlock && !stat.unlocked {
            stat.unlocked = true;
            stat.updated_at = now.clone();
        }
    }
}

/// Decomposes a dictionary word into the canonical `key_id` sequence required to type it.
pub fn required_keys_for_word(layout: LayoutKind, word: &str) -> Option<Vec<String>> {
    let norm = normalize_nfc(word);
    match layout {
        LayoutKind::EnQwerty => {
            let mut out = Vec::with_capacity(norm.len());
            for ch in norm.chars() {
                if !ch.is_ascii_alphabetic() {
                    return None;
                }
                out.push(ch.to_ascii_lowercase().to_string());
            }
            if out.is_empty() { None } else { Some(out) }
        }
        LayoutKind::HiInscript => {
            let valid: HashSet<&str> = HI_INSCRIPT_SEQUENCE.iter().map(|s| s.key_id).collect();
            let mut out = Vec::new();
            for ch in norm.chars() {
                if let Some((base, nukta)) = split_nukta_scalar(ch) {
                    if valid.contains(base) && valid.contains(nukta) {
                        out.push(base.to_string());
                        out.push(nukta.to_string());
                        continue;
                    }
                    return None;
                }
                let mut buf = [0u8; 4];
                let s = ch.encode_utf8(&mut buf);
                if valid.contains(s) {
                    out.push(s.to_string());
                } else {
                    return None;
                }
            }
            if out.is_empty() { None } else { Some(out) }
        }
        LayoutKind::HiRemingtonGail => decompose_remington_word(&norm),
    }
}

fn decompose_remington_word(word: &str) -> Option<Vec<String>> {
    let valid: HashSet<&str> = HI_REMINGTON_SEQUENCE.iter().map(|s| s.key_id).collect();
    let chars: Vec<char> = word.chars().collect();
    let mut keys = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        if i + 2 < chars.len() && chars[i + 1] == '\u{094D}' {
            let tri: String = chars[i..=i + 2].iter().collect();
            if tri == "ज्ञ" && valid.contains("ज्ञ") {
                keys.push("ज्ञ".to_string());
                i += 3;
                continue;
            }
            if tri == "क्ष" {
                keys.push("क्ष्".to_string());
                keys.push("ा".to_string());
                i += 3;
                continue;
            }
            if chars[i] == 'र' && is_consonant(chars[i + 2]) {
                let mut buf = [0u8; 4];
                let cons = chars[i + 2].encode_utf8(&mut buf);
                push_remington_consonant(cons, &valid, &mut keys)?;
                keys.push("र्".to_string());
                i += 3;
                continue;
            }
            if is_consonant(chars[i]) && chars[i + 2] == 'र' {
                let mut buf = [0u8; 4];
                let cons = chars[i].encode_utf8(&mut buf);
                push_remington_consonant(cons, &valid, &mut keys)?;
                keys.push("्र".to_string());
                i += 3;
                continue;
            }
        }

        if i + 1 < chars.len() && chars[i + 1] == '\u{094D}' && is_consonant(chars[i]) {
            let half: String = chars[i..=i + 1].iter().collect();
            if valid.contains(half.as_str()) {
                keys.push(half);
            } else {
                let mut buf = [0u8; 4];
                let cons = chars[i].encode_utf8(&mut buf);
                push_remington_consonant(cons, &valid, &mut keys)?;
                keys.push("्".to_string());
            }
            i += 2;
            continue;
        }

        match chars[i] {
            'आ' => {
                keys.push("अ".to_string());
                keys.push("ा".to_string());
            }
            'ई' => {
                keys.push("इ".to_string());
                keys.push("र्".to_string());
            }
            'ऊ' => {
                keys.push("उ".to_string());
                keys.push("ु".to_string());
            }
            'ऐ' => {
                keys.push("ए".to_string());
                keys.push("े".to_string());
            }
            'ओ' => {
                keys.push("अ".to_string());
                keys.push("ा".to_string());
                keys.push("े".to_string());
            }
            'औ' => {
                keys.push("अ".to_string());
                keys.push("ा".to_string());
                keys.push("ै".to_string());
            }
            'ो' => {
                keys.push("ा".to_string());
                keys.push("े".to_string());
            }
            'ौ' => {
                keys.push("ा".to_string());
                keys.push("ै".to_string());
            }
            other => {
                if let Some((base, nukta)) = split_nukta_scalar(other) {
                    push_remington_consonant(base, &valid, &mut keys)?;
                    if valid.contains(nukta) {
                        keys.push(nukta.to_string());
                        i += 1;
                        continue;
                    }
                    return None;
                }
                let mut buf = [0u8; 4];
                let s = other.encode_utf8(&mut buf);
                if is_consonant(other) {
                    push_remington_consonant(s, &valid, &mut keys)?;
                } else if valid.contains(s) {
                    keys.push(s.to_string());
                } else {
                    return None;
                }
            }
        }
        i += 1;
    }

    if keys.is_empty() { None } else { Some(keys) }
}

fn push_remington_consonant(
    cons: &str,
    valid: &HashSet<&str>,
    out: &mut Vec<String>,
) -> Option<()> {
    if valid.contains(cons) {
        out.push(cons.to_string());
        return Some(());
    }
    let half = format!("{cons}\u{094D}");
    if valid.contains(half.as_str()) {
        out.push(half);
        out.push("ा".to_string());
        return Some(());
    }
    None
}

const fn is_consonant(c: char) -> bool {
    matches!(c, '\u{0915}'..='\u{0939}' | '\u{0958}'..='\u{095F}')
}

const fn split_nukta_scalar(c: char) -> Option<(&'static str, &'static str)> {
    match c {
        '\u{0929}' => Some(("न", "़")),
        '\u{0931}' => Some(("र", "़")),
        '\u{0934}' => Some(("ळ", "़")),
        '\u{0958}' => Some(("क", "़")),
        '\u{0959}' => Some(("ख", "़")),
        '\u{095A}' => Some(("ग", "़")),
        '\u{095B}' => Some(("ज", "़")),
        '\u{095C}' => Some(("ड", "़")),
        '\u{095D}' => Some(("ढ", "़")),
        '\u{095E}' => Some(("फ", "़")),
        '\u{095F}' => Some(("य", "़")),
        _ => None,
    }
}

/// Computes `weakness_weight` (70% rolling EMA error rate + 30% normalized latency capped at 2500ms)
/// and `confidence_score` (0..100) with gentle 7-day inactivity decay.
pub fn recompute_scores(stat: &mut KeyStatRecord, settings: &AppSettings) {
    let total = stat.hits + stat.misses;
    if total == 0 {
        stat.weakness_weight = 1.0;
        stat.confidence_score = 0.0;
        return;
    }

    let error_rate = if stat.recent_attempts > 0 {
        stat.rolling_error_rate.clamp(0.0, 1.0)
    } else {
        (stat.misses as f64 / total as f64).clamp(0.0, 1.0)
    };

    let target_ms = 12_000.0 / settings.target_wpm.max(10.0);
    let fast_ms = target_ms * 0.6;
    let slow_ms = (target_ms * 3.0).min(MAX_LATENCY_CAP_MS);
    let clamped_lat = stat.ema_latency_ms.clamp(0.0, MAX_LATENCY_CAP_MS);
    let norm_latency = ((clamped_lat - fast_ms) / (slow_ms - fast_ms).max(100.0)).clamp(0.0, 1.0);

    let base_weakness = ((error_rate * 0.7) + (norm_latency * 0.3)).clamp(0.0, 1.0);
    let decay_penalty = compute_decay_penalty(stat.last_practiced_at.as_deref());

    stat.confidence_score = (100.0 * (1.0 - base_weakness) - decay_penalty).clamp(0.0, 100.0);
    stat.weakness_weight = (1.0 - stat.confidence_score / 100.0).clamp(0.0, 1.0);
}

fn compute_decay_penalty(last_practiced_at: Option<&str>) -> f64 {
    let Some(raw) = last_practiced_at else {
        return 0.0;
    };
    let Ok(ts) = DateTime::parse_from_rfc3339(raw) else {
        return 0.0;
    };
    let age_days = (Utc::now().signed_duration_since(ts.with_timezone(&Utc)).num_minutes() as f64)
        / (60.0 * 24.0);
    if age_days <= DECAY_AFTER_DAYS {
        0.0
    } else {
        ((age_days - DECAY_AFTER_DAYS) * DECAY_PER_DAY_CONF).min(MAX_DECAY_CONF)
    }
}

/// Updates rolling EMA telemetry for a single key without triggering unlocks.
pub fn record_key_telemetry_only(
    stats: &mut [KeyStatRecord],
    key_id: &str,
    latency_ms: Option<f64>,
    is_correct: bool,
    settings: &AppSettings,
) {
    let now = Utc::now().to_rfc3339();
    if let Some(stat) = stats.iter_mut().find(|s| s.key_id == key_id) {
        let sample_err = if is_correct { 0.0 } else { 1.0 };
        if is_correct {
            stat.hits += 1;
            if let Some(raw_lat) = latency_ms {
                let capped = raw_lat.clamp(25.0, MAX_LATENCY_CAP_MS);
                if stat.ema_latency_ms <= f64::EPSILON {
                    stat.ema_latency_ms = capped;
                } else {
                    stat.ema_latency_ms =
                        EMA_ALPHA * capped + (1.0 - EMA_ALPHA) * stat.ema_latency_ms;
                }
            }
        } else {
            stat.misses += 1;
        }

        if stat.recent_attempts == 0 {
            stat.rolling_error_rate = sample_err;
        } else {
            stat.rolling_error_rate =
                ERROR_EMA_ALPHA * sample_err + (1.0 - ERROR_EMA_ALPHA) * stat.rolling_error_rate;
        }
        stat.recent_attempts = stat.recent_attempts.saturating_add(1).min(500);
        stat.last_practiced_at = Some(now.clone());
        stat.updated_at = now;
        recompute_scores(stat, settings);
    }
}

/// Updates telemetry for `key_id` after a keystroke and unlocks the next key if all active keys pass.
pub fn record_telemetry_and_check_unlock(
    stats: &mut [KeyStatRecord],
    key_id: &str,
    latency_ms: Option<f64>,
    is_correct: bool,
    settings: &AppSettings,
    reachable_keys: Option<&HashSet<String>>,
) -> Option<UnlockedKeyEvent> {
    record_key_telemetry_only(stats, key_id, latency_ms, is_correct, settings);
    try_unlock_next_key(stats, settings, reachable_keys)
}

/// Formats canonical bigram pair key (e.g. `th` for ASCII letters, `क+ि` for multi-byte Hindi).
pub fn bigram_pair_id(prev_key: &str, next_key: &str) -> String {
    if prev_key.is_ascii()
        && next_key.is_ascii()
        && prev_key.len() == 1
        && next_key.len() == 1
    {
        format!("{prev_key}{next_key}")
    } else {
        format!("{prev_key}+{next_key}")
    }
}

/// Updates rolling telemetry for a 2-key transition (`prev_key -> next_key`).
pub fn record_bigram_telemetry(
    bigrams: &mut Vec<BigramStatRecord>,
    layout: LayoutKind,
    prev_key: &str,
    next_key: &str,
    latency_ms: Option<f64>,
    is_correct: bool,
    settings: &AppSettings,
) {
    if prev_key.is_empty() || next_key.is_empty() {
        return;
    }
    let pair = bigram_pair_id(prev_key, next_key);
    let now = Utc::now().to_rfc3339();
    let sample_err = if is_correct { 0.0 } else { 1.0 };

    let idx = if let Some(pos) = bigrams.iter().position(|b| b.layout == layout && b.pair == pair) {
        pos
    } else {
        bigrams.push(BigramStatRecord {
            layout,
            pair,
            hits: 0,
            misses: 0,
            ema_error_rate: sample_err,
            ema_latency_ms: latency_ms.unwrap_or(0.0).clamp(0.0, MAX_LATENCY_CAP_MS),
            weakness_weight: 0.5,
            last_practiced_at: Some(now.clone()),
            updated_at: now.clone(),
        });
        bigrams.len() - 1
    };

    let rec = &mut bigrams[idx];
    let first_sample = rec.hits + rec.misses == 0;
    if is_correct {
        rec.hits += 1;
        if let Some(raw_lat) = latency_ms {
            let capped = raw_lat.clamp(25.0, MAX_LATENCY_CAP_MS);
            if rec.ema_latency_ms <= f64::EPSILON {
                rec.ema_latency_ms = capped;
            } else {
                rec.ema_latency_ms = EMA_ALPHA * capped + (1.0 - EMA_ALPHA) * rec.ema_latency_ms;
            }
        }
    } else {
        rec.misses += 1;
    }
    if first_sample {
        rec.ema_error_rate = sample_err;
    } else {
        rec.ema_error_rate = ERROR_EMA_ALPHA * sample_err + (1.0 - ERROR_EMA_ALPHA) * rec.ema_error_rate;
    }
    let target_ms = 12_000.0 / settings.target_wpm.max(10.0);
    let norm_lat = ((rec.ema_latency_ms - target_ms * 0.7) / (target_ms * 2.5).max(120.0)).clamp(0.0, 1.0);
    rec.weakness_weight = (rec.ema_error_rate * 0.65 + norm_lat * 0.35).clamp(0.0, 1.0);
    rec.last_practiced_at = Some(now.clone());
    rec.updated_at = now;
}

/// Checks whether all reachable unlocked keys satisfy sample count, rolling accuracy, and confidence threshold.
pub fn try_unlock_next_key(
    stats: &mut [KeyStatRecord],
    settings: &AppSettings,
    reachable_keys: Option<&HashSet<String>>,
) -> Option<UnlockedKeyEvent> {
    let unlocked_count = stats.iter().filter(|s| s.unlocked).count();
    let required_samples = min_samples_for_unlock(unlocked_count);

    let all_mastered = stats.iter().filter(|s| s.unlocked).all(|s| {
        if let Some(reachable) = reachable_keys
            && !reachable.contains(&s.key_id)
            && (s.hits + s.misses == 0)
        {
            return true;
        }
        let total = s.hits + s.misses;
        if total < required_samples {
            return false;
        }
        let rolling_acc = if s.recent_attempts > 0 {
            (1.0 - s.rolling_error_rate.clamp(0.0, 1.0)) * 100.0
        } else {
            (s.hits as f64 / total as f64) * 100.0
        };
        s.confidence_score >= settings.unlock_threshold && rolling_acc >= settings.target_accuracy
    });

    if !all_mastered {
        return None;
    }

    let total_keys = stats.len() as u32;
    let next = stats
        .iter_mut()
        .filter(|s| !s.unlocked)
        .min_by_key(|s| s.unlock_order)?;

    next.unlocked = true;
    next.weakness_weight = 1.0;
    next.confidence_score = 0.0;
    next.updated_at = Utc::now().to_rfc3339();

    let finger = PhysicalKey::from_dom_code(&next.physical_code)
        .map(PhysicalKey::finger)
        .unwrap_or(FingerId::Thumb);

    Some(UnlockedKeyEvent {
        layout: next.layout,
        key_id: next.key_id.clone(),
        physical_code: next.physical_code.clone(),
        requires_shift: next.requires_shift,
        requires_alt_gr: next.requires_alt_gr,
        finger,
        unlock_order: next.unlock_order,
        total_keys,
    })
}

/// Legacy v1 entry point delegating to `FlowWords`.
pub fn generate_adaptive_line(
    layout: LayoutKind,
    stats: &[KeyStatRecord],
    corpus: &Corpus,
    words_per_line: usize,
    rng: &mut impl Rng,
) -> Result<Vec<String>, AksharError> {
    generate_adaptive_line_v2(
        layout,
        stats,
        &[],
        corpus,
        AdaptiveSubMode::FlowWords,
        words_per_line,
        rng,
    )
}

/// Smart Adaptive v2 generator supporting `FlowWords`, `ReflexPseudo`, `BigramSniper`, and `ExamRhythm`.
pub fn generate_adaptive_line_v2(
    layout: LayoutKind,
    stats: &[KeyStatRecord],
    bigrams: &[BigramStatRecord],
    corpus: &Corpus,
    sub_mode: AdaptiveSubMode,
    words_per_line: usize,
    rng: &mut impl Rng,
) -> Result<Vec<String>, AksharError> {
    let unlocked_count = stats.iter().filter(|s| s.unlocked).count();
    let mut ranked: Vec<&KeyStatRecord> = stats.iter().filter(|s| s.unlocked).collect();
    ranked.sort_by(|a, b| {
        let a_unseen = a.hits + a.misses == 0;
        let b_unseen = b.hits + b.misses == 0;
        b_unseen
            .cmp(&a_unseen)
            .then_with(|| b.weakness_weight.total_cmp(&a.weakness_weight))
    });
    let top3_weak: HashSet<&str> = ranked.iter().take(3).map(|s| s.key_id.as_str()).collect();

    match sub_mode {
        AdaptiveSubMode::FlowWords => {
            generate_weighted_line(layout, stats, corpus, words_per_line, &top3_weak, 0.6, rng)
        }
        AdaptiveSubMode::ReflexPseudo => {
            Ok(generate_markov_pseudo_words(layout, stats, corpus, &top3_weak, words_per_line, rng))
        }
        AdaptiveSubMode::BigramSniper => {
            generate_bigram_sniper_line(layout, stats, bigrams, corpus, &top3_weak, words_per_line, rng)
        }
        AdaptiveSubMode::ExamRhythm => {
            if unlocked_count >= 15 {
                generate_exam_rhythm_line(layout, stats, corpus, &top3_weak, words_per_line, rng)
            } else {
                // Early learners get a smooth mix of real words + pseudo-words.
                let half = (words_per_line / 2).max(1);
                let mut out = generate_weighted_line(layout, stats, corpus, half, &top3_weak, 0.6, rng)?;
                let mut pseudo = generate_markov_pseudo_words(
                    layout,
                    stats,
                    corpus,
                    &top3_weak,
                    words_per_line.saturating_sub(half),
                    rng,
                );
                out.append(&mut pseudo);
                out.shuffle(rng);
                Ok(out)
            }
        }
    }
}

/// Generates Keybr-style pronounceable Markov pseudo-words using only currently unlocked keys.
pub fn generate_markov_pseudo_words(
    layout: LayoutKind,
    stats: &[KeyStatRecord],
    corpus: &Corpus,
    weak_keys: &HashSet<&str>,
    count: usize,
    rng: &mut impl Rng,
) -> Vec<String> {
    let unlocked_vec: Vec<&str> = stats
        .iter()
        .filter(|s| s.unlocked)
        .map(|s| s.key_id.as_str())
        .collect();
    if unlocked_vec.is_empty() {
        return Vec::new();
    }
    let unlocked_set: HashSet<&str> = unlocked_vec.iter().copied().collect();

    if layout == LayoutKind::EnQwerty {
        return generate_en_markov_words(&unlocked_vec, &unlocked_set, corpus, weak_keys, count, rng);
    }
    generate_hi_syllable_pseudo_words(layout, &unlocked_vec, weak_keys, count, rng)
}

fn generate_en_markov_words(
    unlocked_vec: &[&str],
    unlocked_set: &HashSet<&str>,
    corpus: &Corpus,
    weak_keys: &HashSet<&str>,
    count: usize,
    rng: &mut impl Rng,
) -> Vec<String> {
    // Build character bigram counts from the full corpus filtered to unlocked transitions.
    let mut transitions: HashMap<char, Vec<(char, u32)>> = HashMap::new();
    let mut starts: Vec<char> = Vec::new();
    let unlocked_chars: Vec<char> = unlocked_vec
        .iter()
        .filter_map(|s| s.chars().next())
        .collect();
    let vowels: Vec<char> = unlocked_chars
        .iter()
        .copied()
        .filter(|c| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u'))
        .collect();
    let consonants: Vec<char> = unlocked_chars
        .iter()
        .copied()
        .filter(|c| !matches!(c, 'a' | 'e' | 'i' | 'o' | 'u'))
        .collect();

    let mut counts_map: HashMap<(char, char), u32> = HashMap::new();
    for word in corpus.words_for(LayoutKind::EnQwerty) {
        let chars: Vec<char> = word.chars().filter(|c| c.is_ascii_alphabetic()).collect();
        for win in chars.windows(2) {
            let a = win[0].to_ascii_lowercase();
            let b = win[1].to_ascii_lowercase();
            let mut ba = [0u8; 4];
            let mut bb = [0u8; 4];
            if unlocked_set.contains(a.encode_utf8(&mut ba))
                && unlocked_set.contains(b.encode_utf8(&mut bb))
            {
                *counts_map.entry((a, b)).or_insert(0) += 1;
            }
        }
        if let Some(&first) = chars.first() {
            let f = first.to_ascii_lowercase();
            let mut bf = [0u8; 4];
            if unlocked_set.contains(f.encode_utf8(&mut bf)) {
                starts.push(f);
            }
        }
    }

    for ((a, b), c) in counts_map {
        transitions.entry(a).or_default().push((b, c));
    }

    let weak_chars: Vec<char> = weak_keys.iter().filter_map(|s| s.chars().next()).collect();
    let mut out = Vec::with_capacity(count);
    for idx in 0..count {
        let target_len = rng.random_range(3..=7);
        let bias_weak = idx % 3 != 2 && !weak_chars.is_empty();
        let mut word = String::with_capacity(target_len);
        let first = if bias_weak && rng.random_bool(0.45) {
            weak_chars[rng.random_range(0..weak_chars.len())]
        } else if !starts.is_empty() {
            starts[rng.random_range(0..starts.len())]
        } else {
            unlocked_chars[rng.random_range(0..unlocked_chars.len())]
        };
        word.push(first);
        let mut prev = first;
        let mut has_weak = weak_chars.contains(&first);

        while word.len() < target_len {
            let next = if bias_weak && !has_weak && word.len() + 1 == target_len {
                weak_chars[rng.random_range(0..weak_chars.len())]
            } else if let Some(opts) = transitions.get(&prev) {
                pick_weighted_char(opts, &weak_chars, bias_weak, rng)
            } else {
                let prev_is_vowel = matches!(prev, 'a' | 'e' | 'i' | 'o' | 'u');
                if prev_is_vowel && !consonants.is_empty() {
                    consonants[rng.random_range(0..consonants.len())]
                } else if !vowels.is_empty() {
                    vowels[rng.random_range(0..vowels.len())]
                } else {
                    unlocked_chars[rng.random_range(0..unlocked_chars.len())]
                }
            };
            if word.ends_with(next) && word.len() >= 2 && word.chars().rev().nth(1) == Some(next) {
                continue;
            }
            if weak_chars.contains(&next) {
                has_weak = true;
            }
            word.push(next);
            prev = next;
        }
        out.push(word);
    }
    out
}

fn pick_weighted_char(
    opts: &[(char, u32)],
    weak_chars: &[char],
    bias_weak: bool,
    rng: &mut impl Rng,
) -> char {
    let total: u32 = opts
        .iter()
        .map(|(ch, w)| {
            let boost = if bias_weak && weak_chars.contains(ch) { 3 } else { 1 };
            w.saturating_mul(boost).max(1)
        })
        .sum();
    let mut roll = rng.random_range(0..total.max(1));
    for (ch, w) in opts {
        let boost = if bias_weak && weak_chars.contains(ch) { 3 } else { 1 };
        let weight = w.saturating_mul(boost).max(1);
        if roll < weight {
            return *ch;
        }
        roll -= weight;
    }
    opts[0].0
}

fn generate_hi_syllable_pseudo_words(
    _layout: LayoutKind,
    unlocked_vec: &[&str],
    weak_keys: &HashSet<&str>,
    count: usize,
    rng: &mut impl Rng,
) -> Vec<String> {
    let consonants: Vec<&str> = unlocked_vec
        .iter()
        .copied()
        .filter(|k| k.chars().count() == 1 && is_consonant(k.chars().next().unwrap_or(' ')))
        .collect();
    let matras: Vec<&str> = unlocked_vec
        .iter()
        .copied()
        .filter(|k| matches!(*k, "ा" | "ि" | "ी" | "ु" | "ू" | "े" | "ै" | "ो" | "ौ" | "ृ"))
        .collect();
    let anusvara = unlocked_vec.iter().copied().find(|&k| k == "ं");
    let weak_cons: Vec<&str> = consonants
        .iter()
        .copied()
        .filter(|c| weak_keys.contains(c))
        .collect();
    let weak_matras: Vec<&str> = matras
        .iter()
        .copied()
        .filter(|m| weak_keys.contains(m))
        .collect();

    let safe_cons = if consonants.is_empty() {
        vec!["क", "र"]
    } else {
        consonants
    };

    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let syllables = rng.random_range(2..=3);
        let mut word = String::new();
        for s_idx in 0..syllables {
            let c = if !weak_cons.is_empty() && rng.random_bool(0.45) {
                weak_cons[rng.random_range(0..weak_cons.len())]
            } else {
                safe_cons[rng.random_range(0..safe_cons.len())]
            };
            word.push_str(c);
            if !matras.is_empty() && rng.random_bool(0.58) {
                let m = if !weak_matras.is_empty() && rng.random_bool(0.5) {
                    weak_matras[rng.random_range(0..weak_matras.len())]
                } else {
                    matras[rng.random_range(0..matras.len())]
                };
                word.push_str(m);
            } else if s_idx == 0 && anusvara.is_some() && rng.random_bool(0.22) {
                word.push_str("ं");
            }
        }
        out.push(normalize_nfc(&word));
    }
    out
}

fn generate_bigram_sniper_line(
    layout: LayoutKind,
    stats: &[KeyStatRecord],
    bigrams: &[BigramStatRecord],
    corpus: &Corpus,
    weak_keys: &HashSet<&str>,
    words_per_line: usize,
    rng: &mut impl Rng,
) -> Result<Vec<String>, AksharError> {
    let unlocked: HashSet<&str> = stats
        .iter()
        .filter(|s| s.unlocked)
        .map(|s| s.key_id.as_str())
        .collect();

    let mut ranked_pairs: Vec<&BigramStatRecord> = bigrams
        .iter()
        .filter(|b| b.layout == layout && b.hits + b.misses >= 2)
        .collect();
    ranked_pairs.sort_by(|a, b| b.weakness_weight.total_cmp(&a.weakness_weight));

    let target_pairs: Vec<String> = ranked_pairs
        .iter()
        .take(5)
        .map(|b| b.pair.replace('+', ""))
        .collect();

    let filtered: Vec<(&str, Vec<String>)> = corpus
        .words_for(layout)
        .iter()
        .filter_map(|word| {
            let keys = required_keys_for_word(layout, word)?;
            if keys.iter().all(|k| unlocked.contains(k.as_str())) {
                Some((word.as_str(), keys))
            } else {
                None
            }
        })
        .collect();

    if filtered.is_empty() {
        return Err(AksharError::EmptyCorpus(layout.to_string()));
    }

    let mut sniper_pool: Vec<&str> = Vec::new();
    let general_pool: Vec<&str> = filtered.iter().map(|(w, _)| *w).collect();

    for (word, keys) in &filtered {
        if !target_pairs.is_empty() {
            let joined_hit = target_pairs.iter().any(|p| word.contains(p.as_str()));
            let seq_hit = keys.windows(2).any(|w| {
                let p = format!("{}{}", w[0], w[1]);
                target_pairs.iter().any(|tp| tp == &p)
            });
            if joined_hit || seq_hit {
                sniper_pool.push(*word);
            }
        } else if keys.iter().any(|k| weak_keys.contains(k.as_str())) {
            sniper_pool.push(*word);
        }
    }

    if sniper_pool.is_empty() {
        return generate_weighted_line(layout, stats, corpus, words_per_line, weak_keys, 0.75, rng);
    }

    let sniper_target = ((words_per_line as f64) * 0.7).round() as usize;
    let mut out = Vec::with_capacity(words_per_line);
    for _ in 0..sniper_target {
        out.push(pick_non_repeating(&sniper_pool, out.last().map(String::as_str), rng));
    }
    while out.len() < words_per_line {
        out.push(pick_non_repeating(&general_pool, out.last().map(String::as_str), rng));
    }
    out.shuffle(rng);
    Ok(out)
}

fn generate_exam_rhythm_line(
    layout: LayoutKind,
    stats: &[KeyStatRecord],
    corpus: &Corpus,
    weak_keys: &HashSet<&str>,
    words_per_line: usize,
    rng: &mut impl Rng,
) -> Result<Vec<String>, AksharError> {
    let mut base = generate_weighted_line(layout, stats, corpus, words_per_line, weak_keys, 0.45, rng)?;
    let en_nums = ["10", "25", "2026", "45", "100", "35", "98", "12"];
    let hi_nums = ["2026", "30", "15", "95", "100", "20", "45"];
    for (idx, word) in base.iter_mut().enumerate() {
        if layout == LayoutKind::EnQwerty {
            if idx == 0 || (idx > 0 && idx % 6 == 0) {
                let mut chars = word.chars();
                if let Some(first) = chars.next() {
                    *word = format!("{}{}", first.to_ascii_uppercase(), chars.as_str());
                }
            }
            if idx % 7 == 5 {
                word.push(',');
            } else if idx % 6 == 5 || idx + 1 == words_per_line {
                word.push('.');
            } else if idx % 11 == 4 {
                *word = en_nums[rng.random_range(0..en_nums.len())].to_string();
            }
        } else if idx % 6 == 5 || idx + 1 == words_per_line {
            word.push('।');
        } else if idx % 8 == 3 {
            word.push(',');
        } else if idx % 11 == 4 {
            *word = hi_nums[rng.random_range(0..hi_nums.len())].to_string();
        }
    }
    Ok(base)
}

/// Generates a targeted drill line heavily weighted (85%) toward `focus_keys`.
pub fn generate_weak_drill_line(
    layout: LayoutKind,
    stats: &[KeyStatRecord],
    focus_keys: &[String],
    corpus: &Corpus,
    words_per_line: usize,
    rng: &mut impl Rng,
) -> Result<Vec<String>, AksharError> {
    let focus: HashSet<&str> = focus_keys.iter().map(String::as_str).collect();
    generate_weighted_line(layout, stats, corpus, words_per_line, &focus, 0.85, rng)
}

fn generate_weighted_line(
    layout: LayoutKind,
    stats: &[KeyStatRecord],
    corpus: &Corpus,
    words_per_line: usize,
    focus_keys: &HashSet<&str>,
    weak_ratio: f64,
    rng: &mut impl Rng,
) -> Result<Vec<String>, AksharError> {
    let unlocked: HashSet<&str> = stats
        .iter()
        .filter(|s| s.unlocked)
        .map(|s| s.key_id.as_str())
        .collect();

    let filtered: Vec<(&str, Vec<String>)> = corpus
        .words_for(layout)
        .iter()
        .filter_map(|word| {
            let keys = required_keys_for_word(layout, word)?;
            if keys.iter().all(|k| unlocked.contains(k.as_str())) {
                Some((word.as_str(), keys))
            } else {
                None
            }
        })
        .collect();

    if filtered.is_empty() {
        return Err(AksharError::EmptyCorpus(layout.to_string()));
    }

    let mut weak_pool: Vec<&str> = Vec::new();
    let mut general_pool: Vec<&str> = Vec::with_capacity(filtered.len());

    for (word, keys) in &filtered {
        general_pool.push(*word);
        let weak_hits = keys.iter().filter(|k| focus_keys.contains(k.as_str())).count();
        if weak_hits > 0 {
            for _ in 0..weak_hits.min(3) {
                weak_pool.push(*word);
            }
        }
    }

    let weak_target = ((words_per_line as f64) * weak_ratio).round() as usize;
    let mut chosen = Vec::with_capacity(words_per_line);

    for _ in 0..weak_target {
        let pool = if weak_pool.is_empty() {
            &general_pool
        } else {
            &weak_pool
        };
        chosen.push(pick_non_repeating(pool, chosen.last().map(String::as_str), rng));
    }

    while chosen.len() < words_per_line {
        chosen.push(pick_non_repeating(
            &general_pool,
            chosen.last().map(String::as_str),
            rng,
        ));
    }

    chosen.shuffle(rng);
    if general_pool.len() > 1 {
        for idx in 1..chosen.len() {
            if chosen[idx] == chosen[idx - 1] {
                chosen[idx] = pick_non_repeating(&general_pool, Some(&chosen[idx - 1]), rng);
            }
        }
    }

    Ok(chosen)
}

fn pick_non_repeating(pool: &[&str], prev: Option<&str>, rng: &mut impl Rng) -> String {
    if pool.len() <= 1 {
        return pool.first().copied().unwrap_or("").to_string();
    }
    for _ in 0..6 {
        let pick = pool[rng.random_range(0..pool.len())];
        if Some(pick) != prev {
            return pick.to_string();
        }
    }
    pool[rng.random_range(0..pool.len())].to_string()
}

/// Maps a target grapheme & active layout to the canonical primary `key_id` for telemetry tracking.
pub fn primary_key_id_for_target(layout: LayoutKind, target_grapheme: &str) -> Option<String> {
    all_key_ids_for_target(layout, target_grapheme).into_iter().next()
}

/// Maps a target grapheme & active layout to ALL constituent physical `key_id`s (fixing multi-key Hindi gaps).
pub fn all_key_ids_for_target(layout: LayoutKind, target_grapheme: &str) -> Vec<String> {
    required_keys_for_word(layout, target_grapheme).unwrap_or_default()
}

/// Computes the set of `key_id`s actually reachable in the corpus given currently unlocked keys.
pub fn reachable_unlocked_keys(
    layout: LayoutKind,
    stats: &[KeyStatRecord],
    corpus: &Corpus,
) -> HashSet<String> {
    let unlocked: HashSet<&str> = stats
        .iter()
        .filter(|s| s.unlocked)
        .map(|s| s.key_id.as_str())
        .collect();
    let mut reachable = HashSet::new();
    for word in corpus.words_for(layout) {
        if let Some(keys) = required_keys_for_word(layout, word)
            && keys.iter().all(|k| unlocked.contains(k.as_str()))
        {
            for k in keys {
                reachable.insert(k);
            }
        }
    }
    reachable
}
