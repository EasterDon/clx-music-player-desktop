import { ref, useTemplateRef } from "vue";

/** Lyrics 页通过 defineExpose 暴露给 App 的播放控制面 */
export type LyricsPlayerExpose = {
  audio_play: () => void;
  audio_pause: () => void;
  previous_track: () => void;
  next_track: () => void;
  seek_audio_progress: (value: number) => void;
  set_lyrics: (lyrics_string: string) => void;
};

/**
 * App ↔ Lyrics 的播放控制桥：进度状态、移动端歌词面、以及转发到 lyrics ref 的方法。
 */
export const use_lyrics_player_bridge = () => {
  const lyric_ref = useTemplateRef<LyricsPlayerExpose>("lyric_ref");
  const current_time = ref(0);
  const duration = ref(0);
  const mobile_show_lyrics = ref(false);

  const audio_play = () => lyric_ref.value?.audio_play();
  const audio_pause = () => lyric_ref.value?.audio_pause();
  const previous_track = () => lyric_ref.value?.previous_track();
  const next_track = () => lyric_ref.value?.next_track();
  const seek_progress = (value: number) =>
    lyric_ref.value?.seek_audio_progress(value);
  const set_lyrics = (lyrics_string: string) =>
    lyric_ref.value?.set_lyrics(lyrics_string);

  const on_progress_change = (payload: {
    current_time: number;
    duration: number;
  }) => {
    current_time.value = payload.current_time;
    duration.value = payload.duration;
  };

  const open_mobile_lyrics = () => {
    mobile_show_lyrics.value = true;
  };
  const close_mobile_lyrics = () => {
    mobile_show_lyrics.value = false;
  };

  return {
    lyric_ref,
    current_time,
    duration,
    mobile_show_lyrics,
    audio_play,
    audio_pause,
    previous_track,
    next_track,
    seek_progress,
    set_lyrics,
    on_progress_change,
    open_mobile_lyrics,
    close_mobile_lyrics,
  };
};
