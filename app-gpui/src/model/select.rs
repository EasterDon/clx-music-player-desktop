use super::{send_task, ClxState, MainTask};
use crate::services::api::{self, MusicItem};
use crate::services::audio::UiToAudio;
use crate::services::music_cache;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

impl ClxState {
    pub fn select_music(&mut self, item: MusicItem) {
        if self.current.as_ref().map(|c| c.id) == Some(item.id) {
            return;
        }
        // 切换曲目时彻底停止旧声音并清空音频线程状态，
        // 防止旧曲在加载新曲期间被 Resume 重新播放而叠加。
        let _ = self.audio.to_audio.send(UiToAudio::Stop);
        self.is_playing = false;
        self.current_index = self.music_list.iter().position(|m| m.id == item.id);
        self.current = Some(item.clone());
        self.lyrics = Arc::new(Vec::new());
        self.current_lyric_index = None;
        self.current_time = 0.0;
        self.duration = 0.0;
        self.load_bytes = 0;
        self.load_total_bytes = None;
        self.pending_seek_time = None;
        self.pending_seek_at = None;
        let load_gen = self.load_generation.fetch_add(1, Ordering::SeqCst) + 1;
        let base = self.base_url.clone();
        let id = item.id;
        let tx = self.ui_tx.clone();
        let gen_check = self.load_generation.clone();
        thread::spawn(move || {
            let tx_l = tx.clone();
            let base_l = base.clone();
            let gen_lyrics = gen_check.clone();
            thread::spawn(move || {
                if gen_lyrics.load(Ordering::SeqCst) != load_gen {
                    return;
                }
                let lyrics = api::get_music_lyrics(&base_l, id);
                if gen_lyrics.load(Ordering::SeqCst) != load_gen {
                    return;
                }
                send_task(
                    &tx_l,
                    MainTask::Lyrics {
                        music_id: id,
                        text: lyrics,
                    },
                );
            });

            let mp3_url = format!("{}/music/{id}/music.mp3", base.trim_end_matches('/'));
            const PREFIX_BYTES: usize = 512 * 1024;

            let still_current = || gen_check.load(Ordering::SeqCst) == load_gen;

            if !still_current() {
                return;
            }
            let _ = music_cache::ensure_cache_dir();
            let cache_path = music_cache::mp3_path(id);

            let head_total = api::head_content_length(&mp3_url).ok().flatten();

            if still_current()
                && head_total.is_some_and(|t| music_cache::is_complete_file(&cache_path, t))
            {
                let duration_secs = music_cache::probe_duration_from_file(&cache_path)
                    .filter(|d| *d > 0.0)
                    .unwrap_or(0.0);
                if duration_secs > 0.0 {
                    send_task(
                        &tx,
                        MainTask::DurationHint {
                            music_id: id,
                            duration_secs,
                        },
                    );
                }
                if still_current() {
                    if let Some(total) = head_total.filter(|t| *t > 0) {
                        send_task(
                            &tx,
                            MainTask::LoadProgress {
                                music_id: id,
                                bytes_loaded: total,
                                total_bytes: Some(total),
                            },
                        );
                    }
                    send_task(
                        &tx,
                        MainTask::StreamReady {
                            music_id: id,
                            path: cache_path,
                            duration_secs,
                        },
                    );
                }
                return;
            }

            let prefix = match api::write_mp3_prefix_to_file(&mp3_url, &cache_path, PREFIX_BYTES) {
                Ok(p) => p,
                Err(e) => {
                    if still_current() {
                        send_task(&tx, MainTask::Toast(format!("加载音频: {e}")));
                    }
                    return;
                }
            };

            if !still_current() {
                let _ = std::fs::remove_file(&cache_path);
                return;
            }

            let total = prefix.total_bytes.or(head_total);
            if let Some(secs) = prefix.duration_secs.filter(|d| *d > 0.0) {
                send_task(
                    &tx,
                    MainTask::DurationHint {
                        music_id: id,
                        duration_secs: secs,
                    },
                );
            }

            let duration_secs = prefix.duration_secs.unwrap_or(0.0);
            send_task(
                &tx,
                MainTask::LoadProgress {
                    music_id: id,
                    bytes_loaded: prefix.bytes_written,
                    total_bytes: total,
                },
            );
            send_task(
                &tx,
                MainTask::StreamReady {
                    music_id: id,
                    path: cache_path.clone(),
                    duration_secs,
                },
            );

            if still_current() {
                let mut last_report_bytes = prefix.bytes_written;
                let mut last_report_at = Instant::now();
                let mut report = |loaded: u64| {
                    if !still_current() {
                        return;
                    }
                    let done = total.is_some_and(|t| loaded >= t);
                    let delta = loaded.saturating_sub(last_report_bytes);
                    let due = delta >= 256 * 1024
                        || last_report_at.elapsed() >= Duration::from_millis(250)
                        || done;
                    if !due {
                        return;
                    }
                    last_report_bytes = loaded;
                    last_report_at = Instant::now();
                    send_task(
                        &tx,
                        MainTask::LoadProgress {
                            music_id: id,
                            bytes_loaded: loaded,
                            total_bytes: total,
                        },
                    );
                };
                if let Err(e) = api::append_mp3_remainder(
                    &mp3_url,
                    &cache_path,
                    prefix.bytes_written,
                    total,
                    Some(&mut report),
                ) {
                    if still_current() {
                        send_task(&tx, MainTask::Toast(format!("补全音频: {e}")));
                    }
                } else if still_current() {
                    if let Some(t) = total.filter(|t| *t > 0) {
                        send_task(
                            &tx,
                            MainTask::LoadProgress {
                                music_id: id,
                                bytes_loaded: t,
                                total_bytes: Some(t),
                            },
                        );
                    }
                }
            }
        });
    }
}
