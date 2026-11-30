import { computed, nextTick, onMounted, reactive, ref, useTemplateRef } from "vue";
import { use_music_store } from "@/store/player";
import { music_resource_url } from "@/config";
import { find_lyric_index, parse_lyrics_string } from "@/util/lyrics";
import { use_lyrics_scroll } from "./use_lyrics_scroll";

type ProgressEmit = (payload: {
  current_time: number;
  duration: number;
}) => void;

type SelectMusicEmit = (music: MusicListItem) => void;

/**
 * Lyrics 页播放与歌词同步：audio、进度节流、行定位、上下曲。
 */
export const use_lyrics_player = (
  emit_progress: ProgressEmit,
  emit_select_music: SelectMusicEmit,
) => {
  const music_store = use_music_store();
  const audio = useTemplateRef<HTMLAudioElement>("audio");
  const scroll_ref = useTemplateRef<HTMLElement>("scroll_ref");
  const music_lyrics_ref = useTemplateRef<HTMLElement>("music_lyrics_ref");

  const state = reactive<{ music_lyrics: Lyrics }>({
    music_lyrics: [],
  });

  const current_index = ref(0);
  const current_time = ref(0);
  const duration = ref(0);

  const {
    lyrics_ready,
    lyrics_no_animate,
    set_lyric_item_ref,
    center_current_lyric,
    center_current_lyric_with_retry,
    reset_transform_y,
    prepare_lyrics_display,
  } = use_lyrics_scroll(scroll_ref, music_lyrics_ref);

  const current_music_mp3_url = computed(() =>
    music_store.current_music
      ? `${music_resource_url}/${music_store.current_music.id}/music.mp3`
      : "",
  );

  const show_placeholder = computed(() => !music_store.current_music);

  const PROGRESS_EMIT_INTERVAL_MS = 200;
  let last_progress_emit_at = 0;

  const emit_progress_change = (immediate = false) => {
    const now = performance.now();
    if (!immediate && now - last_progress_emit_at < PROGRESS_EMIT_INTERVAL_MS) {
      return;
    }
    last_progress_emit_at = now;
    emit_progress({
      current_time: current_time.value,
      duration: duration.value,
    });
  };

  const sync_progress_from_audio = (immediate = true) => {
    if (!audio.value) return;
    current_time.value = Number.isFinite(audio.value.currentTime)
      ? audio.value.currentTime
      : 0;
    duration.value = Number.isFinite(audio.value.duration)
      ? audio.value.duration
      : 0;
    emit_progress_change(immediate);
  };

  /** 供 audio 元数据事件绑定，避免 Event 被当成 immediate 参数。 */
  const on_audio_metadata = () => sync_progress_from_audio(true);

  const update_lyric_position_by_time = (time: number) => {
    const lyrics = state.music_lyrics;
    if (lyrics.length === 0 || !scroll_ref.value) return;

    const new_index = find_lyric_index(lyrics, time, current_index.value);
    if (new_index === -1 || new_index === current_index.value) return;
    current_index.value = new_index;
    center_current_lyric(new_index);
  };

  const lyrics_scroll = (e: Event) => {
    const { currentTime } = e.target as HTMLAudioElement;
    // timeupdate 较密：本地歌词跟随时更新，向上抛进度做节流，减轻窄屏控件重绘。
    sync_progress_from_audio(false);
    update_lyric_position_by_time(currentTime);
  };

  const reset_playback_head = () => {
    current_time.value = 0;
    current_index.value = 0;
    emit_progress_change(true);
    // 简化策略：默认状态不做“强制居中”，避免窄宽切换时额外位移干扰。
    reset_transform_y();
  };

  const set_lyrics = (lyrics_string: string) => {
    prepare_lyrics_display();
    state.music_lyrics = parse_lyrics_string(lyrics_string);
    current_index.value = 0;
    // 仅在选歌加载歌词后居中首句；默认占位文案不做居中处理。
    nextTick(() => {
      // 定位成功后再显示真实歌词，避免“先在顶部闪一下再居中”。
      center_current_lyric_with_retry(0);
    });
  };

  const seek_audio_progress = (value: number) => {
    if (!audio.value) return;
    const max = duration.value > 0 ? duration.value : audio.value.duration || 0;
    const target = Math.min(Math.max(value, 0), max);
    audio.value.currentTime = target;
    current_time.value = target;
    emit_progress_change(true);
    update_lyric_position_by_time(target);
  };

  const audio_play = () => {
    // 一曲结束后 lyrics_ready 可能被置 false；重播时需重新居中并显示歌词。
    if (state.music_lyrics.length > 0 && !lyrics_ready.value) {
      lyrics_no_animate.value = true;
      center_current_lyric_with_retry(0);
    }
    audio.value?.play();
    music_store.set_is_playing(true);
  };

  const audio_pause = () => {
    music_store.set_is_playing(false);
    audio.value?.pause();
  };

  const previous_track = () => {
    const pre = music_store.adjacent_music(-1);
    if (!pre) return;
    audio_pause();
    emit_select_music(pre);
  };

  const next_track = () => {
    const next = music_store.adjacent_music(1);
    if (!next) return;
    audio_pause();
    emit_select_music(next);
  };

  const audio_end = () => {
    if (music_store.is_playing) music_store.set_is_playing(false);
    reset_playback_head();
    if (state.music_lyrics.length > 0) {
      lyrics_no_animate.value = true;
      center_current_lyric_with_retry(0);
    }
  };

  onMounted(() => {
    reset_playback_head();
  });

  return {
    music_store,
    state,
    current_index,
    current_time,
    duration,
    lyrics_ready,
    lyrics_no_animate,
    show_placeholder,
    current_music_mp3_url,
    set_lyric_item_ref,
    lyrics_scroll,
    on_audio_metadata,
    set_lyrics,
    seek_audio_progress,
    audio_play,
    audio_pause,
    previous_track,
    next_track,
    audio_end,
  };
};
