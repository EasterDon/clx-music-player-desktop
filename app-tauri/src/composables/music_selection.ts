import { computed, reactive } from "vue";
import { message } from "ant-design-vue";
import { get_app_info, get_music_lyrics } from "@/api";
import { use_config_store } from "@/store/config";
import { use_music_store } from "@/store/player";

/**
 * 选曲与软件信息加载：拉歌词、更新 loading 标记；不自动播放。
 * 曲库列表由 `use_filtered_music_list` 负责分页拉取。
 */
export const use_music_selection = (
  audio_pause: () => void,
  set_lyrics: (lyrics_string: string) => void,
  reload_music_list: (q?: string) => Promise<void>,
) => {
  const music_store = use_music_store();
  const config_store = use_config_store();

  const music_state = reactive({
    choose: false,
    lyrics: false,
  });

  /** 切歌代数：丢弃过期的歌词响应，避免快速连点串台。 */
  let load_generation = 0;

  const spinning = computed(() => {
    if (!music_state.choose) return false;
    return !music_state.lyrics;
  });

  /**
   * 切换当前曲目：拉歌词并更新子组件；不自动播放，需用户点播放。
   */
  const set_current_music = async (music: MusicListItem) => {
    if (music_store.current_music && music_store.current_music.id === music.id) {
      return void 0;
    }
    const gen = ++load_generation;
    music_state.choose = true;
    music_state.lyrics = false;
    // 切歌时只暂停，不重置歌词位移，避免上一首歌词先跳到顶部。
    audio_pause();
    music_store.select_music(music);
    try {
      const lyrics_string = await get_music_lyrics(music.id);
      if (gen !== load_generation) return void 0;
      set_lyrics(lyrics_string);
      music_state.lyrics = true;
    } catch (err) {
      if (gen !== load_generation) return void 0;
      // 失败则结束 loading，避免转圈卡住。
      music_state.choose = false;
      music_state.lyrics = false;
      if (err instanceof Error) {
        message.error(err.message);
        return void 0;
      }
      message.error("请求似乎出错了哦");
    }
  };

  const init_music_list = async () => {
    await reload_music_list("");
  };

  const init_app_info = async () => {
    const app_info = await get_app_info();
    Object.assign(config_store.app_info, app_info);
  };

  return {
    spinning,
    set_current_music,
    init_music_list,
    init_app_info,
  };
};
