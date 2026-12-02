pub mod cli;
pub mod discord_rpc;
pub mod inject;
pub mod shortcuts;

use std::sync::Mutex;
use tauri::{
    webview::{NewWindowResponse, PageLoadEvent},
    AppHandle, Manager, State, Url, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_opener::OpenerExt;

use cli::AppConfig;
use discord_rpc::DiscordRpcHandle;

pub struct AppState {
    pub config: AppConfig,
    pub rpc: DiscordRpcHandle,
    pub session: Mutex<SessionState>,
}

#[derive(Default)]
pub struct SessionState {
    pub in_game: bool,
    pub auto_fullscreen_active: bool,
}

fn is_allowed_in_app_host(host: &str) -> bool {
    let h = host.to_ascii_lowercase();
    let allowed_suffixes = [
        "amazon.com",
        "amazon.co.uk",
        "amazon.de",
        "amazon.ca",
        "amazon.fr",
        "amazon.it",
        "amazon.es",
        "amazon.co.jp",
        "twitch.tv",
        "ubisoft.com",
        "ubi.com",
        "epicgames.com",
        "gog.com",
        "ea.com",
        "origin.com",
        "login.live.com",
        "microsoftonline.com",
        "accounts.google.com",
        "cloudfront.net",
    ];
    allowed_suffixes
        .iter()
        .any(|suffix| h == *suffix || h.ends_with(&format!(".{suffix}")))
}

#[tauri::command]
fn toggle_fullscreen(app: AppHandle, state: State<'_, AppState>) {
    if let Some(win) = app.get_webview_window("main") {
        let current = win.is_fullscreen().unwrap_or(false);
        let _ = win.set_fullscreen(!current);
        if let Ok(mut s) = state.session.lock() {
            s.auto_fullscreen_active = false;
        }
    }
}

#[tauri::command]
fn navigate_home(app: AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        if let Ok(url) = Url::parse("https://luna.amazon.com") {
            let _ = win.navigate(url);
        }
    }
}

#[tauri::command]
fn toggle_devtools(app: AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        if win.is_devtools_open() {
            win.close_devtools();
        } else {
            win.open_devtools();
        }
    }
}

#[tauri::command]
fn exit_app(app: AppHandle, state: State<'_, AppState>) {
    state.rpc.shutdown();
    app.exit(0);
}

#[tauri::command]
fn create_desktop_shortcut(game_id: String, game_title: String) -> Result<String, String> {
    shortcuts::create_game_desktop_shortcut(&game_id, &game_title)
}

#[tauri::command]
fn update_session_state(
    app: AppHandle,
    state: State<'_, AppState>,
    game_title: Option<String>,
    in_game: bool,
) {
    state.rpc.update(game_title, in_game);

    let force_fs = state.config.force_fullscreen;
    let is_deck = state.config.is_steam_deck;

    if let Ok(mut s) = state.session.lock() {
        if in_game && !s.in_game {
            s.in_game = true;
            if force_fs != Some(false) {
                if let Some(win) = app.get_webview_window("main") {
                    if !win.is_fullscreen().unwrap_or(false) {
                        let _ = win.set_fullscreen(true);
                        s.auto_fullscreen_active = true;
                    }
                }
            }
        } else if !in_game && s.in_game {
            s.in_game = false;
            if s.auto_fullscreen_active && force_fs != Some(true) && !is_deck {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.set_fullscreen(false);
                }
                s.auto_fullscreen_active = false;
            }
        }
    }
}

pub fn run(config: AppConfig, gpu_marker_path: Option<std::path::PathBuf>) {
    let target_url = config.resolve_target_url();
    let user_agent = config.resolve_user_agent();
    let init_script = inject::build_init_script(&config);
    let start_fullscreen = config.force_fullscreen.unwrap_or(config.is_steam_deck);
    let rpc = DiscordRpcHandle::start(config.disable_rpc);

    let app_state = AppState {
        config,
        rpc,
        session: Mutex::new(SessionState::default()),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            let incoming = AppConfig::from_args_and_env(argv);
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.unminimize();
                let _ = win.set_focus();
                if incoming.direct_start.is_some() {
                    if let Ok(url) = Url::parse(&incoming.resolve_target_url()) {
                        let _ = win.navigate(url);
                    }
                }
            }
        }))
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            toggle_fullscreen,
            navigate_home,
            toggle_devtools,
            exit_app,
            create_desktop_shortcut,
            update_session_state,
        ])
        .setup(move |app| {
            let parsed_url = Url::parse(&target_url)
                .unwrap_or_else(|_| Url::parse("https://luna.amazon.com").unwrap());

            let app_handle_nav = app.handle().clone();
            let app_handle_win = app.handle().clone();

            let builder = WebviewWindowBuilder::new(app, "main", WebviewUrl::External(parsed_url))
                .title("Amazon Luna")
                .inner_size(1280.0, 720.0)
                .min_inner_size(800.0, 600.0)
                .fullscreen(start_fullscreen)
                .user_agent(&user_agent)
                .initialization_script(&init_script)
                .on_navigation(move |url| {
                    if std::env::var("LUNA_DEBUG").as_deref() == Ok("1") {
                        eprintln!("[luna-nav] {}", url);
                    }
                    if url.scheme() == "about" || url.scheme() == "blob" || url.scheme() == "data" {
                        return true;
                    }
                    if let Some(host) = url.host_str() {
                        if is_allowed_in_app_host(host) {
                            return true;
                        }
                    }
                    let _ = app_handle_nav.opener().open_url(url.as_str(), None::<&str>);
                    false
                })
                .on_document_title_changed(|_win, title| {
                    if std::env::var("LUNA_DEBUG").as_deref() == Ok("1") {
                        eprintln!("[luna-doc-title] {title}");
                    }
                })
                .on_page_load(|_webview, payload| {
                    if std::env::var("LUNA_DEBUG").as_deref() == Ok("1") {
                        let ev = match payload.event() {
                            PageLoadEvent::Started => "started",
                            PageLoadEvent::Finished => "finished",
                        };
                        eprintln!("[luna-load] {ev}: {}", payload.url());
                    }
                })
                .on_new_window(move |url, _features| {
                    if let Some(host) = url.host_str() {
                        if is_allowed_in_app_host(host) {
                            return NewWindowResponse::Allow;
                        }
                    }
                    let _ = app_handle_win.opener().open_url(url.as_str(), None::<&str>);
                    NewWindowResponse::Deny
                });

            let main_win = builder.build()?;

            #[cfg(target_os = "linux")]
            {
                use webkit2gtk::{SettingsExt, WebViewExt};
                let _ = main_win.with_webview(|platform_wv| {
                    let wv = platform_wv.inner();
                    if let Some(settings) = wv.settings() {
                        settings.set_enable_webrtc(true);
                        settings.set_enable_media_stream(true);
                        settings.set_enable_mediasource(true);
                        settings.set_media_playback_requires_user_gesture(false);
                        settings.set_enable_webgl(true);
                        settings.set_javascript_can_access_clipboard(true);
                    }
                });
            }

            // Clear GPU crash-recovery marker once window initializes successfully
            if let Some(marker) = gpu_marker_path {
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(4));
                    let _ = std::fs::remove_file(marker);
                });
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Amazon Luna Tauri");
}
