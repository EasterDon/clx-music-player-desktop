<script setup lang="ts">
import { computed } from "vue";

const emit = defineEmits<{
  audio_play: [];
  audio_pause: [];
  previous_track: [];
  next_track: [];
  seek_progress: [value: number];
  toggle_lyrics_view: [];
}>();

const props = withDefaults(
  defineProps<{
    is_playing: boolean;
    play_disabled?: boolean;
    current_time?: number;
    duration?: number;
    show_lyrics_toggle?: boolean;
  }>(),
  {
    play_disabled: true,
    current_time: 0,
    duration: 0,
    show_lyrics_toggle: false,
  },
);

const progress_max = computed(() =>
  props.duration && props.duration > 0 ? props.duration : 0,
);

const format_time = (value?: number) => {
  if (!value || Number.isNaN(value)) return "00:00";
  const seconds = Math.max(0, Math.floor(value));
  const mm = String(Math.floor(seconds / 60)).padStart(2, "0");
  const ss = String(seconds % 60).padStart(2, "0");
  return `${mm}:${ss}`;
};
</script>

<template>
  <div class="player-controls">
    <div class="progress-container">
      <span class="progress-time">{{ format_time(current_time) }}</span>
      <a-slider
        class="progress-slider"
        :min="0"
        :max="progress_max"
        :model-value="current_time"
        :step="0.1"
        :show-tooltip="false"
        :disabled="play_disabled || progress_max <= 0"
        @change="(value) => emit('seek_progress', Number(value))"
      />
      <span class="progress-time">{{ format_time(duration) }}</span>
    </div>

    <div class="player-button-container">
      <a-button shape="circle" @click="emit('previous_track')">
        <template #icon>
          <icon-left />
        </template>
      </a-button>

      <a-button
        v-show="!is_playing"
        :disabled="play_disabled"
        shape="circle"
        size="large"
        @click="emit('audio_play')"
      >
        <template #icon>
          <icon-caret-right />
        </template>
      </a-button>
      <a-button
        v-show="is_playing"
        shape="circle"
        size="large"
        @click="emit('audio_pause')"
      >
        <template #icon>
          <icon-pause />
        </template>
      </a-button>

      <a-button shape="circle" @click="emit('next_track')">
        <template #icon>
          <icon-right />
        </template>
      </a-button>

      <a-button
        v-if="show_lyrics_toggle"
        class="lyrics-toggle-btn"
        size="small"
        @click="emit('toggle_lyrics_view')"
      >
        词
      </a-button>
    </div>
  </div>
</template>

<style scoped lang="less">
.player-controls {
  width: 100%;
  border-radius: 10px;
  background-color: #efefef;
  display: flex;
  flex-direction: column;
  padding: 8px 10px;
  box-sizing: border-box;
  gap: 6px;
  position: relative;
}

.progress-container {
  display: flex;
  align-items: center;
  gap: 8px;
}

.progress-slider {
  flex: 1;
}

.progress-time {
  width: 40px;
  font-size: 12px;
  color: #666;
  text-align: center;
}

.player-button-container {
  width: 100%;
  height: 52px;
  display: flex;
  justify-content: space-evenly;
  align-items: center;
}

.lyrics-toggle-btn {
  position: absolute;
  right: 8px;
  top: 50%;
  transform: translateY(-50%);
  padding: 0 8px;
}
</style>
