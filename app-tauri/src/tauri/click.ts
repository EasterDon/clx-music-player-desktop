import { invoke } from "@tauri-apps/api/core";

/** 将谱面字符（含和弦）一次发给 Rust，减少多次 IPC。 */
export const click = async (music_chars: string) => {
  const keys = Array.from(music_chars);
  if (keys.length === 0) return;
  await invoke("click_keys", { keys });
};
