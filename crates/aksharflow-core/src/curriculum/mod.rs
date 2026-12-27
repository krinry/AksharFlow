pub mod blueprints;

use std::collections::{HashMap, HashSet};

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use serde::{Deserialize, Serialize};

use crate::adaptive::required_keys_for_word;
use crate::corpus::Corpus;
pub use crate::curriculum::blueprints::CurriculumStage;
use crate::curriculum::blueprints::{UnitBlueprint, blueprints_for_layout};
use crate::keymap::LayoutKind;

pub const UNITS_PER_LAYOUT: u32 = 32;
pub const LESSONS_PER_UNIT: u32 = 25;
pub const TOTAL_LESSONS_PER_LAYOUT: u32 = UNITS_PER_LAYOUT * LESSONS_PER_UNIT;
pub const MIN_FOCUS_KEY_ACCURACY: f64 = 88.0;
pub const BOSS_MAX_ERROR_RATE: f64 = 6.0;

/// User-selectable multiplier for Jungle lesson length.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta-types", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum LessonLength {
    /// 0.6× length for quick revision.
    QuickRevision,
    /// 1.0× recommended teaching length (1–3 min per lesson).
    #[default]
    Standard,
    /// 1.5× length for deep muscle memory & stamina.
    Intensive,
}

impl LessonLength {
    pub const fn multiplier(self) -> f64 {
        match self {
            Self::QuickRevision => 0.6,
            Self::Standard => 1.0,
            Self::Intensive => 1.5,
        }
    }

    pub fn scale(self, base: usize, min_floor: usize) -> usize {
        ((base as f64) * self.multiplier()).round().max(min_floor as f64) as usize
    }
}

/// Controls whether Jungle Roadmap allows jumping ahead with a warning or hard-locks lessons.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta-types", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum ProgressionMode {
    /// Soft-unlock with Jump Ahead warning; strict pass gate controls badges & stars.
    #[default]
    Recommended,
    /// Hard-locks next lesson until the previous lesson passes (>= 3 stars strict gate).
    StrictMastery,
}

/// Pedagogical activity type assigned to each lesson node in the 800-lesson Jungle Journey.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta-types", derive(specta::Type))]
#[serde(rename_all = "snake_case")]
pub enum LessonKind {
    KeyIntro,
    Drill,
    Words,
    Sentences,
    ReviewChallenge,
    MiniGame,
}

/// Internal micro-stage marker inside a multi-stage lesson (`Warm-up → Core Pattern → Word Mix`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta-types", derive(specta::Type))]
pub struct LessonStageMarker {
    pub label_en: String,
    pub label_hi: String,
    pub start_word_index: u32,
}

/// Structured explanation when a learner misses a strict pass requirement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta-types", derive(specta::Type))]
pub struct LessonFailReason {
    pub code: String,
    pub label_en: String,
    pub label_hi: String,
    pub actual: f64,
    pub required: f64,
    #[serde(default)]
    pub focus_key: Option<String>,
}

/// Full outcome of evaluating a lesson against strict per-kind passing gates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta-types", derive(specta::Type))]
pub struct LessonGateResult {
    pub stars_earned: u32,
    pub passed: bool,
    pub required_accuracy: f64,
    pub required_wpm: f64,
    pub max_error_rate: Option<f64>,
    pub failed_reasons: Vec<LessonFailReason>,
    pub failed_focus_keys: Vec<String>,
}

/// Complete generated lesson content returned when starting a Jungle lesson or Mini-Game.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "specta-types", derive(specta::Type))]
pub struct LessonDefinition {
    pub id: String,
    pub layout: LayoutKind,
    pub unit_number: u32,
    pub lesson_in_unit: u32,
    pub global_number: u32,
    pub stage: CurriculumStage,
    pub kind: LessonKind,
    pub title_en: String,
    pub title_hi: String,
    pub focus_keys: Vec<String>,
    pub target_wpm: f64,
    pub min_accuracy: f64,
    pub words: Vec<String>,
    #[serde(default)]
    pub stage_markers: Vec<LessonStageMarker>,
}

/// Compact node summary rendered inside the interactive Jungle Roadmap.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "specta-types", derive(specta::Type))]
pub struct LessonNodeSummary {
    pub id: String,
    pub unit_number: u32,
    pub lesson_in_unit: u32,
    pub global_number: u32,
    pub kind: LessonKind,
    pub title_en: String,
    pub title_hi: String,
    pub focus_keys: Vec<String>,
    pub target_wpm: f64,
    pub min_accuracy: f64,
    pub unlocked: bool,
    pub stars: u32,
    pub best_wpm: f64,
    pub best_accuracy: f64,
    pub completed: bool,
    pub attempts: u32,
}

/// Unit container grouping 25 sequential lesson nodes for the Jungle Map UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "specta-types", derive(specta::Type))]
pub struct UnitSummary {
    pub unit_number: u32,
    pub stage: CurriculumStage,
    pub title_en: String,
    pub title_hi: String,
    pub focus_keys: Vec<String>,
    pub target_wpm: f64,
    pub min_accuracy: f64,
    pub earned_stars: u32,
    pub max_stars: u32,
    pub completed_lessons: u32,
    pub unlocked: bool,
    pub lessons: Vec<LessonNodeSummary>,
}

/// Full Jungle Journey roadmap overview for a layout.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "specta-types", derive(specta::Type))]
pub struct JungleRoadmapSnapshot {
    pub layout: LayoutKind,
    pub total_earned_stars: u32,
    pub total_max_stars: u32,
    pub completed_lessons: u32,
    pub total_lessons: u32,
    pub next_lesson_id: String,
    pub units: Vec<UnitSummary>,
}

/// Persisted star & speed record for a single Jungle Journey lesson.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta-types", derive(specta::Type))]
pub struct LessonProgressRecord {
    pub layout: LayoutKind,
    pub lesson_id: String,
    pub stars: u32,
    pub best_wpm: f64,
    pub best_accuracy: f64,
    pub completed: bool,
    pub attempts: u32,
    pub updated_at: String,
}

/// Grading outcome emitted upon finishing a Jungle Journey lesson or Mini-Game.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "specta-types", derive(specta::Type))]
pub struct LessonCompletionResult {
    pub lesson_id: String,
    pub layout: LayoutKind,
    pub kind: LessonKind,
    pub stars_earned: u32,
    pub best_stars: u32,
    pub is_new_best: bool,
    pub passed: bool,
    pub net_wpm: f64,
    pub accuracy: f64,
    #[serde(default)]
    pub real_accuracy: f64,
    #[serde(default)]
    pub final_accuracy: f64,
    #[serde(default)]
    pub consistency: f64,
    #[serde(default)]
    pub error_rate: f64,
    pub target_wpm: f64,
    pub min_accuracy: f64,
    #[serde(default)]
    pub required_accuracy: f64,
    #[serde(default)]
    pub required_wpm: f64,
    #[serde(default)]
    pub max_error_rate: Option<f64>,
    #[serde(default)]
    pub failed_reasons: Vec<LessonFailReason>,
    #[serde(default)]
    pub failed_focus_keys: Vec<String>,
    pub next_lesson_id: Option<String>,
    pub next_lesson_unlocked: bool,
}

/// Computes canonical lesson identifier (`u01-l01` .. `u32-l25`).
pub fn lesson_id_for(unit_number: u32, lesson_in_unit: u32) -> String {
    format!("u{:02}-l{:02}", unit_number, lesson_in_unit)
}

/// Returns strict minimum pass thresholds for a lesson kind.
pub fn strict_gate_thresholds(
    kind: LessonKind,
    target_wpm: f64,
    min_accuracy: f64,
) -> (f64, f64, Option<f64>) {
    match kind {
        LessonKind::KeyIntro | LessonKind::Drill => (
            min_accuracy.max(90.0),
            (target_wpm * 0.85).round().max(1.0),
            None,
        ),
        LessonKind::Words => (
            min_accuracy.max(92.0),
            target_wpm.max(1.0),
            None,
        ),
        LessonKind::Sentences => (
            min_accuracy.max(94.0),
            target_wpm.max(1.0),
            None,
        ),
        LessonKind::ReviewChallenge => (
            min_accuracy.max(95.0),
            target_wpm.max(1.0),
            Some(BOSS_MAX_ERROR_RATE),
        ),
        LessonKind::MiniGame => (
            min_accuracy.max(88.0),
            (target_wpm * 0.85).round().max(1.0),
            None,
        ),
    }
}

/// Strict per-kind evaluation returning stars (0–5) plus exact failure reasons & failed focus keys.
#[allow(clippy::too_many_arguments)]
pub fn evaluate_lesson_gate(
    kind: LessonKind,
    net_wpm: f64,
    real_accuracy: f64,
    consistency: f64,
    error_rate: f64,
    target_wpm: f64,
    min_accuracy: f64,
    focus_key_stats: &HashMap<String, (u32, u32)>,
) -> LessonGateResult {
    let (req_acc, req_wpm, max_err) = strict_gate_thresholds(kind, target_wpm, min_accuracy);
    let mut failed_reasons = Vec::new();
    let mut failed_focus_keys = Vec::new();

    if real_accuracy + f64::EPSILON < req_acc {
        failed_reasons.push(LessonFailReason {
            code: "accuracy".to_string(),
            label_en: format!("Real Accuracy {:.1}% (Need {:.0}%)", real_accuracy, req_acc),
            label_hi: format!("वास्तविक शुद्धता {:.1}% (चाहिए {:.0}%)", real_accuracy, req_acc),
            actual: (real_accuracy * 10.0).round() / 10.0,
            required: req_acc,
            focus_key: None,
        });
    }

    if net_wpm + f64::EPSILON < req_wpm {
        failed_reasons.push(LessonFailReason {
            code: "speed".to_string(),
            label_en: format!("Speed {:.0} WPM (Need {:.0} WPM)", net_wpm.round(), req_wpm),
            label_hi: format!("गति {:.0} WPM (चाहिए {:.0} WPM)", net_wpm.round(), req_wpm),
            actual: (net_wpm * 10.0).round() / 10.0,
            required: req_wpm,
            focus_key: None,
        });
    }

    if let Some(cap) = max_err
        && error_rate > cap + f64::EPSILON
    {
        failed_reasons.push(LessonFailReason {
            code: "error_cap".to_string(),
            label_en: format!("Error Rate {:.1}% (Max {:.0}%)", error_rate, cap),
            label_hi: format!("त्रुटि दर {:.1}% (अधिकतम {:.0}%)", error_rate, cap),
            actual: (error_rate * 10.0).round() / 10.0,
            required: cap,
            focus_key: None,
        });
    }

    let mut focus_entries: Vec<(&String, &(u32, u32))> = focus_key_stats.iter().collect();
    focus_entries.sort_by_key(|(k, _)| *k);
    for (key, &(hits, misses)) in focus_entries {
        let total = hits + misses;
        if total < 2 {
            continue;
        }
        let acc = (hits as f64 / total as f64) * 100.0;
        if acc + f64::EPSILON < MIN_FOCUS_KEY_ACCURACY {
            failed_focus_keys.push(key.clone());
            failed_reasons.push(LessonFailReason {
                code: "focus_key".to_string(),
                label_en: format!("Focus key '{}': {:.0}% (Need {:.0}%)", key, acc, MIN_FOCUS_KEY_ACCURACY),
                label_hi: format!("मुख्य कुंजी '{}': {:.0}% (चाहिए {:.0}%)", key, acc, MIN_FOCUS_KEY_ACCURACY),
                actual: (acc * 10.0).round() / 10.0,
                required: MIN_FOCUS_KEY_ACCURACY,
                focus_key: Some(key.clone()),
            });
        }
    }

    let passed = failed_reasons.is_empty();
    let stars_earned = if passed {
        if real_accuracy >= 98.0 && net_wpm >= target_wpm * 1.4 && consistency >= 88.0 {
            5
        } else if real_accuracy >= (req_acc + 2.0).min(97.0)
            && net_wpm >= target_wpm * 1.2
            && consistency >= 80.0
        {
            4
        } else {
            3
        }
    } else if real_accuracy >= (req_acc - 4.0).max(75.0) && net_wpm >= target_wpm * 0.65 {
        2
    } else if real_accuracy >= (req_acc - 10.0).max(60.0) && net_wpm >= target_wpm * 0.35 {
        1
    } else {
        0
    };

    LessonGateResult {
        stars_earned,
        passed,
        required_accuracy: req_acc,
        required_wpm: req_wpm,
        max_error_rate: max_err,
        failed_reasons,
        failed_focus_keys,
    }
}

/// Convenience 0-to-5 star rating helper (strict default for `Words` kind without per-key failures).
pub fn calculate_lesson_stars(
    net_wpm: f64,
    accuracy: f64,
    target_wpm: f64,
    min_accuracy: f64,
) -> u32 {
    let empty = HashMap::new();
    evaluate_lesson_gate(
        LessonKind::Words,
        net_wpm,
        accuracy,
        90.0,
        (100.0 - accuracy).max(0.0),
        target_wpm,
        min_accuracy,
        &empty,
    )
    .stars_earned
}

/// Determines lesson type within a 25-lesson unit so every 10th global lesson is a MiniGame
/// and every unit has a capstone ReviewChallenge.
pub fn lesson_kind_for(unit_number: u32, lesson_in_unit: u32) -> LessonKind {
    let global = (unit_number - 1) * LESSONS_PER_UNIT + lesson_in_unit;
    if global.is_multiple_of(10) {
        return LessonKind::MiniGame;
    }
    let unit_ends_on_tenth = (unit_number * LESSONS_PER_UNIT).is_multiple_of(10);
    if (!unit_ends_on_tenth && lesson_in_unit == LESSONS_PER_UNIT)
        || (unit_ends_on_tenth && lesson_in_unit == LESSONS_PER_UNIT - 1)
    {
        return LessonKind::ReviewChallenge;
    }

    match lesson_in_unit {
        1 | 11 => LessonKind::KeyIntro,
        2 | 3 | 4 | 8 | 12 | 13 | 14 => LessonKind::Drill,
        9 | 18 | 19 | 23 | 24 => LessonKind::Sentences,
        _ => LessonKind::Words,
    }
}

/// Generates all 800 lessons (32 units x 25 lessons) deterministically for `layout` at `Standard` length.
pub fn generate_all_lessons(layout: LayoutKind, corpus: &Corpus) -> Vec<LessonDefinition> {
    generate_all_lessons_with_length(layout, corpus, LessonLength::Standard)
}

/// Generates all 800 lessons scaled by `lesson_length`.
pub fn generate_all_lessons_with_length(
    layout: LayoutKind,
    corpus: &Corpus,
    lesson_length: LessonLength,
) -> Vec<LessonDefinition> {
    let units = blueprints_for_layout(layout);
    let precomputed: Vec<(&str, Vec<String>)> = corpus
        .words_for(layout)
        .iter()
        .filter_map(|w| required_keys_for_word(layout, w).map(|keys| (w.as_str(), keys)))
        .collect();
    let mut cumulative_keys: Vec<String> = Vec::new();
    let mut out = Vec::with_capacity(TOTAL_LESSONS_PER_LAYOUT as usize);

    for bp in units {
        for &k in bp.focus_keys {
            if !cumulative_keys.iter().any(|existing| existing == k) {
                cumulative_keys.push(k.to_string());
            }
        }
        for lesson_in_unit in 1..=LESSONS_PER_UNIT {
            out.push(build_lesson_precomputed(
                layout,
                bp,
                lesson_in_unit,
                &cumulative_keys,
                &precomputed,
                lesson_length,
            ));
        }
    }
    out
}

/// Builds a single deterministic lesson by `lesson_id` (`u01-l01` .. `u32-l25`) at `Standard` length.
pub fn generate_lesson_by_id(
    layout: LayoutKind,
    lesson_id: &str,
    corpus: &Corpus,
) -> Option<LessonDefinition> {
    generate_lesson_by_id_with_length(layout, lesson_id, corpus, LessonLength::Standard)
}

/// Builds a single deterministic lesson scaled by `lesson_length`.
pub fn generate_lesson_by_id_with_length(
    layout: LayoutKind,
    lesson_id: &str,
    corpus: &Corpus,
    lesson_length: LessonLength,
) -> Option<LessonDefinition> {
    let (unit_number, lesson_in_unit) = parse_lesson_id(lesson_id)?;
    let units = blueprints_for_layout(layout);
    let bp = units.iter().find(|u| u.unit_number == unit_number)?;
    let mut cumulative_keys = Vec::new();
    for u in units.iter().take_while(|u| u.unit_number <= unit_number) {
        for &k in u.focus_keys {
            if !cumulative_keys.iter().any(|existing| existing == k) {
                cumulative_keys.push(k.to_string());
            }
        }
    }
    Some(build_lesson(
        layout,
        bp,
        lesson_in_unit,
        &cumulative_keys,
        corpus,
        lesson_length,
    ))
}

/// Assembles the full 32-unit Jungle Roadmap merged with persisted `LessonProgressRecord`s.
pub fn build_roadmap_snapshot(
    layout: LayoutKind,
    progress_rows: &[LessonProgressRecord],
) -> JungleRoadmapSnapshot {
    let progress_map: HashMap<&str, &LessonProgressRecord> = progress_rows
        .iter()
        .map(|p| (p.lesson_id.as_str(), p))
        .collect();

    let units_bp = blueprints_for_layout(layout);
    let mut units = Vec::with_capacity(units_bp.len());
    let mut prev_passed = true;
    let mut total_earned_stars = 0u32;
    let mut completed_lessons = 0u32;
    let mut next_lesson_id: Option<String> = None;

    for bp in units_bp {
        let mut lessons = Vec::with_capacity(LESSONS_PER_UNIT as usize);
        let mut unit_stars = 0u32;
        let mut unit_completed = 0u32;
        let mut unit_unlocked = false;

        for lesson_in_unit in 1..=LESSONS_PER_UNIT {
            let id = lesson_id_for(bp.unit_number, lesson_in_unit);
            let global_number = (bp.unit_number - 1) * LESSONS_PER_UNIT + lesson_in_unit;
            let kind = lesson_kind_for(bp.unit_number, lesson_in_unit);
            let (title_en, title_hi) = lesson_titles(bp, lesson_in_unit, kind);
            let rec = progress_map.get(id.as_str()).copied();
            let stars = rec.map_or(0, |r| r.stars.min(5));
            let completed = rec.is_some_and(|r| r.completed);
            let unlocked = prev_passed;

            if unlocked {
                unit_unlocked = true;
            }
            if unlocked && stars < 3 && next_lesson_id.is_none() {
                next_lesson_id = Some(id.clone());
            }

            unit_stars += stars;
            if completed {
                unit_completed += 1;
                completed_lessons += 1;
            }
            prev_passed = stars >= 3;

            let progress_ratio = (lesson_in_unit as f64 - 1.0) / (LESSONS_PER_UNIT as f64);
            let target_wpm = (bp.target_wpm + progress_ratio * 2.0).round();
            let (strict_acc, _, _) = strict_gate_thresholds(kind, target_wpm, bp.min_accuracy);

            lessons.push(LessonNodeSummary {
                id,
                unit_number: bp.unit_number,
                lesson_in_unit,
                global_number,
                kind,
                title_en,
                title_hi,
                focus_keys: bp.focus_keys.iter().map(|s| (*s).to_string()).collect(),
                target_wpm,
                min_accuracy: strict_acc,
                unlocked,
                stars,
                best_wpm: rec.map_or(0.0, |r| r.best_wpm),
                best_accuracy: rec.map_or(0.0, |r| r.best_accuracy),
                completed,
                attempts: rec.map_or(0, |r| r.attempts),
            });
        }

        total_earned_stars += unit_stars;
        units.push(UnitSummary {
            unit_number: bp.unit_number,
            stage: bp.stage,
            title_en: bp.title_en.to_string(),
            title_hi: bp.title_hi.to_string(),
            focus_keys: bp.focus_keys.iter().map(|s| (*s).to_string()).collect(),
            target_wpm: bp.target_wpm,
            min_accuracy: bp.min_accuracy,
            earned_stars: unit_stars,
            max_stars: LESSONS_PER_UNIT * 5,
            completed_lessons: unit_completed,
            unlocked: unit_unlocked,
            lessons,
        });
    }

    JungleRoadmapSnapshot {
        layout,
        total_earned_stars,
        total_max_stars: TOTAL_LESSONS_PER_LAYOUT * 5,
        completed_lessons,
        total_lessons: TOTAL_LESSONS_PER_LAYOUT,
        next_lesson_id: next_lesson_id.unwrap_or_else(|| lesson_id_for(1, 1)),
        units,
    }
}

pub fn next_lesson_id_after(lesson_id: &str) -> Option<String> {
    let (u, l) = parse_lesson_id(lesson_id)?;
    if l < LESSONS_PER_UNIT {
        Some(lesson_id_for(u, l + 1))
    } else if u < UNITS_PER_LAYOUT {
        Some(lesson_id_for(u + 1, 1))
    } else {
        None
    }
}

fn parse_lesson_id(id: &str) -> Option<(u32, u32)> {
    let rest = id.strip_prefix('u')?;
    let (u_str, l_str) = rest.split_once("-l")?;
    let u: u32 = u_str.parse().ok()?;
    let l: u32 = l_str.parse().ok()?;
    if (1..=UNITS_PER_LAYOUT).contains(&u) && (1..=LESSONS_PER_UNIT).contains(&l) {
        Some((u, l))
    } else {
        None
    }
}

fn build_lesson(
    layout: LayoutKind,
    bp: &UnitBlueprint,
    lesson_in_unit: u32,
    cumulative_keys: &[String],
    corpus: &Corpus,
    lesson_length: LessonLength,
) -> LessonDefinition {
    let precomputed: Vec<(&str, Vec<String>)> = corpus
        .words_for(layout)
        .iter()
        .filter_map(|w| required_keys_for_word(layout, w).map(|keys| (w.as_str(), keys)))
        .collect();
    build_lesson_precomputed(
        layout,
        bp,
        lesson_in_unit,
        cumulative_keys,
        &precomputed,
        lesson_length,
    )
}

fn build_lesson_precomputed(
    layout: LayoutKind,
    bp: &UnitBlueprint,
    lesson_in_unit: u32,
    cumulative_keys: &[String],
    precomputed: &[(&str, Vec<String>)],
    lesson_length: LessonLength,
) -> LessonDefinition {
    let id = lesson_id_for(bp.unit_number, lesson_in_unit);
    let global_number = (bp.unit_number - 1) * LESSONS_PER_UNIT + lesson_in_unit;
    let kind = lesson_kind_for(bp.unit_number, lesson_in_unit);
    let (title_en, title_hi) = lesson_titles(bp, lesson_in_unit, kind);

    let layout_seed = match layout {
        LayoutKind::EnQwerty => 1_000_003u64,
        LayoutKind::HiInscript => 2_000_003u64,
        LayoutKind::HiRemingtonGail => 3_000_003u64,
    };
    let seed = layout_seed ^ ((global_number as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let mut rng = StdRng::seed_from_u64(seed);

    let (words, stage_markers) = generate_lesson_words_and_stages(
        layout,
        bp,
        kind,
        lesson_in_unit,
        cumulative_keys,
        precomputed,
        lesson_length,
        &mut rng,
    );

    let progress_ratio = (lesson_in_unit as f64 - 1.0) / (LESSONS_PER_UNIT as f64);
    let target_wpm = (bp.target_wpm + progress_ratio * 2.0).round();
    let (strict_acc, _, _) = strict_gate_thresholds(kind, target_wpm, bp.min_accuracy);

    LessonDefinition {
        id,
        layout,
        unit_number: bp.unit_number,
        lesson_in_unit,
        global_number,
        stage: bp.stage,
        kind,
        title_en,
        title_hi,
        focus_keys: bp.focus_keys.iter().map(|s| (*s).to_string()).collect(),
        target_wpm,
        min_accuracy: strict_acc,
        words,
        stage_markers,
    }
}

fn lesson_titles(bp: &UnitBlueprint, lesson_in_unit: u32, kind: LessonKind) -> (String, String) {
    let (en_tag, hi_tag) = match kind {
        LessonKind::KeyIntro => ("Key Introduction", "नई कुंजी परिचय"),
        LessonKind::Drill => ("Rhythm Drill", "लयबद्ध अभ्यास"),
        LessonKind::Words => ("Word Builder", "शब्द निर्माण"),
        LessonKind::Sentences => ("Sentence Flow", "वाक्य अभ्यास"),
        LessonKind::MiniGame => ("Balloon Pop Challenge", "बैलून पॉप गेम"),
        LessonKind::ReviewChallenge => ("Unit Boss Challenge", "इकाई दक्षता परीक्षा"),
    };
    (
        format!("{en_tag} · U{}.{}", bp.unit_number, lesson_in_unit),
        format!("{hi_tag} · {}.{}", bp.unit_number, lesson_in_unit),
    )
}

#[allow(clippy::too_many_arguments)]
fn generate_lesson_words_and_stages(
    layout: LayoutKind,
    bp: &UnitBlueprint,
    kind: LessonKind,
    lesson_in_unit: u32,
    cumulative_keys: &[String],
    precomputed: &[(&str, Vec<String>)],
    lesson_length: LessonLength,
    rng: &mut impl Rng,
) -> (Vec<String>, Vec<LessonStageMarker>) {
    let unlocked_set: HashSet<&str> = cumulative_keys.iter().map(String::as_str).collect();
    let focus_set: HashSet<&str> = bp.focus_keys.iter().copied().collect();

    let mut matching_corpus: Vec<String> = Vec::new();
    let mut focus_corpus: Vec<String> = Vec::new();
    for (word, req) in precomputed {
        if req.iter().all(|k| unlocked_set.contains(k.as_str())) {
            matching_corpus.push((*word).to_string());
            if req.iter().any(|k| focus_set.contains(k.as_str())) {
                focus_corpus.push((*word).to_string());
            }
        }
    }

    let phrase_words: Vec<String> = bp
        .sample_phrases
        .iter()
        .flat_map(|p| p.split_whitespace().map(str::to_string))
        .collect();

    match kind {
        LessonKind::KeyIntro => {
            let target = lesson_length.scale(40, 24);
            let p1 = target / 3;
            let p2 = (target * 2) / 3;
            let base = build_intro_patterns(layout, bp, lesson_in_unit, p2);
            let mut out = base;
            let mix_pool = if !focus_corpus.is_empty() {
                &focus_corpus
            } else {
                &matching_corpus
            };
            if !mix_pool.is_empty() {
                while out.len() < target {
                    out.push(mix_pool[rng.random_range(0..mix_pool.len())].clone());
                }
            } else {
                let extra = build_intro_patterns(layout, bp, lesson_in_unit + 1, target - out.len());
                out.extend(extra);
            }
            let stages = vec![
                LessonStageMarker {
                    label_en: "Solo Rhythm".to_string(),
                    label_hi: "एकल लय".to_string(),
                    start_word_index: 0,
                },
                LessonStageMarker {
                    label_en: "Home-Row Alternation".to_string(),
                    label_hi: "होम रो संयोजन".to_string(),
                    start_word_index: p1 as u32,
                },
                LessonStageMarker {
                    label_en: "Mini-Mix".to_string(),
                    label_hi: "लघु अभ्यास".to_string(),
                    start_word_index: p2 as u32,
                },
            ];
            (out, stages)
        }
        LessonKind::Drill => {
            let target = lesson_length.scale(50, 30);
            let p1 = target / 3;
            let p2 = (target * 2) / 3;
            let patterns = build_drill_patterns(layout, bp, cumulative_keys, target, rng);
            let words = if focus_corpus.len() >= 4 {
                interleave_words(&patterns, &focus_corpus, target, rng)
            } else {
                patterns
            };
            let stages = vec![
                LessonStageMarker {
                    label_en: "Warm-up".to_string(),
                    label_hi: "वॉर्म-अप".to_string(),
                    start_word_index: 0,
                },
                LessonStageMarker {
                    label_en: "Core Pattern".to_string(),
                    label_hi: "मुख्य पैटर्न".to_string(),
                    start_word_index: p1 as u32,
                },
                LessonStageMarker {
                    label_en: "Speed Check".to_string(),
                    label_hi: "गति जाँच".to_string(),
                    start_word_index: p2 as u32,
                },
            ];
            (words, stages)
        }
        LessonKind::Words => {
            let target = lesson_length.scale(45, 27);
            let pool = if !focus_corpus.is_empty() {
                &focus_corpus
            } else if !matching_corpus.is_empty() {
                &matching_corpus
            } else {
                &phrase_words
            };
            // 70% focus keys + 30% cumulative review
            let words = sample_weighted_words(pool, &matching_corpus, target, 0.70, rng);
            let stages = vec![
                LessonStageMarker {
                    label_en: "Focus Words".to_string(),
                    label_hi: "मुख्य शब्द".to_string(),
                    start_word_index: 0,
                },
                LessonStageMarker {
                    label_en: "Review Mix".to_string(),
                    label_hi: "मिश्रित शब्द".to_string(),
                    start_word_index: ((target as f64) * 0.65).round() as u32,
                },
            ];
            (words, stages)
        }
        LessonKind::Sentences => {
            let target = lesson_length.scale(60, 36);
            let out = build_multi_sentence_flow(bp, &matching_corpus, &phrase_words, target, lesson_in_unit, rng);
            let stages = vec![
                LessonStageMarker {
                    label_en: "Warm-up Phrases".to_string(),
                    label_hi: "वाक्यांश अभ्यास".to_string(),
                    start_word_index: 0,
                },
                LessonStageMarker {
                    label_en: "Sentence Flow".to_string(),
                    label_hi: "वाक्य प्रवाह".to_string(),
                    start_word_index: (target / 3) as u32,
                },
                LessonStageMarker {
                    label_en: "Rhythm Finish".to_string(),
                    label_hi: "लय समापन".to_string(),
                    start_word_index: ((target * 2) / 3) as u32,
                },
            ];
            (out, stages)
        }
        LessonKind::ReviewChallenge => {
            let target = lesson_length.scale(90, 54);
            let out = build_multi_sentence_flow(bp, &matching_corpus, &phrase_words, target, lesson_in_unit, rng);
            let stages = vec![
                LessonStageMarker {
                    label_en: "Warm-up".to_string(),
                    label_hi: "वॉर्म-अप".to_string(),
                    start_word_index: 0,
                },
                LessonStageMarker {
                    label_en: "Core Mastery".to_string(),
                    label_hi: "मुख्य दक्षता".to_string(),
                    start_word_index: (target / 4) as u32,
                },
                LessonStageMarker {
                    label_en: "Endurance Test".to_string(),
                    label_hi: "सहनशक्ति परीक्षा".to_string(),
                    start_word_index: (target / 2) as u32,
                },
                LessonStageMarker {
                    label_en: "Final Sprint".to_string(),
                    label_hi: "अंतिम चरण".to_string(),
                    start_word_index: ((target * 3) / 4) as u32,
                },
            ];
            (out, stages)
        }
        LessonKind::MiniGame => {
            let target = lesson_length.scale(32, 20);
            let fallback = if !matching_corpus.is_empty() {
                matching_corpus
            } else if !phrase_words.is_empty() {
                phrase_words
            } else {
                build_intro_patterns(layout, bp, lesson_in_unit, target)
            };
            let compact: Vec<String> = fallback
                .iter()
                .filter(|w| w.chars().count() <= 10)
                .cloned()
                .collect();
            let pool = if compact.is_empty() { &fallback } else { &compact };
            let words = sample_weighted_words(pool, &fallback, target, 0.75, rng);
            let stages = vec![LessonStageMarker {
                label_en: "Escalating Wave".to_string(),
                label_hi: "बढ़ती गति वेव".to_string(),
                start_word_index: 0,
            }];
            (words, stages)
        }
    }
}

fn build_multi_sentence_flow(
    bp: &UnitBlueprint,
    matching_corpus: &[String],
    phrase_words: &[String],
    target: usize,
    lesson_in_unit: u32,
    rng: &mut impl Rng,
) -> Vec<String> {
    let mut out = Vec::with_capacity(target);
    let phrase_count = bp.sample_phrases.len().max(1);
    let start_idx = lesson_in_unit as usize % phrase_count;
    for offset in 0..phrase_count {
        if out.len() >= target {
            break;
        }
        let phrase = bp.sample_phrases[(start_idx + offset) % phrase_count];
        for tok in phrase.split_whitespace() {
            out.push(tok.to_string());
            if out.len() >= target {
                break;
            }
        }
    }
    let extra_pool = if !matching_corpus.is_empty() {
        matching_corpus
    } else {
        phrase_words
    };
    while out.len() < target && !extra_pool.is_empty() {
        let pick = extra_pool[rng.random_range(0..extra_pool.len())].clone();
        if extra_pool.len() > 1 && out.last().is_some_and(|p| p == &pick) {
            continue;
        }
        out.push(pick);
    }
    out
}

fn build_intro_patterns(
    layout: LayoutKind,
    bp: &UnitBlueprint,
    lesson_in_unit: u32,
    target_len: usize,
) -> Vec<String> {
    let keys = bp.focus_keys;
    let primary = keys
        .get(((lesson_in_unit as usize) / 10) % keys.len())
        .copied()
        .unwrap_or(keys[0]);
    let secondary = keys.get((keys.len() > 1) as usize).copied().unwrap_or(primary);

    let cycle: Vec<String> = if layout != LayoutKind::EnQwerty {
        let token_a = safe_hindi_token(layout, primary, "क");
        let token_b = safe_hindi_token(layout, secondary, "र");
        vec![
            token_a.clone(),
            token_a.clone(),
            token_b.clone(),
            token_b.clone(),
            format!("{token_a}{token_b}"),
            format!("{token_b}{token_a}"),
            format!("{token_a}{token_a}"),
            format!("{token_b}{token_b}"),
            token_a,
            token_b,
        ]
    } else {
        let a = primary;
        let b = secondary;
        vec![
            format!("{a}{a}{a}"),
            format!("{b}{b}{b}"),
            format!("{a}{b}{a}"),
            format!("{b}{a}{b}"),
            format!("{a}{a}{b}{b}"),
            format!("{b}{b}{a}{a}"),
            format!("{a}{b}{a}{b}"),
            format!("{b}{a}{b}{a}"),
            format!("{a}{b}"),
            format!("{b}{a}"),
        ]
    };

    let mut out = Vec::with_capacity(target_len);
    for i in 0..target_len {
        out.push(cycle[i % cycle.len()].clone());
    }
    out
}

fn build_drill_patterns(
    layout: LayoutKind,
    bp: &UnitBlueprint,
    cumulative_keys: &[String],
    target_len: usize,
    rng: &mut impl Rng,
) -> Vec<String> {
    let mut out = Vec::with_capacity(target_len);
    let anchor = if layout == LayoutKind::EnQwerty {
        cumulative_keys.first().map(String::as_str).unwrap_or("f")
    } else {
        "क"
    };
    for idx in 0..target_len {
        let k = bp.focus_keys[idx % bp.focus_keys.len()];
        let partner = bp.focus_keys[(idx + 1) % bp.focus_keys.len()];
        if layout == LayoutKind::EnQwerty {
            let a = if k.chars().all(|c| c.is_ascii_alphanumeric()) { k } else { anchor };
            let b = if partner.chars().all(|c| c.is_ascii_alphanumeric()) { partner } else { anchor };
            let pattern = match idx % 4 {
                0 => format!("{a}{b}{a}"),
                1 => format!("{a}{anchor}{b}"),
                2 => format!("{b}{a}{anchor}"),
                _ => format!("{a}{a}{b}{b}"),
            };
            out.push(pattern);
        } else {
            let t1 = safe_hindi_token(layout, k, "क");
            let t2 = safe_hindi_token(layout, partner, "र");
            let phrase_word = bp
                .sample_phrases
                .first()
                .and_then(|s| s.split_whitespace().nth(idx % 3))
                .map(str::to_string);
            if idx % 3 == 2
                && let Some(pw) = phrase_word
            {
                out.push(pw);
            } else if rng.random_bool(0.5) {
                out.push(format!("{t1}{t2}"));
            } else {
                out.push(format!("{t2}{t1}"));
            }
        }
    }
    out
}

fn safe_hindi_token(layout: LayoutKind, key: &str, base_consonant: &str) -> String {
    match key {
        "ा" | "ि" | "ी" | "ु" | "ू" | "े" | "ै" | "ो" | "ौ" | "ृ" | "ं" | "ँ" | "ः" | "़" => {
            format!("{base_consonant}{key}")
        }
        "्" => format!("{base_consonant}्त"),
        "्र" => "प्र".to_string(),
        "र्" => "कर्म".to_string(),
        "क्" | "त्" | "म्" | "स्" | "न्" | "थ्" | "भ्" | "श्" | "ध्" | "ख्" | "ष्" | "ण्" | "घ्" | "क्ष्" => {
            let full: String = key.chars().take_while(|&c| c != '\u{094D}').collect();
            if full == "क्ष" {
                "क्षमा".to_string()
            } else if layout == LayoutKind::HiRemingtonGail {
                format!("{full}र")
            } else {
                format!("{key}त")
            }
        }
        "। " | "।" | "," | ";" | "." | "(" | ")" | "-" | "?" => format!("{base_consonant}र{key}"),
        _ => key.to_string(),
    }
}

fn interleave_words(
    drills: &[String],
    vocab: &[String],
    target_len: usize,
    rng: &mut impl Rng,
) -> Vec<String> {
    let mut out = Vec::with_capacity(target_len);
    for i in 0..target_len {
        if i % 2 == 0 || vocab.is_empty() {
            out.push(drills[i % drills.len()].clone());
        } else {
            out.push(vocab[rng.random_range(0..vocab.len())].clone());
        }
    }
    out
}

fn sample_weighted_words(
    primary: &[String],
    secondary: &[String],
    count: usize,
    primary_ratio: f64,
    rng: &mut impl Rng,
) -> Vec<String> {
    let mut out = Vec::with_capacity(count);
    let primary_target = ((count as f64) * primary_ratio).round() as usize;
    for i in 0..count {
        let use_primary = !primary.is_empty() && (i < primary_target || secondary.is_empty());
        let pool = if use_primary { primary } else { secondary };
        if pool.is_empty() {
            break;
        }
        let mut pick = &pool[rng.random_range(0..pool.len())];
        if pool.len() > 1 && out.last().is_some_and(|prev| prev == pick) {
            pick = &pool[(rng.random_range(1..pool.len())) % pool.len()];
        }
        out.push(pick.clone());
    }
    out
}
