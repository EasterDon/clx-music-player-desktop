<script setup lang="ts">
import { computed, ref, watch, nextTick, onMounted } from "vue";
import {
  Drawer,
  Badge,
  Input,
  Modal,
  Avatar,
  ConfigProvider,
} from "ant-design-vue";
import zhCN from "ant-design-vue/es/locale/zh_CN";
import { useBreakpoints } from "@vueuse/core";
import { MenuUnfoldOutlined } from "@ant-design/icons-vue";
import MusicList from "@/components/MusicList/index.vue";
import LyricsPage from "@/components/Lyrics/index.vue";
import SettingsDrawer from "@/components/SettingsDrawer/index.vue";
import PlayerControls from "@/components/player_controls/index.vue";
import { app_version, desktop_breakpoint } from "@/config";
import { use_music_store } from "@/store/player";
import { use_config_store, is_script_play_mode } from "@/store/config";
import { get_fkey_hint, type FkeyHint } from "@/tauri";
import {
  use_filtered_music_list,
  use_global_shortcuts,
  use_selection_spin,
  use_app_bootstrap,
  use_lyrics_player_bridge,
  use_music_selection,
} from "@/composables";

const music_store = use_music_store();
const config_store = use_config_store();

const {
  music_list_display,
  on_music_filter,
  on_list_scroll,
  set_scroll_el,
  reload_from_start,
} = use_filtered_music_list();

const music_list_container = ref<HTMLElement | null>(null);
watch(
  music_list_container,
  (el) => {
    set_scroll_el(el);
  },
  { immediate: true },
);
onMounted(() => {
  set_scroll_el(music_list_container.value);
});

const {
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
} = use_lyrics_player_bridge();

const { spinning, set_current_music, init_music_list, init_app_info } =
  use_music_selection(audio_pause, set_lyrics, reload_from_start);

const breakpoints = useBreakpoints({
  mobile: desktop_breakpoint,
});

const is_desktop = breakpoints.greater("mobile");

/** 宽窄屏切换时禁用布局过渡，避免歌词页弹出/翻页特效 */
const layout_transition_disabled = ref(false);
watch(is_desktop, () => {
  layout_transition_disabled.value = true;
  nextTick(() => {
    requestAnimationFrame(() => {
      layout_transition_disabled.value = false;
    });
  });
});

use_selection_spin(spinning);

const { sync_shortcuts_with_play_mode } = use_global_shortcuts();

/** F1/F2 提示文案，由 Rust 端按系统环境给出（macOS 未开标准功能键时带 fn）。 */
const fkey_hint = ref<FkeyHint | null>(null);
void get_fkey_hint().then((hint) => {
  fkey_hint.value = hint;
});

const music_filter_placeholder = computed(() =>
  is_script_play_mode(config_store.play_mode)
    ? `${fkey_hint.value?.f1Label ?? "F1"}开始自动演奏，${fkey_hint.value?.f2Label ?? "F2"}停止演奏`
    : "聆听模式仅可播放；可在设置中切换为「演奏」",
);

watch(
  () => config_store.play_mode,
  (mode) => {
    void sync_shortcuts_with_play_mode(mode);
  },
  { immediate: true },
);

use_app_bootstrap(init_music_list, init_app_info);

const settings_modal = ref(false);
const open_settings_modal = () => (settings_modal.value = true);

const cover_src = computed(
  () => music_store.current_music?.cover_url ?? "",
);
</script>

<template>
  <ConfigProvider :locale="zhCN">
    <Drawer
      v-model:open="settings_modal"
      placement="left"
      :closable="false"
      width="300"
    >
      <SettingsDrawer />
    </Drawer>

    <div
      class="main-layout"
      :class="{
        mobile: !is_desktop,
        desktop: is_desktop,
        'show-lyrics': mobile_show_lyrics,
        'no-layout-transition': layout_transition_disabled,
      }"
    >
      <div
        class="left-bar list-face"
        :class="{ mobile: !is_desktop, desktop: is_desktop }"
      >
        <div class="settings-open">
          <Badge :dot="app_version !== config_store.app_info.app_version">
            <MenuUnfoldOutlined @click="open_settings_modal" class="icon" />
          </Badge>
          <Input
            class="music-filter"
            allow-clear
            @update:value="on_music_filter"
            :placeholder="music_filter_placeholder"
            style="text-align: center"
          ></Input>
        </div>

        <div
          ref="music_list_container"
          class="music-list-container"
          @scroll.passive="on_list_scroll"
        >
          <music-list
            :music_list="music_list_display"
            @set_current_music="set_current_music"
          />
        </div>
        <PlayerControls
          v-if="!is_desktop"
          :is_playing="music_store.is_playing"
          :play_disabled="!music_store.current_music"
          :current_time="current_time"
          :duration="duration"
          :show_lyrics_toggle="true"
          @audio_play="audio_play"
          @audio_pause="audio_pause"
          @previous_track="previous_track"
          @next_track="next_track"
          @seek_progress="seek_progress"
          @toggle_lyrics_view="open_mobile_lyrics"
        />
      </div>

      <lyrics-page
        :as_pane="is_desktop"
        class="lyrics-face"
        ref="lyric_ref"
        @set_current_music="set_current_music"
        @progress_change="on_progress_change"
        @back_to_list="close_mobile_lyrics"
      />
    </div>

    <Modal
      v-model:open="music_store.continue_play"
      title="自动演奏中..."
      centered
      :footer="null"
      :closable="false"
      :keyboard="false"
      :mask-closable="false"
    >
      <div class="current-music">
        <Avatar :size="100" :src="cover_src" />
        <p style="text-align: center">
          当前演奏歌曲：{{
            music_store.current_music ? music_store.current_music.name : ""
          }}
        </p>
        <p style="text-align: center">
          作者:{{
            music_store.current_music ? music_store.current_music.author : ""
          }}
        </p>
      </div>
    </Modal>
  </ConfigProvider>
</template>

<style lang="less" scoped>
.settings-open {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 20px;
}

.icon {
  font-size: 24px;
}

.main-layout {
  height: 100%;
  position: relative;

  &.desktop {
    display: flex;
    width: 100%;
    flex: 1;
    min-width: 0;
    align-items: stretch;
    gap: 12px;
  }
}

.left-bar {
  height: 100%;
  display: flex;
  flex-flow: column nowrap;
  gap: 10px;

  &.desktop {
    flex: 1;
    min-width: 0;
  }

  &.mobile {
    position: relative;
    left: 0;
    z-index: 2;
  }
}

.music-filter {
  width: clamp(200px, 80%, 500px);
}

.music-list-container {
  width: 100%;
  box-sizing: border-box;
  flex: 1;
  overflow-x: hidden;
  overflow-y: scroll;
  scrollbar-width: thin;
}

.current-music {
  width: 100%;
  height: 100%;
  display: flex;
  flex-direction: column;
  justify-content: center;
  align-items: center;
  gap: 1rem;
}

@media (max-width: @desktop-breakpoint) {
  .main-layout.mobile {
    perspective: 1200px;
    overflow: hidden;
    position: relative;
  }

  .list-face,
  .lyrics-face {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    backface-visibility: hidden;
    transform-style: preserve-3d;
    transition: transform 0.6s cubic-bezier(0.22, 1, 0.36, 1);
  }

  /* 书页铰链：列表页绕右边缘，歌词页绕左边缘 */
  .main-layout.mobile .list-face {
    transform-origin: right center;
  }

  .main-layout.mobile .lyrics-face {
    transform-origin: left center;
  }

  .main-layout.mobile .list-face {
    transform: rotateY(0deg);
    pointer-events: auto;
  }

  .main-layout.mobile .lyrics-face {
    transform: rotateY(-180deg);
    pointer-events: none;
  }

  .main-layout.mobile.show-lyrics .list-face {
    transform: rotateY(180deg);
    pointer-events: none;
  }

  .main-layout.mobile.show-lyrics .lyrics-face {
    transform: rotateY(0deg);
    pointer-events: auto;
  }

  .main-layout.no-layout-transition .list-face,
  .main-layout.no-layout-transition .lyrics-face {
    transition: none !important;
  }
}
</style>
