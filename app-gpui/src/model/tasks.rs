use super::{ClxState, MainTask, UiRefresh};
use crate::lyrics;
use crate::services::audio::{AudioToUi, UiToAudio};
use gpui_kit::{Image, ImageFormat};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::Ordering;
use std::sync::Arc;

impl ClxState {
    pub fn apply_main_task(&mut self, task: MainTask) -> UiRefresh {
        match task {
            MainTask::MusicListReplace {
                filter_gen,
                query,
                result,
            } => {
                if filter_gen != self.filter_gen {
                    return UiRefresh::None;
                }
                self.list_loading = false;
                self.list_loading_more = false;
                match result {
                    Ok(page) => {
                        self.filter = query;
                        self.music_list = page.items;
                        self.list_page = page.page;
                        let _ = page.page_size;
                        self.list_total = page.total;
                        self.current_index = self
                            .current
                            .as_ref()
                            .and_then(|c| self.music_list.iter().position(|m| m.id == c.id));
                        self.rebuild_filtered_display();
                        self.music_covers = Arc::new(HashMap::new());
                        self.music_cover_failed = Arc::new(Default::default());
                        self.music_cover_inflight.clear();
                        let preload: Vec<i64> =
                            self.music_list.iter().take(40).map(|m| m.id).collect();
                        self.enqueue_music_cover_fetches(preload);
                        UiRefresh::Full
                    }
                    Err(e) => {
                        self.push_toast(e);
                        UiRefresh::Full
                    }
                }
            }
            MainTask::MusicListAppend {
                page,
                query,
                result,
            } => {
                self.list_loading_more = false;
                if query.trim() != self.filter.trim() {
                    return UiRefresh::None;
                }
                match result {
                    Ok(page_data) => {
                        if page_data.page != page {
                            return UiRefresh::None;
                        }
                        let mut seen: HashSet<i64> =
                            self.music_list.iter().map(|m| m.id).collect();
                        for item in page_data.items {
                            if seen.insert(item.id) {
                                self.music_list.push(item);
                            }
                        }
                        self.list_page = page_data.page;
                        self.list_total = page_data.total;
                        self.current_index = self
                            .current
                            .as_ref()
                            .and_then(|c| self.music_list.iter().position(|m| m.id == c.id));
                        self.rebuild_filtered_display();
                        let preload: Vec<i64> = self
                            .music_list
                            .iter()
                            .rev()
                            .take(24)
                            .map(|m| m.id)
                            .collect();
                        self.enqueue_music_cover_fetches(preload);
                        UiRefresh::Full
                    }
                    Err(e) => {
                        self.push_toast(e);
                        UiRefresh::Full
                    }
                }
            }
            MainTask::MusicCover { id, bytes } => {
                self.music_cover_inflight.remove(&id);
                match bytes {
                    Ok(b) => {
                        self.insert_cover(id, Image::from_bytes(ImageFormat::Jpeg, b));
                    }
                    Err(()) => {
                        Arc::make_mut(&mut self.music_cover_failed).insert(id);
                    }
                }
                UiRefresh::Covers
            }
            MainTask::AppInfo(res) => {
                match res {
                    Ok(info) => self.app_info = info,
                    Err(e) => self.push_toast(e),
                }
                UiRefresh::Full
            }
            MainTask::Lyrics { music_id, text } => {
                if self.current.as_ref().map(|c| c.id) != Some(music_id) {
                    return UiRefresh::None;
                }
                match text {
                    Ok(s) => {
                        self.lyrics = Arc::new(lyrics::parse_lrc_text(&s));
                        self.current_lyric_index =
                            lyrics::lyric_index_at_time_from(&self.lyrics, 0.0, 0);
                    }
                    Err(e) => self.push_toast(e),
                }
                UiRefresh::Full
            }
            MainTask::DurationHint {
                music_id,
                duration_secs,
            } => {
                if self.current.as_ref().map(|c| c.id) != Some(music_id) {
                    return UiRefresh::None;
                }
                self.duration = duration_secs;
                UiRefresh::Playback
            }
            MainTask::LoadProgress {
                music_id,
                bytes_loaded,
                total_bytes,
            } => {
                if self.current.as_ref().map(|c| c.id) != Some(music_id) {
                    return UiRefresh::None;
                }
                self.load_bytes = bytes_loaded;
                if let Some(t) = total_bytes.filter(|t| *t > 0) {
                    self.load_total_bytes = Some(t);
                }
                UiRefresh::Playback
            }
            MainTask::StreamReady {
                music_id,
                path,
                duration_secs,
            } => {
                if self.current.as_ref().map(|c| c.id) != Some(music_id) {
                    return UiRefresh::None;
                }
                let _ = self.audio.to_audio.send(UiToAudio::LoadStream {
                    music_id,
                    path,
                    duration_secs,
                });
                if self.is_playing {
                    let _ = self.audio.to_audio.send(UiToAudio::Resume);
                }
                UiRefresh::None
            }
            MainTask::Audio(a) => match a {
                AudioToUi::Tick {
                    music_id,
                    position_secs,
                    duration_secs,
                } => {
                    if self.current.as_ref().map(|c| c.id) != Some(music_id) {
                        return UiRefresh::None;
                    }
                    if self.apply_playback_tick(position_secs, duration_secs) {
                        UiRefresh::Playback
                    } else {
                        UiRefresh::None
                    }
                }
                AudioToUi::Loaded {
                    music_id,
                    duration_secs,
                } => {
                    if self.current.as_ref().map(|c| c.id) != Some(music_id) {
                        return UiRefresh::None;
                    }
                    self.duration = duration_secs;
                    if self.is_playing {
                        let _ = self.audio.to_audio.send(UiToAudio::Resume);
                    }
                    UiRefresh::Playback
                }
                AudioToUi::Ended { music_id, .. } => {
                    if self.current.as_ref().map(|c| c.id) != Some(music_id) {
                        return UiRefresh::None;
                    }
                    self.on_track_ended();
                    UiRefresh::Playback
                }
                AudioToUi::Error(e) => {
                    self.push_toast(e);
                    UiRefresh::Full
                }
            },
            MainTask::Hotkey(k) => {
                self.handle_hotkey(k);
                UiRefresh::Full
            }
            MainTask::ScriptFinished => {
                self.modal_script = false;
                self.script_continue.store(false, Ordering::SeqCst);
                UiRefresh::Full
            }
            MainTask::Toast(s) => {
                self.push_toast(s);
                UiRefresh::Full
            }
        }
    }
}
