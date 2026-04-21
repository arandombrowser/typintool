// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use enigo::{Enigo, KeyboardControllable, Key};
use rand::Rng;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tauri::{
    CustomMenuItem, GlobalShortcutManager, Manager, State, SystemTray, SystemTrayEvent,
    SystemTrayMenu, SystemTrayMenuItem,
};

// Common digraphs that are typed faster (muscle memory)
const FAST_DIGRAPHS: &[&str] = &[
    "th", "he", "in", "er", "an", "re", "on", "at", "en", "nd",
    "ti", "es", "or", "te", "of", "ed", "is", "it", "al", "ar",
    "st", "to", "nt", "ng", "se", "ha", "as", "ou", "io", "le",
    "ve", "co", "me", "de", "hi", "ri", "ro", "ic", "ne", "ea",
    "ra", "ce", "li", "ch", "ll", "be", "ma", "si", "om", "ur",
];

// Common trigraphs typed as a unit
const FAST_TRIGRAPHS: &[&str] = &[
    "the", "and", "ing", "ion", "tio", "ent", "ati", "for", "her", "ter",
    "hat", "tha", "ere", "ate", "his", "con", "res", "ver", "all", "ons",
    "nce", "men", "ith", "ted", "ers", "pro", "thi", "wit", "are", "ess",
];

// Punctuation that causes longer pauses
const PAUSE_PUNCTUATION: &[char] = &['.', ',', '!', '?', ';', ':', '-', '\n'];

#[derive(Clone, Default)]
struct TypingState {
    is_typing: Arc<AtomicBool>,
    cancel_requested: Arc<AtomicBool>,
}

impl TypingState {
    fn begin_run(&self) -> bool {
        if self
            .is_typing
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            self.cancel_requested.store(false, Ordering::SeqCst);
            true
        } else {
            false
        }
    }

    fn request_cancel(&self) {
        self.cancel_requested.store(true, Ordering::SeqCst);
    }

    fn finish_run(&self) {
        self.cancel_requested.store(false, Ordering::SeqCst);
        self.is_typing.store(false, Ordering::SeqCst);
    }

    fn is_typing(&self) -> bool {
        self.is_typing.load(Ordering::SeqCst)
    }

    fn should_stop(&self) -> bool {
        self.cancel_requested.load(Ordering::SeqCst)
    }
}

/// Calculate delay for a character with human-like variations
fn get_char_delay(
    current_char: char,
    prev_char: Option<char>,
    next_char: Option<char>,
    base_speed: u64,
    rng: &mut impl Rng,
) -> u64 {
    let mut delay = base_speed;

    // Add base random jitter (±30%)
    let jitter = (base_speed as f64 * rng.gen_range(-0.3..0.3)) as u64;
    delay = delay.saturating_add_signed(jitter as i64);

    // Check for fast digraphs (previous + current)
    if let Some(prev) = prev_char {
        let digraph = format!("{}{}", prev, current_char);
        if FAST_DIGRAPHS.contains(&digraph.to_lowercase().as_str()) {
            // Fast digraphs: 40-60% faster
            delay = (delay as f64 * rng.gen_range(0.4..0.6)) as u64;
        }
    }

    // Check for fast trigraphs (look ahead)
    if let (Some(prev), Some(next)) = (prev_char, next_char) {
        let trigraph = format!("{}{}{}", prev, current_char, next);
        if FAST_TRIGRAPHS.contains(&trigraph.to_lowercase().as_str()) {
            // Fast trigraphs: even faster
            delay = (delay as f64 * rng.gen_range(0.3..0.5)) as u64;
        }
    }

    // Space after word - brief thinking pause
    if current_char == ' ' {
        delay += rng.gen_range(20..80);
    }

    // Punctuation causes thinking pause
    if PAUSE_PUNCTUATION.contains(&current_char) {
        delay += match current_char {
            '.' | '!' | '?' => rng.gen_range(200..500), // Sentence end
            ',' | ';' | ':' => rng.gen_range(100..250), // Clause break
            '\n' => rng.gen_range(150..350),           // New line
            _ => rng.gen_range(50..150),
        };
    }

    // Capital letters after lowercase might need shift (slight delay)
    if current_char.is_uppercase() && prev_char.map_or(false, |c| c.is_lowercase()) {
        delay += rng.gen_range(30..80);
    }

    // Ensure minimum delay
    delay.max(10)
}

/// Simulate human-like burst typing (occasionally type several chars quickly)
fn should_burst(rng: &mut impl Rng, consecutive_fast: usize) -> bool {
    // After 2-5 fast characters, might have a burst
    if consecutive_fast >= 2 && consecutive_fast <= 5 {
        rng.gen_bool(0.15) // 15% chance of burst
    } else {
        false
    }
}

fn sleep_with_cancel(duration: Duration, state: &TypingState) -> bool {
    let mut remaining = duration;
    let step = Duration::from_millis(10);

    while remaining > Duration::ZERO {
        if state.should_stop() {
            return true;
        }

        let current_sleep = remaining.min(step);
        thread::sleep(current_sleep);
        remaining = remaining.saturating_sub(current_sleep);
    }

    state.should_stop()
}

#[tauri::command]
async fn start_typing(
    text: String,
    speed: u64,
    error_rate: f64,
    human_like: bool,
    state: State<'_, TypingState>,
) -> Result<String, String> {
    let typing_state = state.inner().clone();

    if !typing_state.begin_run() {
        return Err("Typing is already in progress".to_string());
    }

    let mut enigo = Enigo::new();
    let mut rng = rand::thread_rng();

    // Give user 3 seconds to switch to the target window
    if sleep_with_cancel(Duration::from_secs(3), &typing_state) {
        typing_state.finish_run();
        return Ok("canceled".to_string());
    }

    let chars: Vec<char> = text.chars().collect();
    let mut consecutive_fast = 0;

    for (i, c) in chars.iter().enumerate() {
        if typing_state.should_stop() {
            typing_state.finish_run();
            return Ok("canceled".to_string());
        }

        // Simulate typing error
        if rng.gen_bool(error_rate / 100.0) {
            let random_char = rng.gen_range(97..122) as u8 as char; // Random letter
            enigo.key_click(Key::Layout(random_char));

            // Pause after making an error (human-like hesitation)
            if sleep_with_cancel(Duration::from_millis(rng.gen_range(150..300)), &typing_state) {
                typing_state.finish_run();
                return Ok("canceled".to_string());
            }
            enigo.key_click(Key::Backspace);
            if sleep_with_cancel(Duration::from_millis(rng.gen_range(100..200)), &typing_state) {
                typing_state.finish_run();
                return Ok("canceled".to_string());
            }
        }

        // Type the character
        enigo.key_sequence(&c.to_string());

        // Calculate delay
        let delay = if human_like {
            let prev_char = if i > 0 { Some(chars[i - 1]) } else { None };
            let next_char = if i < chars.len() - 1 { Some(chars[i + 1]) } else { None };

            let calculated_delay = get_char_delay(*c, prev_char, next_char, speed, &mut rng);

            // Check for burst typing
            if should_burst(&mut rng, consecutive_fast) {
                consecutive_fast = 0;
                // Burst: very fast typing for a moment
                (calculated_delay as f64 * 0.3) as u64
            } else {
                if calculated_delay < speed / 2 {
                    consecutive_fast += 1;
                } else {
                    consecutive_fast = 0;
                }
                calculated_delay
            }
        } else {
            // Simple mode: base speed + small random jitter
            let jitter = rng.gen_range(0..speed / 2);
            speed + jitter
        };

        if sleep_with_cancel(Duration::from_millis(delay), &typing_state) {
            typing_state.finish_run();
            return Ok("canceled".to_string());
        }
    }

    typing_state.finish_run();
    Ok("completed".to_string())
}

#[tauri::command]
fn stop_typing(state: State<'_, TypingState>) -> bool {
    let typing_state = state.inner().clone();
    let was_typing = typing_state.is_typing();
    typing_state.request_cancel();
    was_typing
}

fn main() {
    // Create the system tray menu
    let tray_menu = SystemTrayMenu::new()
        .add_item(CustomMenuItem::new("show".to_string(), "显示窗口"))
        .add_item(CustomMenuItem::new("hide".to_string(), "隐藏窗口"))
        .add_native_item(SystemTrayMenuItem::Separator)
        .add_item(CustomMenuItem::new("quit".to_string(), "退出"));

    // Create the system tray
    let system_tray = SystemTray::new().with_menu(tray_menu);

    tauri::Builder::default()
        .manage(TypingState::default())
        .setup(|app| {
            let typing_state = app.state::<TypingState>().inner().clone();
            let mut shortcuts = app.global_shortcut_manager();
            shortcuts.register("Esc", move || {
                typing_state.request_cancel();
            })?;
            Ok(())
        })
        .system_tray(system_tray)
        .on_system_tray_event(|app, event| match event {
            SystemTrayEvent::LeftClick {
                position: _,
                size: _,
                ..
            } => {
                let window = app.get_window("main").unwrap();
                if window.is_visible().unwrap() {
                    window.hide().unwrap();
                } else {
                    window.show().unwrap();
                    window.set_focus().unwrap();
                }
            }
            SystemTrayEvent::MenuItemClick { id, .. } => match id.as_str() {
                "show" => {
                    let window = app.get_window("main").unwrap();
                    window.show().unwrap();
                    window.set_focus().unwrap();
                }
                "hide" => {
                    let window = app.get_window("main").unwrap();
                    window.hide().unwrap();
                }
                "quit" => {
                    std::process::exit(0);
                }
                _ => {}
            },
            _ => {}
        })
        .on_window_event(|event| match event.event() {
            tauri::WindowEvent::CloseRequested { api, .. } => {
                event.window().state::<TypingState>().request_cancel();
                api.prevent_close();
                event.window().hide().unwrap();
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![start_typing, stop_typing])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn begin_run_marks_typing_as_active() {
        let state = TypingState::default();

        assert!(!state.is_typing());
        assert!(!state.should_stop());

        state.begin_run();

        assert!(state.is_typing());
        assert!(!state.should_stop());
    }

    #[test]
    fn cancel_request_sets_stop_flag() {
        let state = TypingState::default();
        state.begin_run();

        state.request_cancel();

        assert!(state.is_typing());
        assert!(state.should_stop());
    }

    #[test]
    fn finish_run_clears_typing_and_cancel_flags() {
        let state = TypingState::default();
        state.begin_run();
        state.request_cancel();

        state.finish_run();

        assert!(!state.is_typing());
        assert!(!state.should_stop());
    }

    #[test]
    fn cancelable_sleep_returns_early_after_cancel() {
        let state = TypingState::default();
        state.begin_run();

        let cancel_state = state.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(25));
            cancel_state.request_cancel();
        });

        let started = Instant::now();
        let was_canceled = sleep_with_cancel(Duration::from_millis(250), &state);
        let elapsed = started.elapsed();

        assert!(was_canceled);
        assert!(elapsed < Duration::from_millis(150));
    }
}
