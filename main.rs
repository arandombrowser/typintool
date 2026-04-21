use enigo::{Enigo, KeyboardControllable, Key};
use rand::Rng;
use std::thread;
use std::time::Duration;

#[tauri::command]
async fn start_typing(text: String, speed: u64, error_rate: f64) {
    let mut enigo = Enigo::new();
    let mut rng = rand::thread_rng();

    // 给用户 3 秒钟切换到 Google Doc 窗口
    thread::sleep(Duration::from_secs(3));

    for c in text.chars() {
        // 模拟输错逻辑
        if rng.gen_bool(error_rate / 100.0) {
            let random_char = rng.gen_range(97..122) as u8 as char; // 随机按一个字母
            enigo.key_click(Key::Layout(random_char));

            // 发现输错后的停顿感
            thread::sleep(Duration::from_millis(rng.gen_range(150..300)));
            enigo.key_click(Key::Backspace);
            thread::sleep(Duration::from_millis(rng.gen_range(100..200)));
        }

        // 正常输入
        enigo.key_sequence(&c.to_string());

        // 基础延迟 + 随机偏差 (让速度看起来自然)
        let jitter = rng.gen_range(0..speed / 2);
        thread::sleep(Duration::from_millis(speed + jitter));
    }
}