use std::env;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub direct_start: Option<String>,
    pub disable_rpc: bool,
    pub spoof_chromeos: bool,
    pub spoof_windows: bool,
    pub user_agent: Option<String>,
    pub force_fullscreen: Option<bool>,
    pub safe_gpu: bool,
    pub experimental_gpu: bool,
    pub resolution_width: Option<u32>,
    pub resolution_height: Option<u32>,
    pub refresh_rate: Option<u32>,
    pub is_steam_deck: bool,
}

impl AppConfig {
    pub fn from_args_and_env<I, S>(args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut cfg = Self {
            direct_start: env::var("LUNA_DIRECT_START_ID").ok().filter(|s| !s.is_empty()),
            disable_rpc: env_flag("LUNA_DISABLE_RPC"),
            spoof_chromeos: false,
            spoof_windows: false,
            user_agent: env::var("LUNA_USER_AGENT").ok().filter(|s| !s.is_empty()),
            force_fullscreen: None,
            safe_gpu: env_flag("LUNA_SAFE_GPU"),
            experimental_gpu: env_flag("LUNA_ENABLE_EXPERIMENTAL_GPU_FLAGS"),
            resolution_width: env_u32("LUNA_RESOLUTION_WIDTH"),
            resolution_height: env_u32("LUNA_RESOLUTION_HEIGHT"),
            refresh_rate: env_u32("LUNA_REFRESH_RATE"),
            is_steam_deck: detect_steam_deck(),
        };

        let mut iter = args.into_iter().skip(1);
        while let Some(arg) = iter.next() {
            let a = arg.as_ref();
            if let Some(val) = a.strip_prefix("--direct-start=") {
                if !val.is_empty() {
                    cfg.direct_start = Some(val.to_string());
                }
            } else if a == "--direct-start" {
                if let Some(val) = iter.next() {
                    cfg.direct_start = Some(val.as_ref().to_string());
                }
            } else if a == "--disable-rpc" {
                cfg.disable_rpc = true;
            } else if a == "--spoof-chromeos" {
                cfg.spoof_chromeos = true;
            } else if a == "--spoof-windows" {
                cfg.spoof_windows = true;
            } else if let Some(val) = a.strip_prefix("--user-agent=") {
                if !val.is_empty() {
                    cfg.user_agent = Some(val.to_string());
                }
            } else if a == "--user-agent" {
                if let Some(val) = iter.next() {
                    cfg.user_agent = Some(val.as_ref().to_string());
                }
            } else if a == "--fullscreen" {
                cfg.force_fullscreen = Some(true);
            } else if a == "--windowed" {
                cfg.force_fullscreen = Some(false);
            } else if a == "--safe-gpu" || a == "--disable-gpu" {
                cfg.safe_gpu = true;
            }
        }

        cfg
    }

    pub fn resolve_target_url(&self) -> String {
        match &self.direct_start {
            Some(id) if id.starts_with("https://") || id.starts_with("http://") => id.clone(),
            Some(id) => format!("https://luna.amazon.com/game/{}", id.trim_start_matches('/')),
            None => "https://luna.amazon.com".to_string(),
        }
    }

    pub fn resolve_user_agent(&self) -> String {
        if let Some(ua) = &self.user_agent {
            return ua.clone();
        }
        if self.spoof_chromeos {
            return "Mozilla/5.0 (X11; CrOS x86_64 14541.0.0) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36".to_string();
        }
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36".to_string()
    }
}

pub fn maybe_print_help_or_version() -> bool {
    let args: Vec<String> = env::args().collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!(
            "Amazon Luna Tauri v{}\n\n\
            USAGE:\n  amazon-luna-tauri [OPTIONS]\n\n\
            OPTIONS:\n  \
              --direct-start <id>     Launch directly into a game by Luna ID or URL\n  \
              --disable-rpc           Disable Discord Rich Presence\n  \
              --spoof-chromeos        Use a ChromeOS User-Agent\n  \
              --spoof-windows         Use a Windows User-Agent\n  \
              --user-agent <ua>       Use a custom User-Agent string\n  \
              --fullscreen            Start in fullscreen mode\n  \
              --windowed              Start in windowed mode\n  \
              --safe-gpu              Disable DMA-BUF/experimental GPU paths\n  \
              -h, --help              Print help\n  \
              -v, --version           Print version\n\n\
            ENVIRONMENT:\n  \
              LUNA_DIRECT_START_ID    Same as --direct-start\n  \
              LUNA_DISABLE_RPC=1      Same as --disable-rpc\n  \
              LUNA_RESOLUTION_WIDTH   Override reported screen width (px)\n  \
              LUNA_RESOLUTION_HEIGHT  Override reported screen height (px)\n  \
              LUNA_REFRESH_RATE       Override reported refresh rate (Hz)\n  \
              LUNA_SAFE_GPU=1         Disable DMA-BUF renderer fallback",
            env!("CARGO_PKG_VERSION")
        );
        return true;
    }
    if args.iter().any(|a| a == "--version" || a == "-v") {
        println!("amazon-luna-tauri {}", env!("CARGO_PKG_VERSION"));
        return true;
    }
    false
}

fn env_flag(name: &str) -> bool {
    matches!(
        env::var(name).as_deref(),
        Ok("1") | Ok("true") | Ok("TRUE") | Ok("yes")
    )
}

fn env_u32(name: &str) -> Option<u32> {
    env::var(name).ok().and_then(|v| v.parse::<u32>().ok())
}

fn detect_steam_deck() -> bool {
    env_flag("SteamDeck")
        || env::var("GAMESCOPE_WAYLAND_DISPLAY").is_ok()
        || env::var("XDG_CURRENT_DESKTOP")
            .map(|v| v.eq_ignore_ascii_case("gamescope"))
            .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cli_flags_and_urls() {
        let cfg = AppConfig::from_args_and_env([
            "amazon-luna-tauri",
            "--direct-start",
            "fortnite/B09ABC",
            "--disable-rpc",
            "--spoof-windows",
            "--fullscreen",
        ]);
        assert_eq!(cfg.direct_start.as_deref(), Some("fortnite/B09ABC"));
        assert!(cfg.disable_rpc);
        assert!(cfg.spoof_windows);
        assert_eq!(cfg.force_fullscreen, Some(true));
        assert_eq!(
            cfg.resolve_target_url(),
            "https://luna.amazon.com/game/fortnite/B09ABC"
        );
        assert!(cfg.resolve_user_agent().contains("Windows NT 10.0"));
    }

    #[test]
    fn default_url_and_chromeos_ua() {
        let cfg = AppConfig::from_args_and_env(["amazon-luna-tauri", "--spoof-chromeos"]);
        assert_eq!(cfg.resolve_target_url(), "https://luna.amazon.com");
        assert!(cfg.resolve_user_agent().contains("CrOS"));
    }
}
