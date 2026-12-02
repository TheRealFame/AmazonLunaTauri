#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use amazon_luna_tauri_lib::cli::{maybe_print_help_or_version, AppConfig};
use std::env;
use std::fs;
use std::path::PathBuf;

fn gpu_crash_marker_path() -> Option<PathBuf> {
    let cache_dir = env::var("XDG_CACHE_HOME")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".cache"))
        })?;
    Some(cache_dir.join("amazon-luna-tauri").join("gpu_init.lock"))
}

fn configure_linux_graphics_env(config: &AppConfig) -> Option<PathBuf> {
    let marker = gpu_crash_marker_path();
    let crashed_previously = marker.as_ref().map(|p| p.exists()).unwrap_or(false);

    if config.safe_gpu || crashed_previously {
        if env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
            env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        }
    } else if config.experimental_gpu {
        if env::var_os("WEBKIT_ENABLE_EXPERIMENTAL_FEATURES").is_none() {
            env::set_var("WEBKIT_ENABLE_EXPERIMENTAL_FEATURES", "1");
        }
    }

    if let Some(ref p) = marker {
        if let Some(parent) = p.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(p, b"init");
    }

    marker
}

fn main() {
    if maybe_print_help_or_version() {
        return;
    }

    let config = AppConfig::from_args_and_env(env::args());
    let marker = configure_linux_graphics_env(&config);

    amazon_luna_tauri_lib::run(config, marker);
}
