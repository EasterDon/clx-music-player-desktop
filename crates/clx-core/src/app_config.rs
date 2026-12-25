use std::path::PathBuf;

const CONFIG_FILE: &str = "config.ini";
const KEY_LOAD_BY_ADMINISTRATOR: &str = "loadByAdministrator";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppConfig {
    pub launch_as_administrator: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            launch_as_administrator: false,
        }
    }
}

pub fn config_path() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir());
    base.join("clx-gpui")
}

fn config_file() -> PathBuf {
    config_path().join(CONFIG_FILE)
}

fn strip_bom(s: &str) -> &str {
    s.strip_prefix('\u{feff}').unwrap_or(s)
}

fn parse_bool(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" => Some(true),
        "false" | "0" | "no" => Some(false),
        _ => None,
    }
}

fn parse_ini(content: &str) -> AppConfig {
    let mut launch_as_administrator = false;
    for line in strip_bom(content).lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if strip_bom(key.trim()) == KEY_LOAD_BY_ADMINISTRATOR {
            if let Some(v) = parse_bool(value) {
                launch_as_administrator = v;
            }
        }
    }
    AppConfig {
        launch_as_administrator,
    }
}

fn format_ini(config: &AppConfig) -> String {
    format!(
        "; 一梦音乐播放器本地配置\r\n{KEY_LOAD_BY_ADMINISTRATOR}={}\r\n",
        config.launch_as_administrator
    )
}

pub fn load() -> AppConfig {
    let path = config_file();
    let Ok(data) = std::fs::read_to_string(&path) else {
        return AppConfig::default();
    };
    parse_ini(&data)
}

pub fn ensure_exists() -> Result<(), String> {
    if config_file().is_file() {
        return Ok(());
    }
    save(&AppConfig::default())
}

pub fn save(config: &AppConfig) -> Result<(), String> {
    let dir = config_path();
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建配置目录失败: {e}"))?;
    std::fs::write(config_file(), format_ini(config)).map_err(|e| format!("写入配置失败: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(prefix: &str) -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("clock")
                .as_nanos();
            let path = std::env::temp_dir().join(format!("{prefix}-{nanos}"));
            fs::create_dir_all(&path).expect("temp dir");
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn parse_ini_bool_true_variants() {
        for raw in ["true", "TRUE", "1", "yes", "Yes", "  yes  "] {
            let cfg = parse_ini(&format!("loadByAdministrator={raw}\n"));
            assert!(cfg.launch_as_administrator, "expected true for {raw:?}");
        }
    }

    #[test]
    fn parse_ini_bool_false_variants() {
        for raw in ["false", "FALSE", "0", "no", "No"] {
            let cfg = parse_ini(&format!("loadByAdministrator={raw}\n"));
            assert!(!cfg.launch_as_administrator, "expected false for {raw:?}");
        }
    }

    #[test]
    fn parse_ini_ignores_comments_blank_lines_and_unknown_keys() {
        let cfg = parse_ini("; comment\n\n# also\nother=1\nloadByAdministrator=yes\n");
        assert!(cfg.launch_as_administrator);
    }

    #[test]
    fn parse_ini_strips_bom_and_defaults_on_invalid_bool() {
        let with_bom = parse_ini("\u{feff}loadByAdministrator=true\n");
        assert!(with_bom.launch_as_administrator);

        let invalid = parse_ini("loadByAdministrator=maybe\n");
        assert!(!invalid.launch_as_administrator);

        let missing = parse_ini("");
        assert_eq!(missing, AppConfig::default());
    }

    #[test]
    fn format_ini_round_trips_through_parse() {
        for flag in [true, false] {
            let original = AppConfig {
                launch_as_administrator: flag,
            };
            let text = format_ini(&original);
            assert!(
                text.contains("loadByAdministrator="),
                "ini missing key: {text}"
            );
            assert_eq!(parse_ini(&text), original);
        }
    }

    #[test]
    fn save_and_load_use_localappdata_config_dir() {
        let tmp = TempDir::new("clx-core-config");
        // Rust 2024：环境变量变更需 unsafe；仅测试隔离用。
        let previous = std::env::var_os("LOCALAPPDATA");
        unsafe {
            std::env::set_var("LOCALAPPDATA", &tmp.0);
        }

        let written = AppConfig {
            launch_as_administrator: true,
        };
        save(&written).expect("save");
        let loaded = load();
        assert_eq!(loaded, written);

        let path = tmp.0.join("clx-gpui").join("config.ini");
        assert!(path.is_file(), "config file should exist at {path:?}");
        let disk = fs::read_to_string(&path).expect("read config");
        assert!(disk.contains("loadByAdministrator=true"));

        match previous {
            Some(v) => unsafe { std::env::set_var("LOCALAPPDATA", v) },
            None => unsafe { std::env::remove_var("LOCALAPPDATA") },
        }
    }
}
