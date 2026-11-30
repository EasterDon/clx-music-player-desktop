/**
 * 每行单独 new 带 /g 的正则做 exec，避免复用同一 RegExp 时 lastIndex 在行间残留。
 * 去掉时间标签后的文案作为该组时间戳共用的 content。
 */
export const parse_lyrics_string = (lyrics_string: string): Lyrics => {
  const string_array = lyrics_string.split("\n");
  const lyrics: Lyrics = [];

  for (const line of string_array) {
    const content = line.replace(/\[(\d+):(\d+)(?:\.(\d+))?\]/g, "").trim();
    const line_tags = /\[(\d+):(\d+)(?:\.(\d+))?\]/g;
    let match: RegExpExecArray | null;
    while ((match = line_tags.exec(line)) !== null) {
      const mm = parseInt(match[1], 10);
      const ss = parseInt(match[2], 10);
      const xx = parseInt(match[3] ?? "0", 10);
      const time = mm * 60 + ss + xx / 100;
      lyrics.push({ time, content });
    }
  }
  return lyrics;
};

/** 二分：最大的 i 满足 lyrics[i].time <= time；若尚未到首句返回 -1。 */
const binary_search_lyric_index = (lyrics: Lyrics, time: number): number => {
  let lo = 0;
  let hi = lyrics.length - 1;
  let ans = -1;
  while (lo <= hi) {
    const mid = (lo + hi) >> 1;
    if (lyrics[mid].time <= time) {
      ans = mid;
      lo = mid + 1;
    } else {
      hi = mid - 1;
    }
  }
  return ans;
};

/**
 * 按播放时间定位歌词行。顺播时从 `from_index` 向前推进；回退/seek 时用二分。
 */
export const find_lyric_index = (
  lyrics: Lyrics,
  time: number,
  from_index = 0,
): number => {
  const n = lyrics.length;
  if (n === 0) return -1;

  const start = Math.max(0, Math.min(from_index, n - 1));
  if (time < lyrics[start].time) {
    return binary_search_lyric_index(lyrics, time);
  }

  let i = start;
  while (i + 1 < n && time >= lyrics[i + 1].time) {
    i += 1;
  }
  return i;
};
