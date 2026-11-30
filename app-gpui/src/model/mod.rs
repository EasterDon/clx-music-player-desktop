mod script;
mod select;
mod tasks;

use crate::lyrics::LyricLine;
use crate::services::api::{self, AppInfo, MusicItem};
use crate::services::app_config::{self, AppConfig};
use crate::services::audio::{AudioBridge, UiToAudio};
use crate::services::cover_queue::CoverQueue;
use clx_core::elevation;
use gpui_kit::Image;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

pub const APP_VERSION: &str = env!("CLX_APP_VERSION");

/// Toast 显示后自动关闭的最长时间。
pub const TOAST_AUTO_DISMISS_SECS: u64 = 10;

/// 主任务应用后应刷新哪些 UI 区域（避免播放 Tick 触发整页重绘）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UiRefresh {
    #[default]
    None,
    /// 列表、设置、弹窗、歌词文本等
    Full,
    /// 进度条、歌词高亮与滚动
    Playback,
    /// 仅封面图块
    Covers,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayMode {
    Listen,
    Script,
}

pub enum MainTask {
    MusicList(Result<Vec<MusicItem>, String>),
    AppInfo(Result<AppInfo, String>),
    Lyrics {
        music_id: i64,
        text: Result<String, String>,
    },
    DurationHint {
        music_id: i64,
        duration_secs: f64,
    },
    /// 当前曲目 MP3 缓存下载进度（字节）。
    LoadProgress {
        music_id: i64,
        bytes_loaded: u64,
        total_bytes: Option<u64>,
    },
    // 前缀已写入本地缓存，可开始流式播放；剩余字节在后台继续下载。
    StreamReady {
        music_id: i64,
        path: std::path::PathBuf,
        duration_secs: f64,
    },

    Audio(crate::services::audio::AudioToUi),
    Hotkey(crate::services::hotkey::HotkeyKind),
    ScriptFinished,
    Toast(String),
    MusicCover {
        id: i64,
        bytes: Result<Vec<u8>, ()>,
    },
}

pub(crate) fn send_task(tx: &Sender<MainTask>, task: MainTask) {
    if let Err(e) = tx.send(task) {
        eprintln!("UI 通道已关闭: {e}");
    }
}

pub struct ClxState {
    pub ui_tx: Sender<MainTask>,
    pub base_url: String,
    pub audio: AudioBridge,
    pub script_continue: Arc<AtomicBool>,
    /// 切歌时递增；后台拉取在发送结果前校验，丢弃过期任务。
    load_generation: Arc<AtomicU64>,
    cover_queue: CoverQueue,

    pub music_list: Vec<MusicItem>,
    /// 按曲名筛选后的展示列表；`Arc` 让渲染侧廉价共享，避免每帧深拷贝。
    pub filtered_display: Arc<Vec<MusicItem>>,
    pub app_info: AppInfo,
    pub filter: String,
    pub current: Option<MusicItem>,
    /// 当前曲在 `music_list` 中的下标。
    pub current_index: Option<usize>,
    pub lyrics: Arc<Vec<LyricLine>>,
    pub current_lyric_index: Option<usize>,
    pub play_mode: PlayMode,
    /// 下次启动是否以管理员身份运行（Windows）。
    pub launch_as_administrator: bool,
    /// 进程启动时缓存的提权状态（进程内不会变）。
    pub is_elevated: bool,
    pub is_playing: bool,
    pub current_time: f64,
    pub duration: f64,
    /// 当前曲目已写入缓存的字节数。
    pub load_bytes: u64,
    /// 当前曲目 MP3 总字节数（已知时）。
    pub load_total_bytes: Option<u64>,
    /// seek 后短暂忽略与目标偏差较大的 Tick，避免进度条回跳。
    pending_seek_time: Option<f64>,
    pending_seek_at: Option<Instant>,
    pub show_settings: bool,
    pub modal_script: bool,
    pub toast: Option<String>,
    toast_queue: VecDeque<String>,
    toast_shown_at: Option<Instant>,
    pub music_covers: Arc<HashMap<i64, Arc<Image>>>,
    pub music_cover_failed: Arc<HashSet<i64>>,
    pub music_cover_inflight: HashSet<i64>,
}

impl ClxState {
    pub fn new(ui_tx: Sender<MainTask>) -> Self {
        let audio = AudioBridge::spawn(ui_tx.clone());
        let cover_queue = CoverQueue::new(ui_tx.clone());
        // 服务端地址只从项目根目录 .env 读取，源码中不写死线上地址。
        let base_url = app_config::resolve_base_url();
        let tx = ui_tx.clone();
        if base_url.trim().is_empty() {
            send_task(
                &tx,
                MainTask::Toast(
                    "未配置服务器地址：请在项目根目录 .env 填写 CLX_BASE_URL 后重新构建".into(),
                ),
            );
        } else {
            let b = base_url.clone();
            thread::spawn(move || {
                send_task(&tx, MainTask::MusicList(api::get_music_list(&b)));
                send_task(&tx, MainTask::AppInfo(api::get_app_info(&b)));
            });
        }

        let app_cfg = app_config::load();
        let launch_as_administrator = app_cfg.launch_as_administrator;
        let is_elevated = elevation::is_elevated();
        let mut toast_queue = VecDeque::new();
        if let Some(msg) = elevation::startup_elevation_toast(launch_as_administrator) {
            toast_queue.push_back(msg);
        }
        let initial_toast = toast_queue.pop_front();
        let toast_shown_at = initial_toast.as_ref().map(|_| Instant::now());

        Self {
            ui_tx,
            base_url,
            audio,
            script_continue: Arc::new(AtomicBool::new(true)),
            load_generation: Arc::new(AtomicU64::new(0)),
            cover_queue,
            music_list: Vec::new(),
            filtered_display: Arc::new(Vec::new()),
            app_info: AppInfo {
                _id: 1,
                announcement: String::new(),
                app_version: APP_VERSION.to_string(),
                app_download_link: String::new(),
                app_version_description: String::new(),
            },
            filter: String::new(),
            current: None,
            current_index: None,
            lyrics: Arc::new(Vec::new()),
            current_lyric_index: None,
            play_mode: PlayMode::Listen,
            launch_as_administrator,
            is_elevated,
            is_playing: false,
            current_time: 0.0,
            duration: 0.0,
            load_bytes: 0,
            load_total_bytes: None,
            pending_seek_time: None,
            pending_seek_at: None,
            show_settings: false,
            modal_script: false,
            toast: initial_toast,
            toast_queue,
            toast_shown_at,
            music_covers: Arc::new(HashMap::new()),
            music_cover_failed: Arc::new(HashSet::new()),
            music_cover_inflight: HashSet::new(),
        }
    }

    pub fn rebuild_filtered_display(&mut self) {
        let q = self.filter.trim().to_lowercase();
        if q.is_empty() {
            self.filtered_display = Arc::new(self.music_list.clone());
            return;
        }
        self.filtered_display = Arc::new(
            self.music_list
                .iter()
                .filter(|m| m.name.to_lowercase().contains(&q))
                .cloned()
                .collect(),
        );
    }

    pub fn set_filter(&mut self, filter: String) {
        self.filter = filter;
        self.rebuild_filtered_display();
    }

    pub(crate) fn push_toast(&mut self, msg: String) {
        if self.toast.is_none() {
            self.toast = Some(msg);
            self.toast_shown_at = Some(Instant::now());
        } else {
            self.toast_queue.push_back(msg);
        }
    }

    pub fn dismiss_toast(&mut self) {
        self.toast = self.toast_queue.pop_front();
        self.toast_shown_at = self.toast.as_ref().map(|_| Instant::now());
    }

    /// 若当前 Toast 已超过 [`TOAST_AUTO_DISMISS_SECS`]，则关闭并返回 `true`。
    pub fn tick_toast_auto_dismiss(&mut self) -> bool {
        if self.toast.is_none() {
            self.toast_shown_at = None;
            return false;
        }
        let shown_at = self.toast_shown_at.get_or_insert_with(Instant::now);
        if shown_at.elapsed() >= Duration::from_secs(TOAST_AUTO_DISMISS_SECS) {
            self.dismiss_toast();
            return true;
        }
        false
    }

    fn insert_cover(&mut self, id: i64, image: Image) {
        Arc::make_mut(&mut self.music_covers).insert(id, Arc::new(image));
    }

    pub fn enqueue_music_cover_fetches(&mut self, ids: Vec<i64>) {
        for id in ids {
            if self.music_covers.contains_key(&id) {
                continue;
            }
            if self.music_cover_failed.contains(&id) {
                continue;
            }
            let Some(cover_url) = self
                .music_list
                .iter()
                .find(|m| m.id == id)
                .map(|m| m.cover_url.clone())
            else {
                continue;
            };
            if !self.music_cover_inflight.insert(id) {
                continue;
            }
            self.cover_queue.enqueue(id, cover_url);
        }
    }

    pub fn play_playback(&mut self) {
        if self.current.is_none() {
            self.push_toast("请先选择一首歌曲哦".into());
            return;
        }
        let _ = self.audio.to_audio.send(UiToAudio::Resume);
        self.is_playing = true;
    }

    pub fn pause_playback(&mut self) {
        let _ = self.audio.to_audio.send(UiToAudio::Pause);
        self.is_playing = false;
    }

    /// 曲目自然播放结束：重置进度、播放状态与歌词位置（对齐 Tauri `audio_end`）。
    fn on_track_ended(&mut self) {
        self.is_playing = false;
        self.pending_seek_time = None;
        self.pending_seek_at = None;
        self.current_time = 0.0;
        self.current_lyric_index = if self.lyrics.is_empty() {
            None
        } else {
            Some(0)
        };
    }

    /// 按已缓存字节比例估算可 seek 的最大时间点。
    pub fn buffered_end_secs(&self) -> f64 {
        if self.duration <= 0.0 {
            return 0.0;
        }
        let Some(total) = self.load_total_bytes.filter(|t| *t > 0) else {
            return if self.load_bytes > 0 {
                self.duration
            } else {
                0.0
            };
        };
        if self.load_bytes >= total {
            return self.duration;
        }
        self.duration * (self.load_bytes as f64 / total as f64)
    }

    pub fn seek(&mut self, sec: f64) {
        let max = self.buffered_end_secs().max(0.0);
        let t = sec.clamp(0.0, max);
        let _ = self.audio.to_audio.send(UiToAudio::Seek(t));
        self.pending_seek_time = Some(t);
        self.pending_seek_at = Some(Instant::now());
        self.current_time = t;
        self.sync_lyric_index();
    }

    /// seek 后解码器位置可能滞后；在短窗口内丢弃与目标偏差较大的 Tick，避免进度条回跳。
    fn apply_playback_tick(&mut self, position_secs: f64, duration_secs: f64) -> bool {
        if let (Some(target), Some(at)) = (self.pending_seek_time, self.pending_seek_at) {
            if at.elapsed() < Duration::from_millis(400) {
                if (position_secs - target).abs() > 0.4 {
                    return false;
                }
            } else {
                self.pending_seek_time = None;
                self.pending_seek_at = None;
            }
        }
        self.current_time = position_secs;
        self.duration = duration_secs;
        self.sync_lyric_index();
        true
    }

    /// 按相对位移取相邻曲（环形）；列表空或未选中时返回 None。
    pub fn adjacent_music(&self, delta: isize) -> Option<MusicItem> {
        let len = self.music_list.len();
        if len == 0 {
            return None;
        }
        let idx = self.current_index?;
        let next = (idx as isize + delta).rem_euclid(len as isize) as usize;
        self.music_list.get(next).cloned()
    }

    pub fn previous_track(&mut self) {
        let Some(pre) = self.adjacent_music(-1) else {
            return;
        };
        self.pause_playback();
        self.select_music(pre);
    }

    pub fn next_track(&mut self) {
        let Some(nxt) = self.adjacent_music(1) else {
            return;
        };
        self.pause_playback();
        self.select_music(nxt);
    }

    pub fn sync_lyric_index(&mut self) {
        let from = self.current_lyric_index.unwrap_or(0);
        self.current_lyric_index =
            crate::lyrics::lyric_index_at_time_from(&self.lyrics, self.current_time, from);
    }

    pub fn set_launch_as_administrator(&mut self, enabled: bool) -> Result<(), String> {
        self.launch_as_administrator = enabled;
        app_config::save(&AppConfig {
            launch_as_administrator: enabled,
        })
    }

    pub fn try_restart_as_admin() -> Result<(), String> {
        elevation::restart_as_admin()
    }
}
