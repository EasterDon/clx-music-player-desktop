import { reactive, ref, computed } from "vue";
import { defineStore } from "pinia";
import { cancel_delay, delay } from "@/util";
import { Message } from "@/util/message";
import { click } from "@/tauri";

const DEFAULT_PAGE_SIZE = 40;

export const use_music_store = defineStore("songs", () => {
  /** 当前选中歌曲信息 */
  const current_music = ref<MusicListItem | null>(null);
  /** 当前曲在 `music_list` 中的下标；未选中为 -1 */
  const current_index = ref(-1);

  /** 已拼接的歌曲列表（无限滚动） */
  const music_list = reactive<MusicList>([]);

  /** 服务端搜索关键词（已提交） */
  const query = ref("");
  const page = ref(0);
  const page_size = ref(DEFAULT_PAGE_SIZE);
  const total = ref(0);
  const loading = ref(false);
  const loading_more = ref(false);
  /** 进行中请求代数，丢弃过期响应 */
  let list_generation = 0;

  const has_more = computed(
    () => music_list.length < total.value && total.value > 0,
  );

  const sync_current_index = () => {
    if (!current_music.value) {
      current_index.value = -1;
      return;
    }
    current_index.value = music_list.findIndex(
      (music) => music.id === current_music.value!.id,
    );
  };

  /** 全量替换列表（首屏 / 换搜索词） */
  const replace_music_list = (page_data: MusicListPage) => {
    music_list.splice(0, music_list.length, ...page_data.items);
    page.value = page_data.page;
    page_size.value = page_data.page_size;
    total.value = page_data.total;
    sync_current_index();
  };

  /** 追加下一页（触底） */
  const append_music_list = (page_data: MusicListPage) => {
    const seen = new Set(music_list.map((m) => m.id));
    for (const item of page_data.items) {
      if (!seen.has(item.id)) {
        music_list.push(item);
        seen.add(item.id);
      }
    }
    page.value = page_data.page;
    page_size.value = page_data.page_size;
    total.value = page_data.total;
    sync_current_index();
  };

  const begin_list_request = (mode: "replace" | "append") => {
    const gen = ++list_generation;
    if (mode === "replace") {
      loading.value = true;
      loading_more.value = false;
    } else {
      loading_more.value = true;
    }
    return gen;
  };

  const finish_list_request = (gen: number, mode: "replace" | "append") => {
    if (gen !== list_generation) return false;
    if (mode === "replace") loading.value = false;
    else loading_more.value = false;
    return true;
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
      Message.warning("请先选择一首歌曲哦");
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
    query,
    page,
    page_size,
    total,
    loading,
    loading_more,
    has_more,
    replace_music_list,
    append_music_list,
    begin_list_request,
    finish_list_request,
    select_music,
    adjacent_music,
    is_playing,
    set_is_playing,
    continue_play,
    play,
    stop,
  };
});
