<template>
  <div class="lyrics-page-shell" :class="{ 'as-pane': props.as_pane }">
    <audio
      ref="audio"
      class="audio"
      :src="current_music_mp3_url"
      @timeupdate="lyrics_scroll"
      @loadedmetadata="on_audio_metadata"
      @durationchange="on_audio_metadata"
      @ended="audio_end"
    />
    <div
      class="lyrics-page"
      :class="{ mobile: !is_desktop, desktop: is_desktop }"
    >
      <button
        v-if="!is_desktop"
        class="lyrics-back-btn"
        type="button"
        @click="emits('back_to_list')"
      >
        列表
      </button>
      <div ref="scroll_ref" class="scroll-container">
        <div v-if="show_placeholder" class="lyrics-placeholder">
          暂未选择歌曲
        </div>
        <div
          v-show="!show_placeholder"
          ref="music_lyrics_ref"
          class="music-lyrics"
          :class="{
            'lyrics-ready': lyrics_ready,
            'lyrics-no-animate': lyrics_no_animate,
          }"
        >
          <div
            v-for="(item, index) in state.music_lyrics"
            :key="index"
            :class="{ 'is-current': index === current_index }"
            :ref="(el) => set_lyric_item_ref(el as Element | null, index)"
          >
            {{ item.content }}
          </div>
        </div>
      </div>

      <PlayerControls
        class="lyrics-controls"
        :is_playing="music_store.is_playing"
        :play_disabled="!music_store.current_music"
        :current_time="current_time"
        :duration="duration"
        @audio_play="audio_play"
        @audio_pause="audio_pause"
        @previous_track="previous_track"
        @next_track="next_track"
        @seek_progress="seek_audio_progress"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import { useBreakpoints } from "@vueuse/core";
import { desktop_breakpoint } from "@/config";
import PlayerControls from "@/components/player_controls/index.vue";
import { use_lyrics_player } from "./use_lyrics_player";

const props = withDefaults(
  defineProps<{
    /** 作为主布局右侧面板时启用固定宽度规则 */
    as_pane?: boolean;
  }>(),
  {
    as_pane: false,
  },
);

const emits = defineEmits<{
  set_current_music: [music: MusicListItem];
  progress_change: [payload: { current_time: number; duration: number }];
  back_to_list: [];
}>();

const breakpoints = useBreakpoints({ mobile: desktop_breakpoint });
const is_desktop = breakpoints.greater("mobile");

const {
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
} = use_lyrics_player(
  (payload) => emits("progress_change", payload),
  (music) => emits("set_current_music", music),
);

defineExpose({
  audio_play,
  audio_pause,
  set_lyrics,
  previous_track,
  next_track,
  seek_audio_progress,
});
</script>

<style scoped lang="less">
.lyrics-page-shell {
  height: 100%;
  min-width: 0;
}

.lyrics-page-shell.as-pane {
  /* 右侧固定列宽（纯 px 范围），左侧自动吃满剩余空间 */
  flex: 0 0 480px;
  width: 480px;
  max-width: 820px;
}

.lyrics-page {
  width: 100%;
  height: 100%;
  display: flex;
  flex-direction: column;
}

.lyrics-back-btn {
  position: absolute;
  top: 10px;
  left: 10px;
  z-index: 6;
  border: 1px solid #d9d9d9;
  background: #fff;
  border-radius: 999px;
  padding: 2px 10px;
  font-size: 12px;
  cursor: pointer;
}

.lyrics-controls {
  display: flex;
}

.scroll-container {
  flex: 1;
  width: 100%;
  box-sizing: border-box;
  overflow: hidden;
  position: relative;
}

.lyrics-placeholder {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  color: #7a7a7a;
  font-size: 1rem;
  text-align: center;
  pointer-events: none;
}

.music-lyrics {
  text-align: center;
  box-sizing: border-box;
  transition:
    transform 0.5s,
    opacity 0.5s;
  opacity: 0;

  &.lyrics-ready {
    opacity: 1;
  }

  &.lyrics-no-animate {
    transition: none;
  }

  div {
    color: gray;
    font-size: 1rem;
    min-height: 4rem;
    width: 100%;
    white-space: pre-wrap;
    overflow-wrap: break-word;
    word-break: break-word;

    &.is-current {
      font-size: 1.2rem;
      color: black;
    }
  }
}

@media (max-width: @desktop-breakpoint) {
  .lyrics-page-shell.as-pane {
    flex: 1;
    width: 100%;
    min-width: 0;
  }

  .lyrics-page {
    background: #fff;
  }
}
</style>
