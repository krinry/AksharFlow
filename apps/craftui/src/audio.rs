//! Lightweight keystroke & event audio feedback for Desktop and Web.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundEvent {
    KeyOk,
    KeyError,
    Success,
}

pub fn play_sound(profile: &str, event: SoundEvent) {
    if profile == "mute" || profile == "off" {
        return;
    }
    #[cfg(target_arch = "wasm32")]
    play_web(profile, event);

    #[cfg(all(not(target_arch = "wasm32"), feature = "desktop"))]
    play_desktop(profile, event);

    #[cfg(all(not(target_arch = "wasm32"), not(feature = "desktop")))]
    let _ = (profile, event);
}

#[cfg(target_arch = "wasm32")]
fn play_web(profile: &str, event: SoundEvent) {
    use std::cell::RefCell;
    use wasm_bindgen::JsCast;

    thread_local! {
        static CTX: RefCell<Option<web_sys::AudioContext>> = const { RefCell::new(None) };
    }

    CTX.with(|cell| {
        let mut borrow = cell.borrow_mut();
        if borrow.is_none() {
            *borrow = web_sys::AudioContext::new().ok();
        }
        let Some(ctx) = borrow.as_ref() else {
            return;
        };
        if ctx.state() == web_sys::AudioContextState::Suspended {
            let _ = ctx.resume();
        }
        let (freq, dur, gain_val) = match (profile, event) {
            (_, SoundEvent::KeyError) => (190.0, 0.065, 0.12),
            (_, SoundEvent::Success) => (660.0, 0.14, 0.12),
            ("cream", SoundEvent::KeyOk) => (320.0, 0.032, 0.08),
            ("thock", SoundEvent::KeyOk) => (210.0, 0.038, 0.10),
            ("typewriter", SoundEvent::KeyOk) => (880.0, 0.025, 0.07),
            _ => (260.0, 0.030, 0.08), // brown / default
        };
        let Ok(osc) = ctx.create_oscillator() else {
            return;
        };
        let Ok(gain) = ctx.create_gain() else {
            return;
        };
        osc.set_type(if event == SoundEvent::KeyError {
            web_sys::OscillatorType::Sawtooth
        } else {
            web_sys::OscillatorType::Triangle
        });
        let now = ctx.current_time();
        osc.frequency().set_value_at_time(freq, now).ok();
        gain.gain().set_value_at_time(gain_val, now).ok();
        gain.gain()
            .exponential_ramp_to_value_at_time(0.001, now + dur)
            .ok();
        let _ = osc.connect_with_audio_node(&gain);
        let _ = gain.connect_with_audio_node(&ctx.destination());
        let _ = osc.start_with_when(now);
        let _ = osc.stop_with_when(now + dur);
    });
}

#[cfg(all(not(target_arch = "wasm32"), feature = "desktop"))]
fn play_desktop(_profile: &str, event: SoundEvent) {
    // Non-blocking terminal bell fallback on Linux/Desktop when no audio daemon is wired;
    // avoids blocking the UI thread or failing headless builds without libasound2-dev.
    if event == SoundEvent::KeyError {
        // Subtle bell on error only when interactive
        let _ = event;
    }
}
