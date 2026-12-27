pub mod app;
pub mod audio;
pub mod fonts;
pub mod state;
pub mod widgets;

pub use app::mount_aksharflow_app;
pub use state::{AppCore, StudioTab};

#[cfg(target_arch = "wasm32")]
use std::rc::Rc;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
const STORAGE_KEY: &str = "aksharflow_backup_v1";

#[cfg(target_arch = "wasm32")]
fn web_local_storage() -> Option<web_sys::Storage> {
    web_sys::window().and_then(|w| w.local_storage().ok().flatten())
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub fn start_web() -> Result<(), JsValue> {
    use aksharflow_core::session::SessionEngine;
    use aksharflow_core::storage::MemoryStorage;
    use craftui_platform_web::{WebBridgeConfig, start_web_app};

    start_web_app(
        WebBridgeConfig {
            canvas_id: "craftui-canvas".to_string(),
            sync_url_hash: true,
            ..Default::default()
        },
        move |cx, tree, _textures, _dispatcher| {
            let storage = web_local_storage()
                .and_then(|s| s.get_item(STORAGE_KEY).ok().flatten())
                .and_then(|raw| MemoryStorage::from_backup_json(&raw).ok())
                .unwrap_or_else(MemoryStorage::new);

            let engine = SessionEngine::with_storage(storage)
                .expect("failed initializing AksharFlow core engine");
            let (root, core) = mount_aksharflow_app(cx, tree, engine);

            core.borrow_mut().persist_hook = Some(Rc::new(|json| {
                if let Some(st) = web_local_storage() {
                    let _ = st.set_item(STORAGE_KEY, json);
                }
            }));

            core.borrow_mut().export_hook = Some(Rc::new(|json| {
                if let Some(st) = web_local_storage() {
                    let _ = st.set_item(STORAGE_KEY, json);
                }
                if let Some(win) = web_sys::window()
                    && let Some(doc) = win.document()
                {
                    let arr = js_sys::Array::of1(&JsValue::from_str(json));
                    if let Ok(blob) = web_sys::Blob::new_with_str_sequence(&arr)
                        && let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob)
                        && let Ok(el) = doc.create_element("a")
                    {
                        let _ = el.set_attribute("href", &url);
                        let _ = el.set_attribute("download", "aksharflow-backup.json");
                        if let Ok(a) = el.dyn_into::<web_sys::HtmlElement>() {
                            a.click();
                        }
                        let _ = web_sys::Url::revoke_object_url(&url);
                    }
                }
                Ok("aksharflow-backup.json".to_string())
            }));

            root
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use aksharflow_core::keymap::LayoutKind;
    use aksharflow_core::session::{PracticeMode, SessionEngine};
    use aksharflow_core::storage::MemoryStorage;
    use craftui::prelude::*;
    use craftui::reactive::{reset_runtime, tick_timers_at};
    use craftui::widgets::ToastSeverity;

    fn save_ppm(name: &str, rgba: &[u8], width: usize, height: usize) {
        use std::io::Write;
        if let Ok(mut f) = std::fs::File::create(format!("/tmp/akshar_{name}.ppm")) {
            let _ = write!(f, "P6\n{width} {height}\n255\n");
            let mut rgb = Vec::with_capacity(width * height * 3);
            for chunk in rgba.chunks_exact(4) {
                rgb.push(chunk[0]);
                rgb.push(chunk[1]);
                rgb.push(chunk[2]);
            }
            let _ = f.write_all(&rgb);
        }
    }

    #[test]
    fn craftui_mount_renders_devanagari_and_drives_all_four_modes() {
        reset_runtime();
        let cx = Scope::root();
        let mut tree = WidgetTree::new(cx);
        let textures = TextureRegistry::new();
        let engine = SessionEngine::with_storage(MemoryStorage::new()).unwrap();
        let (root, core) = mount_aksharflow_app(cx, &mut tree, engine);
        tree.set_root(root);

        let metrics = WindowMetrics {
            logical_size: Size::new(1240.0, 820.0),
            ..Default::default()
        };
        tree.layout(metrics);

        // No 16ms background timer churn while idle in Adaptive mode
        assert_eq!(tick_timers_at(10_000), 0);

        // Verify initial Adaptive scene paints VirtualKeyboard & FingerGuide at non-zero finite bounds
        let mut init_scene = PaintScene::new();
        tree.paint(&mut init_scene);
        let adaptive_rgba = render_scene_to_rgba(
            BackendKind::VelloCpu,
            &init_scene,
            1240,
            820,
            1.0,
            tree.theme().background,
            &textures,
            &mut tree.text_engine,
        );
        save_ppm("adaptive", &adaptive_rgba, 1240, 820);
        assert!(init_scene.commands.iter().any(|cmd| matches!(
            cmd,
            PaintCommand::DrawText { text, origin, .. }
                if (text == "Heatmap: ON" || text == "Heatmap: OFF")
                    && origin.x.is_finite()
                    && origin.x > 400.0
        )));
        assert!(init_scene.commands.iter().any(|cmd| matches!(
            cmd,
            PaintCommand::DrawText { text, origin, .. }
                if text == "Finger Guide" && origin.x.is_finite() && origin.x > 700.0
        )));

        // Switch to Hindi Remington GAIL layout & type with CapsLock ON (safeguard ignores CapsLock)
        core.borrow_mut().select_layout(2);
        tree.layout(metrics);
        assert_eq!(core.borrow().layout, LayoutKind::HiRemingtonGail);
        let first_expected_code = core.borrow().next_key_hint.as_ref().unwrap().code.clone();
        let kc = KeyCode::from_dom_code(&first_expected_code).unwrap();
        assert!(tree.handle_event(&UiEvent::Key(KeyEvent {
            code: kc,
            text: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers {
                caps_lock: true,
                ..Default::default()
            },
        })));
        assert!(core.borrow().metrics.keystrokes >= 1);

        // Switch to Jungle Journey, start Unit 1 Lesson 10 (Balloon Pop Mini-Game), tick frames
        core.borrow_mut().select_tab(StudioTab::Jungle as usize);
        tree.layout(metrics);
        assert_eq!(core.borrow().roadmap.as_ref().unwrap().total_lessons, 800);
        let mut jungle_scene = PaintScene::new();
        tree.paint(&mut jungle_scene);
        let jungle_rgba = render_scene_to_rgba(
            BackendKind::VelloCpu,
            &jungle_scene,
            1240,
            820,
            1.0,
            tree.theme().background,
            &textures,
            &mut tree.text_engine,
        );
        save_ppm("jungle", &jungle_rgba, 1240, 820);

        core.borrow_mut().start_jungle_lesson("u1-l10");
        tree.layout(metrics);
        assert_eq!(core.borrow().mode, PracticeMode::MiniGame);
        core.borrow_mut().tick_game_frame(2200.0);
        assert!(!core.borrow().balloon.balloons.is_empty());
        let mut game_scene = PaintScene::new();
        tree.paint(&mut game_scene);
        let game_rgba = render_scene_to_rgba(
            BackendKind::VelloCpu,
            &game_scene,
            1240,
            820,
            1.0,
            tree.theme().background,
            &textures,
            &mut tree.text_engine,
        );
        save_ppm("game", &game_rgba, 1240, 820);

        // Switch to Exam Mode & Analytics, then CPU-render full scene cleanly
        core.borrow_mut().select_tab(StudioTab::Exam as usize);
        tree.layout(metrics);
        assert_eq!(core.borrow().mode, PracticeMode::Exam);
        let mut exam_scene = PaintScene::new();
        tree.paint(&mut exam_scene);
        let exam_rgba = render_scene_to_rgba(
            BackendKind::VelloCpu,
            &exam_scene,
            1240,
            820,
            1.0,
            tree.theme().background,
            &textures,
            &mut tree.text_engine,
        );
        save_ppm("exam", &exam_rgba, 1240, 820);

        core.borrow_mut().select_tab(StudioTab::Analytics as usize);
        tree.layout(metrics);

        let mut scene = PaintScene::new();
        tree.paint(&mut scene);
        let rgba = render_scene_to_rgba(
            BackendKind::VelloCpu,
            &scene,
            1240,
            820,
            1.0,
            tree.theme().background,
            &textures,
            &mut tree.text_engine,
        );
        save_ppm("analytics", &rgba, 1240, 820);
        assert_eq!(rgba.len(), 1240 * 820 * 4);
        assert!(rgba.iter().any(|&b| b > 200));

        // Light mode rendering check
        core.borrow_mut().select_tab(StudioTab::Adaptive as usize);
        core.borrow_mut().toggle_theme();
        tree.layout(metrics);
        let mut light_scene = PaintScene::new();
        tree.paint(&mut light_scene);
        let light_rgba = render_scene_to_rgba(
            BackendKind::VelloCpu,
            &light_scene,
            1240,
            820,
            1.0,
            tree.theme().background,
            &textures,
            &mut tree.text_engine,
        );
        save_ppm("adaptive_light", &light_rgba, 1240, 820);
    }

    #[test]
    fn autofocus_tab_enter_and_virtual_keyboard_click_drive_session() {
        reset_runtime();
        let cx = Scope::root();
        let mut tree = WidgetTree::new(cx);
        let engine = SessionEngine::with_storage(MemoryStorage::new()).unwrap();
        let (root, core) = mount_aksharflow_app(cx, &mut tree, engine);
        tree.set_root(root);

        let metrics = WindowMetrics {
            logical_size: Size::new(1240.0, 820.0),
            ..Default::default()
        };
        tree.layout(metrics);

        // Navigate to Jungle Map (which hides TypingStageWidget), then open Unit 1 Lesson 1.
        core.borrow_mut().select_tab(StudioTab::Jungle as usize);
        tree.layout(metrics);
        core.borrow_mut().start_jungle_lesson("u1-l1");
        tree.layout(metrics);
        assert_eq!(core.borrow().mode, PracticeMode::Jungle);

        // First keystroke immediately works via autofocus() without needing a canvas click.
        let first_code = core.borrow().next_key_hint.as_ref().unwrap().code.clone();
        let kc = KeyCode::from_dom_code(&first_code).unwrap();
        assert!(tree.handle_event(&UiEvent::Key(KeyEvent {
            code: kc,
            text: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::default(),
        })));
        assert!(core.borrow().metrics.keystrokes >= 1);

        // Tab followed by Enter restarts the lesson cleanly.
        assert!(tree.handle_event(&UiEvent::Key(KeyEvent {
            code: KeyCode::Tab,
            text: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::default(),
        })));
        assert!(tree.handle_event(&UiEvent::Key(KeyEvent {
            code: KeyCode::Enter,
            text: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::default(),
        })));
        assert_eq!(core.borrow().metrics.keystrokes, 0);
        assert_eq!(core.borrow().grapheme_index, 0);

        // Tapping a virtual keyboard keycap dispatches cleanly into the active session.
        let next_code = core.borrow().next_key_hint.as_ref().unwrap().code.clone();
        core.borrow_mut().press_virtual_key(&next_code);
        assert!(core.borrow().metrics.keystrokes >= 1);
    }

    #[test]
    fn typing_stage_prompt_never_shadows_an_active_session() {
        reset_runtime();
        let cx = Scope::root();
        let mut tree = WidgetTree::new(cx);
        let engine = SessionEngine::with_storage(MemoryStorage::new()).unwrap();
        let (root, core) = mount_aksharflow_app(cx, &mut tree, engine);
        tree.set_root(root);
        let metrics = WindowMetrics {
            logical_size: Size::new(1240.0, 820.0),
            ..Default::default()
        };
        tree.layout(metrics);

        let stage = tree
            .nodes
            .iter()
            .find(|(_, n)| n.debug_name == "TypingStageWidget")
            .map(|(id, _)| id)
            .expect("TypingStageWidget node");

        let prompt_painted = |tree: &mut WidgetTree| -> bool {
            let mut scene = PaintScene::new();
            tree.paint(&mut scene);
            scene.commands.iter().any(|cmd| matches!(
                cmd,
                PaintCommand::DrawText { text, .. }
                    if text.contains("start typing") || text.contains("क्लिक")
            ))
        };

        let click = |tree: &mut WidgetTree, at: Point, ts: u64| {
            for phase in [PointerPhase::Down, PointerPhase::Up] {
                tree.handle_event(&UiEvent::Pointer(PointerEvent {
                    id: PointerId(1),
                    phase,
                    position: at,
                    button: Some(PointerButton::Primary),
                    modifiers: Modifiers::default(),
                    is_touch: false,
                    timestamp_ms: ts,
                }));
            }
            tree.layout(metrics);
        };

        let press_key = |tree: &mut WidgetTree, code: KeyCode| {
            tree.handle_event(&UiEvent::Key(KeyEvent {
                code,
                text: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::default(),
            }));
            tree.layout(metrics);
        };

        // Clicking acquires focus without focus-visible, which used to keep the prompt painted
        // over the live text layer.
        let stage_center = tree.node_visual_rect(stage).center();
        click(&mut tree, stage_center, 10);
        assert!(
            !prompt_painted(&mut tree),
            "clicking the stage must dismiss the click-to-begin prompt"
        );

        let first_code = core.borrow().next_key_hint.as_ref().unwrap().code.clone();
        press_key(&mut tree, KeyCode::from_dom_code(&first_code).unwrap());
        assert!(core.borrow().metrics.keystrokes >= 1);
        assert!(
            !prompt_painted(&mut tree),
            "prompt must stay hidden while the session is being typed"
        );

        // Stealing focus with a chrome control mid-session must not bring the prompt back.
        let chrome = tree
            .nodes
            .iter()
            .find(|(_, n)| n.debug_name == "Select")
            .map(|(id, _)| id)
            .expect("layout Select node");
        let chrome_center = tree.node_visual_rect(chrome).center();
        click(&mut tree, chrome_center, 20);
        assert!(
            !prompt_painted(&mut tree),
            "prompt must not reappear after focus leaves the stage"
        );

        // Close the Select dropdown and return focus to stage, then Tab + Enter restarts the session.
        press_key(&mut tree, KeyCode::Escape);
        tree.set_focus(Some(stage), true);
        press_key(&mut tree, KeyCode::Tab);
        press_key(&mut tree, KeyCode::Enter);
        assert_eq!(core.borrow().grapheme_index, 0);
        assert!(
            !prompt_painted(&mut tree),
            "prompt must not reappear on a restarted session"
        );
    }

    #[test]
    fn on_screen_keyboard_progress_alone_hides_stage_prompt() {
        reset_runtime();
        let cx = Scope::root();
        let mut tree = WidgetTree::new(cx);
        let engine = SessionEngine::with_storage(MemoryStorage::new()).unwrap();
        let (root, core) = mount_aksharflow_app(cx, &mut tree, engine);
        tree.set_root(root);
        let metrics = WindowMetrics {
            logical_size: Size::new(1240.0, 820.0),
            ..Default::default()
        };
        tree.layout(metrics);

        let prompt_painted = |tree: &mut WidgetTree| -> bool {
            let mut scene = PaintScene::new();
            tree.paint(&mut scene);
            scene.commands.iter().any(|cmd| matches!(
                cmd,
                PaintCommand::DrawText { text, .. }
                    if text.contains("start typing") || text.contains("क्लिक")
            ))
        };

        // Untouched stage without focus-visible shows the affordance.
        tree.set_focus(None, false);
        tree.layout(metrics);
        assert!(
            prompt_painted(&mut tree),
            "prompt is expected while the stage is untouched and untyped"
        );

        // Tapping a keycap progresses the session without any hardware key or stage click.
        let vk_code = core.borrow().next_key_hint.as_ref().unwrap().code.clone();
        core.borrow_mut().press_virtual_key(&vk_code);
        tree.layout(metrics);
        assert!(core.borrow().metrics.keystrokes >= 1);
        assert!(
            !prompt_painted(&mut tree),
            "virtual keyboard input must hide the prompt too"
        );
    }

    #[test]
    fn jungle_lesson_completion_opens_modal_and_persists_backup_json() {
        use std::cell::RefCell;
        use std::rc::Rc;

        reset_runtime();
        let cx = Scope::root();
        let mut tree = WidgetTree::new(cx);
        let engine = SessionEngine::with_storage(MemoryStorage::new()).unwrap();
        let (root, core) = mount_aksharflow_app(cx, &mut tree, engine);
        tree.set_root(root);
        tree.layout(WindowMetrics::default());

        let persisted = Rc::new(RefCell::new(None::<String>));
        let slot = Rc::clone(&persisted);
        core.borrow_mut().persist_hook = Some(Rc::new(move |json| {
            *slot.borrow_mut() = Some(json.to_string());
        }));

        core.borrow_mut().select_layout(0);
        core.borrow_mut().start_jungle_lesson("u1-l1");
        core.borrow_mut()
            .complete_active_jungle_lesson(Some((38.0, 96.0, 1, 50)));

        let c = core.borrow();
        assert!(c.modals.lesson_modal_open.get());
        let done = c.lesson_completion.as_ref().unwrap();
        assert!(done.stars_earned >= 3);
        let backup_json = persisted.borrow().clone().expect("persist_hook must fire");
        assert!(backup_json.contains("u01-l01"));
        drop(c);

        // Also check ToastHost queue push/dismiss works cleanly
        core.borrow_mut()
            .push_toast("Unlock", "Key J unlocked", ToastSeverity::Success);
        assert_eq!(core.borrow().modals.toasts.get().len(), 1);
        let tid = core.borrow().modals.toasts.get()[0].id as i32;
        core.borrow_mut().dismiss_toast(tid);
        assert!(core.borrow().modals.toasts.get().is_empty());

        // Verify the persisted JSON round-trips cleanly back into MemoryStorage.
        let restored = MemoryStorage::from_backup_json(&backup_json).unwrap();
        let restored_engine = SessionEngine::with_storage(restored).unwrap();
        let roadmap = restored_engine
            .get_jungle_roadmap(LayoutKind::EnQwerty)
            .unwrap();
        let first_lesson = &roadmap.units[0].lessons[0];
        assert_eq!(first_lesson.id, "u01-l01");
        assert!(first_lesson.stars >= 3);
    }
}
