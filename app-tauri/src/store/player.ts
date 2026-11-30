import { reactive, ref } from "vue";
import { defineStore } from "pinia";
import { message } from "ant-design-vue";
import { cancel_delay, delay } from "@/util";
import { click } from "@/tauri";

export const use_music_store = defineStore("songs", () => {
  /** 当前选中歌曲信息 */
  const current_music = ref<MusicListItem | null>(null);
  /** 当前曲在 `music_list` 中的下标；未选中为 -1 */
  const current_index = ref(-1);

  /** 歌曲列表 */
  const music_list = reactive<MusicList>([]);

  /** 全量替换列表，并尽量保持当前选中下标有效 */
  const set_music_list = (list: MusicListItem[]) => {
    music_list.splice(0, music_list.length, ...list);
    if (!current_music.value) {
      current_index.value = -1;
      return;
    }
    current_index.value = music_list.findIndex(
      (music) => music.id === current_music.value!.id,
    );
  };

  const select_music = (music: MusicListItem) => {
    current_music.value = music;
    current_index.value = music_list.findIndex((item) => item.id === music.id);
  };

  /** 按相对位移取相邻曲（环形）；列表空或未选中时返回 null */
  const adjacent_music = (delta: number): MusicListItem | null => {
    const length = music_list.length;
    if (length === 0 || current_index.value < 0) return null;
    const next = (current_index.value + delta + length) % length;
    return music_list[next] ?? null;
  };

  /** 是否播放中 */
  const is_playing = ref(false);
  const set_is_playing = (state: boolean) => {
    is_playing.value = state;
  };

  const continue_play = ref(false);
  /** 是否继续播放 */
  const play = async (song_notation: (string | number)[]) => {
    if (!current_music.value) {
      message.warn("请先选择一首歌曲哦");
      return void 0;
    }
    if (continue_play.value) {
      return void 0;
    }

    continue_play.value = true;
    for (const item of song_notation) {
      if (!continue_play.value) {
        break;
      }
      if (typeof item === "number") {
        const completed = await delay(item);
        if (!completed || !continue_play.value) {
          break;
        }
      } else if (typeof item === "string") {
        await click(item);
      }
    }
    continue_play.value = false;
  };

  const stop = () => {
    continue_play.value = false;
    cancel_delay();
  };

  return {
    current_music,
    current_index,
    music_list,
    continue_play,
    set_music_list,
    select_music,
    adjacent_music,
    is_playing,
    set_is_playing,
    play,
    stop,
  };
});
