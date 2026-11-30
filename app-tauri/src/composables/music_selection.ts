import { computed, reactive } from "vue";
import { message } from "ant-design-vue";
import { get_app_info, get_music_lyrics, get_music_list } from "@/api";
import { use_config_store } from "@/store/config";
import { use_music_store } from "@/store/player";

/**
 * 选曲与曲库/软件信息加载：拉歌词、更新 loading 标记；不自动播放。
 */
export const use_music_selection = (
  audio_pause: () => void,
  set_lyrics: (lyrics_string: string) => void,
) => {
  const music_store = use_music_store();
  const config_store = use_config_store();

  const music_state = reactive({
    choose: false,
    lyrics: false,
    script: true,
  });

  const spinning = computed(() => {
    if (!music_state.choose) return false;
    return !(music_state.lyrics && music_state.script);
  });

  /**
   * 切换当前曲目：拉歌词并更新子组件；不自动播放，需用户点播放。
   * script 标记预留给后续谱面相关流程（与全局 loading 条件一致）。
   */
  const set_current_music = async (music: MusicListItem) => {
    music_state.choose = true;
    music_state.lyrics = false;
    if (music_store.current_music && music_store.current_music.id === music.id) {
      return void 0;
    }
    // 切歌时只暂停，不重置歌词位移，避免上一首歌词先跳到顶部。
    audio_pause();
    music_store.current_music = music;
    try {
      const lyrics_string = await get_music_lyrics(music.id);
      set_lyrics(lyrics_string);
      music_state.lyrics = true;
    } catch (err) {
      music_state.lyrics = false;
      if (err instanceof Error) {
        message.error(err.message);
        return void 0;
      }
      message.error("请求似乎出错了哦");
    }
  };

  const init_music_list = async () => {
    const response = await get_music_list();
    music_store.set_music_list(response);
  };

  const init_app_info = async () => {
    const app_info = await get_app_info();
    Object.assign(config_store.app_info, app_info);
  };

  return {
    music_state,
    spinning,
    set_current_music,
    init_music_list,
    init_app_info,
  };
};
