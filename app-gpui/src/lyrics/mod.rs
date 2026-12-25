#[derive(Clone, Debug)]
pub struct LyricLine {
    pub time: f64,
    pub content: String,
}

fn parse_tag_time(inner: &str) -> Option<f64> {
    let mut parts = inner.split(':');
    let mm: i32 = parts.next()?.parse().ok()?;
    let rest = parts.next()?;
    let (ss, xx) = if let Some((a, b)) = rest.split_once('.') {
        (a.parse::<i32>().ok()?, b.parse::<i32>().unwrap_or(0))
    } else {
        (rest.parse::<i32>().ok()?, 0)
    };
    Some(f64::from(mm * 60 + ss) + f64::from(xx) / 100.0)
}

fn strip_tags(line: &str) -> String {
    let mut r = line.to_string();
    loop {
        let Some(a) = r.find('[') else { break };
        let Some(b) = r[a..].find(']') else { break };
        let inner = &r[a + 1..a + b];
        if parse_tag_time(inner).is_some() {
            r.replace_range(a..a + b + 1, "");
        } else {
            break;
        }
    }
    r.trim().to_string()
}

fn tag_times_in_line(line: &str) -> Vec<f64> {
    let mut times = Vec::new();
    let mut i = 0usize;
    while i < line.len() {
        let Some(rel) = line[i..].find('[') else {
            break;
        };
        let s = i + rel;
        let Some(rel2) = line[s + 1..].find(']') else {
            break;
        };
        let inner = &line[s + 1..s + 1 + rel2];
        if let Some(t) = parse_tag_time(inner) {
            times.push(t);
        }
        i = s + 1 + rel2 + 1;
    }
    times
}

pub fn parse_lrc_text(raw: &str) -> Vec<LyricLine> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let content = strip_tags(line);
        if content.is_empty() {
            continue;
        }
        for time in tag_times_in_line(line) {
            out.push(LyricLine {
                time,
                content: content.clone(),
            });
        }
    }
    out
}

/// 二分：最大的 i 满足 lines[i].time <= time；尚未到首句则 None。
fn binary_search_lyric_index(lines: &[LyricLine], time: f64) -> Option<usize> {
    let mut lo = 0usize;
    let mut hi = lines.len();
    while lo < hi {
        let mid = (lo + hi) / 2;
        if lines[mid].time <= time {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo.checked_sub(1)
}

/// 按播放时间定位歌词行。顺播时从 `from_index` 向前推进；回退/seek 时用二分。
pub fn lyric_index_at_time_from(
    lines: &[LyricLine],
    time: f64,
    from_index: usize,
) -> Option<usize> {
    if lines.is_empty() {
        return None;
    }

    let start = from_index.min(lines.len() - 1);
    if time < lines[start].time {
        return binary_search_lyric_index(lines, time);
    }

    let mut i = start;
    while i + 1 < lines.len() && time >= lines[i + 1].time {
        i += 1;
    }
    Some(i)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_lrc_basic() {
        let lines = parse_lrc_text("[00:01.00]hello\n[00:02.00]world");
        assert_eq!(lines.len(), 2);
        assert!((lines[0].time - 1.0).abs() < f64::EPSILON);
        assert_eq!(lines[0].content, "hello");
        assert!((lines[1].time - 2.0).abs() < f64::EPSILON);
        assert_eq!(lines[1].content, "world");
    }

    #[test]
    fn parse_lrc_skips_blank_and_non_timed_lines() {
        let lines = parse_lrc_text("[ti:song]\n\n[00:01.50]keep\nplain text\n");
        assert_eq!(lines.len(), 1);
        assert!((lines[0].time - 1.5).abs() < f64::EPSILON);
        assert_eq!(lines[0].content, "keep");
    }

    #[test]
    fn parse_lrc_empty_input_yields_no_lines() {
        assert!(parse_lrc_text("").is_empty());
        assert!(parse_lrc_text("\n\n").is_empty());
    }

    #[test]
    fn lyric_index_at_time_picks_active_line() {
        let lines = parse_lrc_text("[00:00.00]a\n[00:05.00]b\n[00:10.00]c");
        assert_eq!(lyric_index_at_time_from(&lines, 5.5, 0), Some(1));
    }

    #[test]
    fn lyric_index_forward_and_seek_back() {
        let lines = parse_lrc_text("[00:00.00]a\n[00:05.00]b\n[00:10.00]c");
        assert_eq!(lyric_index_at_time_from(&lines, 10.5, 1), Some(2));
        assert_eq!(lyric_index_at_time_from(&lines, 1.0, 2), Some(0));
        assert_eq!(lyric_index_at_time_from(&lines, -1.0, 0), None);
    }

    #[test]
    fn lyric_index_empty_lines_is_none() {
        assert_eq!(lyric_index_at_time_from(&[], 1.0, 0), None);
    }
}
