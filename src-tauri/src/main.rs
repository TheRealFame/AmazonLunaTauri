#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use amazon_luna_tauri_lib::cli::{maybe_print_help_or_version, AppConfig};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[cfg(target_os = "linux")]
fn ensure_system_gstreamer_env() {
    use std::os::unix::process::CommandExt;

    if env::var_os("LUNA_GST_ENV_APPLIED").is_some() {
        return;
    }
    let sys_lib = Path::new("/usr/lib/x86_64-linux-gnu");
    let sys_gst = sys_lib.join("gstreamer-1.0");
    let local_gst = Path::new("/usr/local/lib/x86_64-linux-gnu/libgstreamer-1.0.so.0");

    if sys_gst.is_dir() && local_gst.exists() {
        let sys_lib_str = sys_lib.to_string_lossy();
        let cur_ld = env::var("LD_LIBRARY_PATH").unwrap_or_default();
        let new_ld = if cur_ld.is_empty() {
            sys_lib_str.to_string()
        } else if !cur_ld.split(':').any(|p| p == sys_lib_str.as_ref()) {
            format!("{sys_lib_str}:{cur_ld}")
        } else {
            cur_ld
        };
        env::set_var("LD_LIBRARY_PATH", new_ld);
        if env::var_os("GST_PLUGIN_SYSTEM_PATH_1_0").is_none() {
            env::set_var("GST_PLUGIN_SYSTEM_PATH_1_0", &sys_gst);
        }
        env::set_var("LUNA_GST_ENV_APPLIED", "1");

        if let Ok(exe) = env::current_exe() {
            let mut cmd = std::process::Command::new(exe);
            cmd.args(env::args_os().skip(1));
            let _ = cmd.exec();
        }
    }
}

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

    #[cfg(target_os = "linux")]
    ensure_system_gstreamer_env();

    let config = AppConfig::from_args_and_env(env::args());
    let marker = configure_linux_graphics_env(&config);

    amazon_luna_tauri_lib::run(config, marker);
}
