import { ref, type Ref } from "vue";

/**
 * 歌词行居中滚动：按真实 offsetTop 计算 translateY，布局未就绪时带重试。
 */
export const use_lyrics_scroll = (
  scroll_ref: Ref<HTMLElement | null | undefined>,
  music_lyrics_ref: Ref<HTMLElement | null | undefined>,
) => {
  const lyric_item_ref_list = ref<HTMLElement[]>([]);
  const lyrics_ready = ref(false);
  const lyrics_no_animate = ref(false);

  const set_lyric_item_ref = (el: Element | null, index: number) => {
    if (!el) return;
    lyric_item_ref_list.value[index] = el as HTMLElement;
  };

  const clear_lyric_item_refs = () => {
    lyric_item_ref_list.value = [];
  };

  /**
   * 基于当前歌词真实 offsetTop/height 计算平移量，避免长歌词（多行）时按固定行高计算产生错位。
   */
  const center_current_lyric = (index: number): boolean => {
    if (!scroll_ref.value || !music_lyrics_ref.value) return false;
    const target = lyric_item_ref_list.value[index];
    if (!target) return false;
    // 隐藏态或未完成布局时，高度可能为 0，此时不做位移计算，避免写入错误 transform。
    if (scroll_ref.value.clientHeight <= 0 || target.clientHeight <= 0) {
      return false;
    }
    const target_center = target.offsetTop + target.clientHeight / 2;
    const new_px = scroll_ref.value.clientHeight / 2 - target_center;
    music_lyrics_ref.value.style.transform = `translateY(${new_px}px)`;
    return true;
  };

  const center_current_lyric_with_retry = (index: number, retry = 30) => {
    const run = (rest: number) => {
      const ok = center_current_lyric(index);
      if (ok) {
        // 再等一帧做第二次校正，确保布局稳定后再显示，避免“先顶上再回中”。
        requestAnimationFrame(() => {
          const stable_ok = center_current_lyric(index);
          if (stable_ok) {
            lyrics_ready.value = true;
            requestAnimationFrame(() => {
              lyrics_no_animate.value = false;
            });
            return;
          }
          if (rest <= 0) {
            lyrics_ready.value = true;
            lyrics_no_animate.value = false;
            return;
          }
          requestAnimationFrame(() => run(rest - 1));
        });
        return;
      }
      if (rest <= 0) {
        // 兜底：避免极端情况下永久隐藏
        lyrics_ready.value = true;
        lyrics_no_animate.value = false;
        return;
      }
      requestAnimationFrame(() => run(rest - 1));
    };
    requestAnimationFrame(() => run(retry));
  };

  const reset_transform_y = () => {
    if (music_lyrics_ref.value) {
      music_lyrics_ref.value.style.transform = "translateY(0px)";
    }
  };

  const prepare_lyrics_display = () => {
    lyrics_ready.value = false;
    lyrics_no_animate.value = true;
    clear_lyric_item_refs();
  };

  return {
    lyric_item_ref_list,
    lyrics_ready,
    lyrics_no_animate,
    set_lyric_item_ref,
    clear_lyric_item_refs,
    center_current_lyric,
    center_current_lyric_with_retry,
    reset_transform_y,
    prepare_lyrics_display,
  };
};
