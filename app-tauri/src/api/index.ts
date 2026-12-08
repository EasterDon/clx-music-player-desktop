import { fetch } from "@tauri-apps/plugin-http";
import { app_url, base_url, music_url } from "@/config";

/**
 * 统一解析 JSON，并在 HTTP 非成功时抛出可读错误，避免把 HTML 错页当 JSON 解析。
 */
const fetch_json = async <T>(url: string): Promise<T> => {
  if (!base_url) {
    throw new Error(
      "未配置服务器地址：请在项目根目录 .env 中设置 CLX_BASE_URL（参考 .env.example）",
    );
  }
  const response = await fetch(url);
  const text = await response.text();
  if (!response.ok) {
    let detail = text.slice(0, 160);
    try {
      const parsed = JSON.parse(text) as Api_Error;
      if (parsed?.error) {
        detail = parsed.error;
      }
    } catch {
      /* 保留原文片段 */
    }
    throw new Error(
      `请求失败 ${response.status} ${response.statusText}：${detail}`,
    );
  }
  try {
    return JSON.parse(text) as T;
  } catch {
    throw new Error("响应不是合法 JSON");
  }
};

export const get_music_list = async (
  query: MusicListQuery = {},
): Promise<MusicListPage> => {
  const params = new URLSearchParams();
  if (query.page !== undefined) params.set("page", String(query.page));
  if (query.page_size !== undefined) {
    params.set("page_size", String(query.page_size));
  }
  if (query.q !== undefined && query.q.trim() !== "") {
    params.set("q", query.q.trim());
  }
  const qs = params.toString();
  const url = qs ? `${music_url}?${qs}` : music_url;
  const res = await fetch_json<Api_Envelope<MusicListPage>>(url);
  return res.data;
};

export const get_music_notation = async (
  music_id: number,
): Promise<MusicChars> => {
  const res = await fetch_json<Api_Envelope<MusicChars>>(
    `${music_url}/${music_id}/notation`,
  );
  return res.data;
};

/** 歌词为纯文本，由前端解析时间轴 */
export const get_music_lyrics = async (music_id: number): Promise<string> => {
  const res = await fetch_json<Api_Envelope<string>>(
    `${music_url}/${music_id}/lyrics`,
  );
  return res.data;
};

export const get_app_info = async (): Promise<App_Info> => {
  const res = await fetch_json<Api_Envelope<App_Info>>(`${app_url}`);
  return res.data;
};
