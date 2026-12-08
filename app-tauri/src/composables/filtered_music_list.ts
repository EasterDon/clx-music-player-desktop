import { onBeforeUnmount, ref } from "vue";
import { message } from "ant-design-vue";
import { get_music_list } from "@/api";
import { use_music_store } from "@/store/player";

const SEARCH_DEBOUNCE_MS = 300;
const SCROLL_LOAD_THRESHOLD_PX = 120;

/**
 * 曲库：服务端搜索 + 触底拼接。展示列表即 store 中已加载段。
 */
export const use_filtered_music_list = () => {
  const music_store = use_music_store();
  const filter_draft = ref("");
  let debounce_timer: ReturnType<typeof setTimeout> | null = null;
  /** 同一页 in-flight 去重 */
  let inflight_key: string | null = null;
  let inflight: Promise<void> | null = null;

  const request_key = (page: number, q: string) =>
    `${q}\0${page}\0${music_store.page_size}`;

  const fetch_page = async (opts: {
    page: number;
    q: string;
    mode: "replace" | "append";
  }) => {
    const key = request_key(opts.page, opts.q);
    if (inflight_key === key && inflight) {
      return inflight;
    }

    const gen = music_store.begin_list_request(opts.mode);
    const run = (async () => {
      try {
        const page_data = await get_music_list({
          page: opts.page,
          page_size: music_store.page_size,
          q: opts.q || undefined,
        });
        if (!music_store.finish_list_request(gen, opts.mode)) return;
        if (opts.mode === "replace") {
          music_store.query = opts.q;
          music_store.replace_music_list(page_data);
        } else {
          music_store.append_music_list(page_data);
        }
      } catch (err) {
        if (!music_store.finish_list_request(gen, opts.mode)) return;
        const text =
          err instanceof Error ? err.message : "歌曲列表请求失败";
        message.error(text);
      } finally {
        if (inflight_key === key) {
          inflight_key = null;
          inflight = null;
        }
      }
    })();

    inflight_key = key;
    inflight = run;
    return run;
  };

  const reload_from_start = async (q = "") => {
    await fetch_page({ page: 1, q: q.trim(), mode: "replace" });
  };

  const load_more = async () => {
    if (
      music_store.loading ||
      music_store.loading_more ||
      !music_store.has_more
    ) {
      return;
    }
    await fetch_page({
      page: music_store.page + 1,
      q: music_store.query,
      mode: "append",
    });
  };

  const schedule_search = (raw: string) => {
    filter_draft.value = raw;
    if (debounce_timer) clearTimeout(debounce_timer);
    debounce_timer = setTimeout(() => {
      void reload_from_start(filter_draft.value);
    }, SEARCH_DEBOUNCE_MS);
  };

  const on_music_filter = (value: string) => {
    schedule_search(value ?? "");
  };

  const on_list_scroll = (e: Event) => {
    const el = e.target as HTMLElement | null;
    if (!el) return;
    const remaining = el.scrollHeight - el.scrollTop - el.clientHeight;
    if (remaining <= SCROLL_LOAD_THRESHOLD_PX) {
      void load_more();
    }
  };

  onBeforeUnmount(() => {
    if (debounce_timer) clearTimeout(debounce_timer);
  });

  return {
    music_list_display: music_store.music_list,
    loading: music_store.loading,
    loading_more: music_store.loading_more,
    on_music_filter,
    on_list_scroll,
    reload_from_start,
    load_more,
  };
};
