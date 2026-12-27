pub mod adaptive;
pub mod corpus;
pub mod curriculum;
pub mod error;
pub mod grapheme;
pub mod keymap;
pub mod metrics;
pub mod session;
pub mod storage;

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use rand::SeedableRng;
    use rand::rngs::StdRng;

    use crate::adaptive::{
        MAX_LATENCY_CAP_MS, MIN_SAMPLES_FOR_UNLOCK, default_key_stats, generate_adaptive_line,
        generate_weak_drill_line, recompute_scores, record_telemetry_and_check_unlock,
        required_keys_for_word, unlock_sequence,
    };
    use crate::corpus::Corpus;
    use crate::curriculum::{
        LessonKind, TOTAL_LESSONS_PER_LAYOUT, UNITS_PER_LAYOUT, calculate_lesson_stars,
        generate_all_lessons,
    };
    #[cfg(feature = "sqlite")]
    use crate::curriculum::LessonProgressRecord;
    use crate::grapheme::{GraphemeStatus, split_graphemes};
    use crate::keymap::remington_gail::RemingtonIme;
    use crate::keymap::{KeyInputEvent, LayoutKind, MappedKeyAction, PhysicalKey, qwerty};
    use crate::session::{KeySoundKind, PracticeMode, SessionEngine};
    use crate::storage::{AppSettings, MemoryStorage};
    #[cfg(feature = "sqlite")]
    use crate::storage::{CustomPassage, SessionRecord, SqliteStorage};

    fn key_evt(code: &str, shift: bool, caps_lock: bool, ts: f64) -> KeyInputEvent {
        KeyInputEvent {
            code: code.to_string(),
            shift,
            alt_gr: false,
            ctrl: false,
            caps_lock,
            timestamp_ms: ts,
        }
    }

    #[test]
    fn qwerty_respects_caps_lock_only_on_letters() {
        assert_eq!(
            qwerty::map_key(PhysicalKey::KeyA, false, true),
            MappedKeyAction::Insert("A".to_string())
        );
        assert_eq!(
            qwerty::map_key(PhysicalKey::KeyA, true, true),
            MappedKeyAction::Insert("a".to_string())
        );
        assert_eq!(
            qwerty::map_key(PhysicalKey::Digit1, false, true),
            MappedKeyAction::Insert("1".to_string())
        );
    }

    #[test]
    fn hindi_layouts_ignore_caps_lock_safeguard() {
        let mut engine = SessionEngine::new().unwrap();
        let snap = engine
            .start_with_words(LayoutKind::HiInscript, vec!["कर".to_string()])
            .unwrap();
        assert_eq!(snap.graphemes, vec!["क", "र"]);

        let d1 = engine.process_key(&key_evt("KeyK", false, true, 100.0)).unwrap();
        assert_eq!(d1.grapheme_index, 1);
        assert_eq!(d1.committed_updates[0].status, GraphemeStatus::Matched);
    }

    #[test]
    fn remington_ime_visual_short_i_and_conjunct_reordering() {
        let mut ime = RemingtonIme::new();
        let (_, buf) = ime.process_key(PhysicalKey::KeyF, false, false, "");
        assert_eq!(ime.pending_preview(), Some("ि"));
        assert_eq!(buf, "");

        let (_, buf) = ime.process_key(PhysicalKey::KeyD, true, false, &buf);
        assert_eq!(buf, "क्");
        assert_eq!(ime.pending_preview(), Some("ि"));

        let (_, buf) = ime.process_key(PhysicalKey::KeyR, false, false, &buf);
        assert_eq!(buf, "क्ति");
        assert_eq!(ime.pending_preview(), None);
    }

    #[test]
    fn remington_ime_space_flushes_dangling_short_i_safeguard() {
        let mut ime = RemingtonIme::new();
        let (_, buf) = ime.process_key(PhysicalKey::KeyF, false, false, "");
        assert_eq!(ime.pending_preview(), Some("ि"));

        let (act, _) = ime.process_key(PhysicalKey::Space, false, false, &buf);
        assert_eq!(act, MappedKeyAction::FlushSpace);
        assert_eq!(ime.pending_preview(), None);

        let (_, next_buf) = ime.process_key(PhysicalKey::KeyD, false, false, "");
        assert_eq!(next_buf, "क");
    }

    #[test]
    fn remington_ime_reph_and_virama_strip() {
        let mut ime = RemingtonIme::new();
        let (_, buf) = ime.process_key(PhysicalKey::KeyF, true, false, "");
        let (_, buf) = ime.process_key(PhysicalKey::KeyK, false, false, &buf);
        assert_eq!(buf, "थ");

        ime.reset();
        let (_, buf) = ime.process_key(PhysicalKey::KeyB, false, false, "");
        let (_, buf) = ime.process_key(PhysicalKey::KeyZ, true, false, &buf);
        assert_eq!(buf, "ई");

        ime.reset();
        let (_, buf) = ime.process_key(PhysicalKey::KeyD, false, false, "");
        let (_, buf) = ime.process_key(PhysicalKey::KeyE, false, false, &buf);
        let (_, buf) = ime.process_key(PhysicalKey::KeyZ, true, false, &buf);
        assert_eq!(buf, "कर्म");
    }

    #[test]
    fn grapheme_splitter_groups_devanagari_clusters() {
        assert_eq!(split_graphemes("क्ति"), vec!["क्ति"]);
        assert_eq!(split_graphemes("अक्षर"), vec!["अ", "क्ष", "र"]);
        assert_eq!(split_graphemes("द्वार"), vec!["द्वा", "र"]);
    }

    #[test]
    fn session_engine_lightweight_delta_and_line_rollover() {
        let mut engine = SessionEngine::new().unwrap();
        let snap = engine
            .start_with_words(LayoutKind::EnQwerty, vec!["hi".to_string(), "ok".to_string()])
            .unwrap();
        assert_eq!(snap.graphemes, vec!["h", "i", " ", "o", "k"]);

        let d1 = engine.process_key(&key_evt("KeyH", false, false, 1000.0)).unwrap();
        assert_eq!(d1.grapheme_index, 1);
        assert!(!d1.line_completed);
        assert!(d1.next_line.is_none());

        let d2 = engine.process_key(&key_evt("KeyX", false, false, 1200.0)).unwrap();
        assert_eq!(d2.grapheme_index, 2);
        assert_eq!(d2.committed_updates[0].status, GraphemeStatus::Error);
        assert_eq!(d2.sound_kind, KeySoundKind::Error);

        let d_bs = engine.process_key(&key_evt("Backspace", false, false, 1350.0)).unwrap();
        assert_eq!(d_bs.grapheme_index, 1);
        assert_eq!(d_bs.committed_updates[0].status, GraphemeStatus::Pending);

        engine.process_key(&key_evt("KeyI", false, false, 1500.0)).unwrap();
        engine.process_key(&key_evt("Space", false, false, 1650.0)).unwrap();
        engine.process_key(&key_evt("KeyO", false, false, 1800.0)).unwrap();
        let d_end = engine.process_key(&key_evt("KeyK", false, false, 1950.0)).unwrap();
        assert!(d_end.line_completed);
        assert!(d_end.next_line.is_some());
        assert_eq!(d_end.next_line.unwrap().line_index, 1);
        assert_eq!(d_end.grapheme_index, 0);
        assert!(d_end.metrics.gross_wpm > 0.0);
    }

    #[test]
    fn remington_session_space_flush_end_to_end() {
        let mut engine = SessionEngine::new().unwrap();
        engine
            .start_with_words(
                LayoutKind::HiRemingtonGail,
                vec!["कि".to_string(), "कर".to_string()],
            )
            .unwrap();

        let d1 = engine.process_key(&key_evt("KeyF", false, false, 100.0)).unwrap();
        assert_eq!(d1.pending_ime_preview.as_deref(), Some("ि"));

        let d_sp = engine.process_key(&key_evt("Space", false, false, 200.0)).unwrap();
        assert_eq!(d_sp.pending_ime_preview, None);
        assert_eq!(d_sp.grapheme_index, 2);

        let d_ka = engine.process_key(&key_evt("KeyD", false, false, 350.0)).unwrap();
        assert_eq!(d_ka.grapheme_index, 3);
    }

    #[test]
    fn adaptive_weakness_weight_formula_and_latency_cap() {
        let settings = AppSettings::default(); // 25 WPM, 95% Acc, 85 threshold
        let mut stats = default_key_stats(LayoutKind::EnQwerty);
        let a = &mut stats[0];
        a.hits = 19;
        a.misses = 1; // 5% error rate
        a.ema_latency_ms = 480.0; // exact 25 WPM
        recompute_scores(a, &settings);
        assert!(a.confidence_score >= 85.0, "expected >= 85, got {}", a.confidence_score);

        // Extremely slow latency (>2500ms) is capped at 2500ms
        a.hits = 20;
        a.misses = 0;
        a.ema_latency_ms = 9999.0;
        recompute_scores(a, &settings);
        let expected_max_lat_weakness = 0.30; // 0 error * 0.7 + 1.0 * 0.3
        assert!((a.weakness_weight - expected_max_lat_weakness).abs() < 0.001);
        assert!(MAX_LATENCY_CAP_MS == 2500.0);
    }

    #[test]
    fn adaptive_progressive_unlock_triggers_when_home_row_mastered() {
        let settings = AppSettings::default();
        let mut stats = default_key_stats(LayoutKind::EnQwerty);
        let initial_unlocked: Vec<String> = stats
            .iter()
            .filter(|s| s.unlocked)
            .map(|s| s.key_id.clone())
            .collect();
        assert_eq!(initial_unlocked, vec!["a", "s", "d", "f", "j", "k", "l"]);
        assert!(!stats[7].unlocked); // 'e' locked initially

        let mut unlocked_evt = None;
        for key in &initial_unlocked {
            for _ in 0..MIN_SAMPLES_FOR_UNLOCK {
                unlocked_evt = record_telemetry_and_check_unlock(
                    &mut stats,
                    key,
                    Some(320.0),
                    true,
                    &settings,
                    None,
                );
            }
        }
        let evt = unlocked_evt.expect("expected next key 'e' to unlock once home row mastered");
        assert_eq!(evt.key_id, "e");
        assert!(stats[7].unlocked);
    }

    #[test]
    fn adaptive_word_generator_filters_strictly_and_weights_top3_weak_keys() {
        let corpus = Corpus::load_embedded().unwrap();
        let mut stats = default_key_stats(LayoutKind::EnQwerty);
        // Unlock 'e' and 'n' alongside Home Row, make 'e', 'j', 'k' clearly weakest
        for s in &mut stats {
            if matches!(s.key_id.as_str(), "e" | "n") {
                s.unlocked = true;
            }
            if s.unlocked {
                s.hits = 30;
                s.misses = 0;
                s.ema_latency_ms = 260.0;
                s.weakness_weight = 0.05;
                s.confidence_score = 95.0;
            }
            if matches!(s.key_id.as_str(), "e" | "j" | "k") {
                s.misses = 15;
                s.weakness_weight = 0.75;
                s.confidence_score = 25.0;
            }
        }

        let unlocked_set: HashSet<&str> = stats
            .iter()
            .filter(|s| s.unlocked)
            .map(|s| s.key_id.as_str())
            .collect();
        let mut r = StdRng::seed_from_u64(42);
        let words = generate_adaptive_line(LayoutKind::EnQwerty, &stats, &corpus, 20, &mut r).unwrap();
        assert_eq!(words.len(), 20);

        let mut weak_hits = 0usize;
        for w in &words {
            let keys = required_keys_for_word(LayoutKind::EnQwerty, w).unwrap();
            assert!(
                keys.iter().all(|k| unlocked_set.contains(k.as_str())),
                "word '{}' used a locked key!",
                w
            );
            if keys.iter().any(|k| matches!(k.as_str(), "e" | "j" | "k")) {
                weak_hits += 1;
            }
        }
        // At least 60% (12 of 20) should cover weak keys (plus some of the 40% random pool naturally also hit 'e')
        assert!(weak_hits >= 12, "expected >= 12 weak-key words, got {weak_hits}");
    }

    #[test]
    fn all_layouts_generate_valid_words_at_home_row_and_progressively() {
        let corpus = Corpus::load_embedded().unwrap();
        let mut r = StdRng::seed_from_u64(7);
        for layout in [
            LayoutKind::EnQwerty,
            LayoutKind::HiInscript,
            LayoutKind::HiRemingtonGail,
        ] {
            let mut stats = default_key_stats(layout);
            // Verify Home Row (tier 0) generates full 18-word line
            let line0 = generate_adaptive_line(layout, &stats, &corpus, 18, &mut r).unwrap();
            assert_eq!(line0.len(), 18, "tier 0 failed for {layout}");

            // Progressively unlock every key and verify line generation succeeds at every tier
            let total = unlock_sequence(layout).len();
            for idx in 0..total {
                stats[idx].unlocked = true;
                let line = generate_adaptive_line(layout, &stats, &corpus, 18, &mut r).unwrap();
                assert_eq!(line.len(), 18, "tier {idx} failed for {layout}");
            }
        }
    }

    #[cfg(feature = "sqlite")]
    #[test]
    fn sqlite_storage_and_backup_roundtrip() {
        let mut storage = SqliteStorage::open_in_memory().unwrap();
        let mut settings = storage.load_or_init_settings().unwrap();
        settings.target_wpm = 35.0;
        settings.ui_lang = "hi".to_string();
        storage.save_settings(&settings).unwrap();

        let mut stats = default_key_stats(LayoutKind::HiInscript);
        stats[0].hits = 25;
        stats[0].misses = 1;
        stats[0].ema_latency_ms = 390.0;
        recompute_scores(&mut stats[0], &settings);
        storage.upsert_key_stats(&stats).unwrap();

        storage
            .record_typing_session(&SessionRecord {
                id: "sess-1".to_string(),
                layout: LayoutKind::HiInscript,
                mode: "adaptive".to_string(),
                duration_ms: 42_000,
                gross_wpm: 38.5,
                net_wpm: 36.2,
                kph: 10860.0,
                accuracy: 96.4,
                consistency: 88.1,
                total_chars: 135,
                errors: 3,
                created_at: "2026-11-25T15:50:00Z".to_string(),
            })
            .unwrap();

        storage
            .save_custom_passage(&CustomPassage {
                id: "psg-1".to_string(),
                language: "hi".to_string(),
                title: "CPCT Practice".to_string(),
                content: "अभ्यास से ही सिद्धि मिलती है।".to_string(),
                created_at: "2026-11-25T15:50:00Z".to_string(),
            })
            .unwrap();

        let backup = storage.export_backup().unwrap();
        let json = serde_json::to_string(&backup).unwrap();
        let parsed: crate::storage::BackupBundleV1 = serde_json::from_str(&json).unwrap();

        let mut fresh = SqliteStorage::open_in_memory().unwrap();
        fresh.import_backup(&parsed, true).unwrap();

        let loaded_settings = fresh.load_or_init_settings().unwrap();
        assert_eq!(loaded_settings.target_wpm, 35.0);
        assert_eq!(loaded_settings.ui_lang, "hi");

        let loaded_stats = fresh.load_key_stats(LayoutKind::HiInscript).unwrap();
        assert_eq!(loaded_stats[0].hits, 25);
        assert_eq!(fresh.list_typing_sessions(None, 10).unwrap().len(), 1);
        assert_eq!(fresh.list_custom_passages().unwrap().len(), 1);
    }

    #[test]
    fn exam_mode_strict_backspace_and_passage_listing() {
        let mut engine = SessionEngine::new().unwrap();
        let passages = engine.list_exam_passages().unwrap();
        assert!(passages.len() >= 6);
        assert!(passages.iter().any(|p| p.language == "hi"));

        let snap = engine
            .start_exam_session(LayoutKind::EnQwerty, "alpha beta".to_string(), 60, false)
            .unwrap();
        assert_eq!(snap.mode, PracticeMode::Exam);
        assert!(!snap.allow_backspace);
        assert_eq!(snap.exam_duration_secs, Some(60));

        // Typing 'a' advances to index 1; strict backspace must NOT step back
        engine.process_key(&key_evt("KeyA", false, false, 100.0)).unwrap();
        let d_bs = engine.process_key(&key_evt("Backspace", false, false, 200.0)).unwrap();
        assert_eq!(d_bs.grapheme_index, 1);
        assert_eq!(d_bs.sound_kind, KeySoundKind::Error);

        let summary = engine.finish_session().unwrap();
        assert_eq!(summary.mode, PracticeMode::Exam);
    }

    #[test]
    fn weak_key_drill_prioritizes_requested_keys() {
        let corpus = Corpus::load_embedded().unwrap();
        let stats = default_key_stats(LayoutKind::EnQwerty);
        let mut r = StdRng::seed_from_u64(99);
        let words = generate_weak_drill_line(
            LayoutKind::EnQwerty,
            &stats,
            &["k".to_string()],
            &corpus,
            18,
            &mut r,
        )
        .unwrap();
        assert_eq!(words.len(), 18);
        let k_count = words.iter().filter(|w| w.contains('k')).count();
        assert!(k_count >= 12, "expected heavy 'k' drill ratio, got {k_count}");
    }

    #[test]
    fn curriculum_generates_700_valid_lessons_for_all_layouts() {
        let corpus = Corpus::load_embedded().unwrap();
        for layout in [
            LayoutKind::EnQwerty,
            LayoutKind::HiInscript,
            LayoutKind::HiRemingtonGail,
        ] {
            let lessons = generate_all_lessons(layout, &corpus);
            assert_eq!(lessons.len(), TOTAL_LESSONS_PER_LAYOUT as usize);
            assert_eq!(lessons.len(), 800);

            let mut review_units = HashSet::new();
            let mut mini_game_count = 0u32;
            for lesson in &lessons {
                assert!(!lesson.words.is_empty(), "empty words in {}", lesson.id);
                let joined = lesson.words.join(" ");
                assert!(!split_graphemes(&joined).is_empty());
                if lesson.global_number % 10 == 0 {
                    assert_eq!(lesson.kind, LessonKind::MiniGame);
                    mini_game_count += 1;
                }
                if lesson.kind == LessonKind::ReviewChallenge {
                    review_units.insert(lesson.unit_number);
                }
            }
            assert_eq!(mini_game_count, 80);
            assert_eq!(review_units.len(), UNITS_PER_LAYOUT as usize);
        }
    }

    #[test]
    fn lesson_5_star_scoring_and_roadmap_unlock() {
        assert_eq!(calculate_lesson_stars(50.0, 99.0, 25.0, 90.0), 5);
        assert_eq!(calculate_lesson_stars(32.0, 95.0, 25.0, 90.0), 4);
        assert_eq!(calculate_lesson_stars(25.0, 92.0, 25.0, 90.0), 3);
        assert_eq!(calculate_lesson_stars(18.0, 90.0, 25.0, 90.0), 2);
        assert_eq!(calculate_lesson_stars(10.0, 84.0, 25.0, 90.0), 1);
        assert_eq!(calculate_lesson_stars(30.0, 70.0, 25.0, 90.0), 0);
        // Very slow typing (2 WPM) must NOT earn a free 1-star pass anymore
        assert_eq!(calculate_lesson_stars(2.0, 95.0, 25.0, 90.0), 0);

        let mut engine = SessionEngine::new().unwrap();
        let map_initial = engine.get_jungle_roadmap(LayoutKind::EnQwerty).unwrap();
        assert_eq!(map_initial.total_lessons, 800);
        assert_eq!(map_initial.total_max_stars, 4000);
        assert!(map_initial.units[0].lessons[0].unlocked);
        assert!(!map_initial.units[0].lessons[1].unlocked);

        // Complete u01-l01 with >= 3 stars and verify u01-l02 unlocks while adaptive stats stay clean
        engine
            .start_jungle_lesson(LayoutKind::EnQwerty, "u01-l01")
            .unwrap();
        let res = engine
            .complete_jungle_lesson(Some(35.0), Some(99.0), Some(0), Some(40))
            .unwrap();
        assert_eq!(res.stars_earned, 5);
        assert!(res.next_lesson_unlocked);
        assert_eq!(res.next_lesson_id.as_deref(), Some("u01-l02"));

        let map_after = engine.get_jungle_roadmap(LayoutKind::EnQwerty).unwrap();
        assert!(map_after.units[0].lessons[1].unlocked);
        assert_eq!(map_after.total_earned_stars, 5);
        assert_eq!(engine.key_stats().iter().map(|k| k.hits + k.misses).sum::<u32>(), 0);
    }

    #[test]
    fn adaptive_v2_markov_bigram_exam_rhythm_and_decay() {
        use crate::adaptive::{
            AdaptiveSubMode, StartingLevel, apply_starting_level, generate_adaptive_line_v2,
            record_bigram_telemetry, record_key_telemetry_only,
        };
        use crate::grapheme::normalize_nfc;

        let corpus = Corpus::load_embedded().unwrap();
        let mut r = StdRng::seed_from_u64(123);
        let settings = AppSettings::default();

        // 1. Markov pseudo-words obey unlocked keys & valid Devanagari clusters
        for layout in [
            LayoutKind::EnQwerty,
            LayoutKind::HiInscript,
            LayoutKind::HiRemingtonGail,
        ] {
            let stats = default_key_stats(layout);
            let pseudo = generate_adaptive_line_v2(
                layout,
                &stats,
                &[],
                &corpus,
                AdaptiveSubMode::ReflexPseudo,
                20,
                &mut r,
            )
            .unwrap();
            assert_eq!(pseudo.len(), 20);
            for w in &pseudo {
                assert!(!w.is_empty());
                assert_eq!(w, &normalize_nfc(w));
                if layout != LayoutKind::EnQwerty {
                    let first = w.chars().next().unwrap();
                    assert!(
                        !matches!(first, 'ा' | 'ि' | 'ी' | 'ु' | 'ू' | 'े' | 'ै' | 'ो' | 'ौ' | '्' | 'ं'),
                        "invalid leading matra in pseudo-word '{w}'"
                    );
                }
            }
        }

        // 2. Bigram telemetry & BigramSniper targeting
        let mut stats = default_key_stats(LayoutKind::EnQwerty);
        apply_starting_level(&mut stats, StartingLevel::ExamSpeed);
        assert!(stats.iter().all(|s| s.unlocked));

        let mut bigrams = Vec::new();
        for _ in 0..8 {
            record_bigram_telemetry(&mut bigrams, LayoutKind::EnQwerty, "t", "h", Some(900.0), false, &settings);
        }
        let sniper = generate_adaptive_line_v2(
            LayoutKind::EnQwerty,
            &stats,
            &bigrams,
            &corpus,
            AdaptiveSubMode::BigramSniper,
            20,
            &mut r,
        )
        .unwrap();
        let th_hits = sniper.iter().filter(|w| w.contains("th")).count();
        assert!(th_hits >= 10, "expected >= 10 'th' words in BigramSniper, got {th_hits}");

        // 3. ExamRhythm introduces capitalization / punctuation / numbers when 15+ keys unlocked
        let rhythm = generate_adaptive_line_v2(
            LayoutKind::EnQwerty,
            &stats,
            &bigrams,
            &corpus,
            AdaptiveSubMode::ExamRhythm,
            24,
            &mut r,
        )
        .unwrap();
        assert!(rhythm.iter().any(|w| w.ends_with('.') || w.ends_with(',')));
        assert!(rhythm.iter().any(|w| w.chars().next().is_some_and(|c| c.is_ascii_uppercase())));

        // 4. Rolling EMA recovers from early errors without lifelong penalty
        let mut ema_stats = default_key_stats(LayoutKind::EnQwerty);
        for _ in 0..5 {
            record_key_telemetry_only(&mut ema_stats, "a", Some(400.0), false, &settings);
        }
        let after_errors = ema_stats[0].rolling_error_rate;
        assert!(after_errors > 0.5);
        for _ in 0..45 {
            record_key_telemetry_only(&mut ema_stats, "a", Some(280.0), true, &settings);
        }
        assert!(
            ema_stats[0].rolling_error_rate < 0.06,
            "expected rolling EMA to recover below 6%, got {}",
            ema_stats[0].rolling_error_rate
        );
        assert!(ema_stats[0].confidence_score >= 85.0);

        // 5. 7-day inactivity decay lowers confidence gently
        let before_decay = ema_stats[0].confidence_score;
        ema_stats[0].last_practiced_at = Some((chrono::Utc::now() - chrono::Duration::days(14)).to_rfc3339());
        recompute_scores(&mut ema_stats[0], &settings);
        assert!(ema_stats[0].confidence_score < before_decay - 10.0);
    }

    #[test]
    fn remington_multi_key_telemetry_tracks_both_matra_and_consonant() {
        let mut engine = SessionEngine::new().unwrap();
        engine
            .start_with_words(LayoutKind::HiRemingtonGail, vec!["कि".to_string()])
            .unwrap();

        engine.process_key(&key_evt("KeyF", false, false, 100.0)).unwrap();
        engine.process_key(&key_evt("KeyD", false, false, 250.0)).unwrap();

        let matra_hits = engine.key_stats().iter().find(|k| k.key_id == "ि").unwrap().hits;
        let ka_hits = engine.key_stats().iter().find(|k| k.key_id == "क").unwrap().hits;
        assert_eq!(matra_hits, 1, "expected short-i matra telemetry hit");
        assert_eq!(ka_hits, 1, "expected consonant क telemetry hit");
    }

    #[test]
    fn curriculum_lengths_stages_and_strict_gates() {
        use std::collections::HashMap;
        use crate::curriculum::{
            LessonLength, evaluate_lesson_gate, generate_lesson_by_id_with_length,
        };

        let corpus = Corpus::load_embedded().unwrap();
        let intro_q = generate_lesson_by_id_with_length(LayoutKind::EnQwerty, "u01-l01", &corpus, LessonLength::QuickRevision).unwrap();
        let intro_s = generate_lesson_by_id_with_length(LayoutKind::EnQwerty, "u01-l01", &corpus, LessonLength::Standard).unwrap();
        let intro_i = generate_lesson_by_id_with_length(LayoutKind::EnQwerty, "u01-l01", &corpus, LessonLength::Intensive).unwrap();
        assert!(intro_q.words.len() < intro_s.words.len());
        assert!(intro_s.words.len() < intro_i.words.len());
        assert_eq!(intro_s.words.len(), 40);
        assert!(intro_s.stage_markers.len() >= 3);

        let boss = generate_lesson_by_id_with_length(LayoutKind::EnQwerty, "u01-l25", &corpus, LessonLength::Standard).unwrap();
        assert_eq!(boss.kind, LessonKind::ReviewChallenge);
        assert_eq!(boss.words.len(), 90);
        assert!(boss.stage_markers.len() >= 4);

        // Strict focus-key failure blocks passing even when global WPM/Acc look great
        let mut focus = HashMap::new();
        focus.insert("j".to_string(), (3, 3)); // 50% < 88%
        let fail_focus = evaluate_lesson_gate(LessonKind::Words, 40.0, 96.0, 92.0, 1.0, 25.0, 92.0, &focus);
        assert!(!fail_focus.passed);
        assert_eq!(fail_focus.failed_focus_keys, vec!["j"]);
        assert!(fail_focus.stars_earned < 3);

        // Boss error cap > 6% blocks passing
        let fail_boss = evaluate_lesson_gate(LessonKind::ReviewChallenge, 40.0, 96.0, 92.0, 7.5, 25.0, 95.0, &HashMap::new());
        assert!(!fail_boss.passed);
        assert!(fail_boss.failed_reasons.iter().any(|r| r.code == "error_cap"));

        // Consistency gate keeps 4/5 stars honest
        let three_not_four = evaluate_lesson_gate(LessonKind::Words, 45.0, 99.0, 70.0, 0.5, 25.0, 92.0, &HashMap::new());
        assert!(three_not_four.passed);
        assert_eq!(three_not_four.stars_earned, 3);
    }

    #[test]
    fn real_vs_final_accuracy_tracks_backspace_correction() {
        let mut engine = SessionEngine::new().unwrap();
        engine
            .start_with_words(LayoutKind::EnQwerty, vec!["hi".to_string(), "ok".to_string()])
            .unwrap();
        engine.process_key(&key_evt("KeyH", false, false, 100.0)).unwrap();
        engine.process_key(&key_evt("KeyX", false, false, 200.0)).unwrap(); // raw miss
        engine.process_key(&key_evt("Backspace", false, false, 300.0)).unwrap();
        let d = engine.process_key(&key_evt("KeyI", false, false, 400.0)).unwrap();
        // Corrected 'x' -> 'i': final_accuracy should be 100%, real_accuracy ~66.7%
        assert!(d.metrics.real_accuracy < 90.0);
        assert!(d.metrics.final_accuracy >= 99.0);
    }

    #[test]
    fn cross_mode_learning_updates_radar_without_unlocking_adaptive_keys() {
        let mut engine = SessionEngine::new().unwrap();
        let mut s = engine.settings().clone();
        s.cross_mode_learning = true;
        engine.update_settings(s).unwrap();

        engine
            .start_exam_session(LayoutKind::EnQwerty, "aaa aaa aaa aaa aaa aaa aaa aaa aaa aaa".to_string(), 60, true)
            .unwrap();
        for i in 0..30 {
            engine.process_key(&key_evt("KeyA", false, false, 100.0 + i as f64 * 120.0)).unwrap();
            if (i + 1) % 3 == 0 {
                engine.process_key(&key_evt("Space", false, false, 160.0 + i as f64 * 120.0)).unwrap();
            }
        }
        let a_stat = engine.key_stats().iter().find(|k| k.key_id == "a").unwrap();
        assert!(a_stat.hits >= 20, "expected cross-mode telemetry hits on 'a'");
        // 'e' (index 7) MUST stay locked because Exam mode never unlocks Smart Adaptive keys
        assert!(!engine.key_stats()[7].unlocked);
    }

    #[test]
    fn mini_game_ime_pipeline_handles_remington_and_space_flush() {
        let mut engine = SessionEngine::new().unwrap();
        engine
            .start_jungle_lesson(LayoutKind::HiRemingtonGail, "u01-l10")
            .unwrap();

        let candidates = vec!["कि".to_string(), "कर".to_string()];
        // Press dangling `f` (`ि`), which locks onto "कि", then Space flushes pending_short_i!
        let r1 = engine
            .resolve_game_keystroke(&key_evt("KeyF", false, false, 100.0), candidates.clone())
            .unwrap();
        assert_eq!(r1.locked_word.as_deref(), Some("कि"));
        assert_eq!(r1.pending_ime_preview.as_deref(), Some("ि"));

        let r_space = engine
            .resolve_game_keystroke(&key_evt("Space", false, false, 150.0), candidates.clone())
            .unwrap();
        assert_eq!(r_space.locked_word, None);
        assert_eq!(r_space.pending_ime_preview, None);

        // Now complete "कि" cleanly via f + d (with CapsLock ON ignored by Hindi safeguard!)
        let r2 = engine
            .resolve_game_keystroke(&key_evt("KeyF", false, true, 250.0), candidates.clone())
            .unwrap();
        assert_eq!(r2.locked_word.as_deref(), Some("कि"));
        let r3 = engine
            .resolve_game_keystroke(&key_evt("KeyD", false, true, 350.0), candidates)
            .unwrap();
        assert!(r3.popped);
        assert_eq!(r3.locked_word.as_deref(), Some("कि"));
    }

    #[cfg(feature = "sqlite")]
    #[test]
    fn backup_bundle_preserves_lesson_progress_and_v1_compat() {
        let mut storage = SqliteStorage::open_in_memory().unwrap();
        storage
            .upsert_lesson_progress(&LessonProgressRecord {
                layout: LayoutKind::HiInscript,
                lesson_id: "u01-l01".to_string(),
                stars: 4,
                best_wpm: 28.5,
                best_accuracy: 96.0,
                completed: true,
                attempts: 2,
                updated_at: "2026-11-25T16:45:00Z".to_string(),
            })
            .unwrap();

        let bundle = storage.export_backup().unwrap();
        assert_eq!(bundle.lesson_progress.len(), 1);

        let mut fresh = SqliteStorage::open_in_memory().unwrap();
        fresh.import_backup(&bundle, true).unwrap();
        let restored = fresh.load_lesson_progress(LayoutKind::HiInscript).unwrap();
        assert_eq!(restored.len(), 1);
        assert_eq!(restored[0].stars, 4);
    }

    #[test]
    fn memory_storage_and_backup_json_roundtrip() {
        let mut engine = SessionEngine::with_storage(MemoryStorage::new()).unwrap();
        engine
            .start_jungle_lesson(LayoutKind::HiInscript, "u1-l1")
            .unwrap();
        let res = engine
            .complete_jungle_lesson(Some(32.0), Some(97.0), Some(1), Some(40))
            .unwrap();
        assert!(res.stars_earned >= 4);

        let json = engine.export_backup_json().unwrap();
        let restored_engine =
            SessionEngine::with_storage(MemoryStorage::from_backup_json(&json).unwrap()).unwrap();
        let roadmap = restored_engine
            .get_jungle_roadmap(LayoutKind::HiInscript)
            .unwrap();
        assert!(roadmap.total_earned_stars >= 4);
        assert_eq!(roadmap.completed_lessons, 1);
    }
}
