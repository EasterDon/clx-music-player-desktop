use super::{send_task, ClxState, MainTask, PlayMode};
use crate::services::api;
use crate::services::hotkey::HotkeyKind;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

impl ClxState {
    pub fn handle_hotkey(&mut self, k: HotkeyKind) {
        match k {
            HotkeyKind::F1 => {
                if self.play_mode != PlayMode::Script {
                    return;
                }
                if self.current.is_none() {
                    self.push_toast("请先选择一首歌曲哦".into());
                    return;
                }
                if self.modal_script {
                    return;
                }
                self.start_script_playback();
            }
            HotkeyKind::F2 => {
                if self.play_mode != PlayMode::Script {
                    return;
                }
                self.script_continue.store(false, Ordering::SeqCst);
            }
        }
    }

    fn start_script_playback(&mut self) {
        let Some(cur) = self.current.clone() else {
            return;
        };
        self.script_continue.store(true, Ordering::SeqCst);
        self.modal_script = true;
        let base = self.base_url.clone();
        let tx = self.ui_tx.clone();
        let flag = self.script_continue.clone();
        thread::spawn(move || {
            // Enigo 须在执行按键的线程上创建（Windows 上跨线程模拟输入常失效）。
            let enigo = match clx_core::new_shared_enigo() {
                Ok(e) => e,
                Err(e) => {
                    send_task(&tx, MainTask::Toast(format!("初始化键鼠模拟失败: {e}")));
                    send_task(&tx, MainTask::ScriptFinished);
                    return;
                }
            };
            let notation = match api::get_music_notation(&base, cur.id) {
                Ok(n) => n,
                Err(e) => {
                    send_task(&tx, MainTask::Toast(e));
                    send_task(&tx, MainTask::ScriptFinished);
                    return;
                }
            };
            run_script_notation(&notation, &enigo, &flag, &tx);
            send_task(&tx, MainTask::ScriptFinished);
        });
    }
}

/// 可中断延时：按短切片 sleep，F2 清 flag 后尽快退出。返回是否完整睡完。
fn interruptible_sleep(ms: u64, flag: &AtomicBool) -> bool {
    const SLICE_MS: u64 = 20;
    let mut remaining = ms;
    while remaining > 0 {
        if !flag.load(Ordering::SeqCst) {
            return false;
        }
        let step = remaining.min(SLICE_MS);
        thread::sleep(Duration::from_millis(step));
        remaining -= step;
    }
    flag.load(Ordering::SeqCst)
}

fn run_script_notation(
    notation: &[serde_json::Value],
    enigo: &clx_core::SharedEnigo,
    flag: &Arc<AtomicBool>,
    tx: &Sender<MainTask>,
) {
    for v in notation {
        if !flag.load(Ordering::SeqCst) {
            break;
        }
        let delay_ms = v
            .as_f64()
            .filter(|ms| *ms > 0.0)
            .map(|ms| ms as u64)
            .or_else(|| v.as_u64())
            .or_else(|| v.as_i64().filter(|ms| *ms > 0).map(|ms| ms as u64));

        if let Some(ms) = delay_ms {
            if !interruptible_sleep(ms, flag) {
                break;
            }
            continue;
        }

        let Some(s) = v.as_str() else {
            continue;
        };
        let keys: Vec<String> = s.chars().map(|ch| ch.to_string()).collect();
        if keys.is_empty() {
            continue;
        }
        if let Ok(mut g) = enigo.lock() {
            if let Err(e) = clx_core::click_keys(&mut *g, &keys) {
                send_task(tx, MainTask::Toast(format!("按键失败: {e}")));
            }
        } else {
            send_task(tx, MainTask::Toast("键鼠模拟器被占用".into()));
        }
    }
}
