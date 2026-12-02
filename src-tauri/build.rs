fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new().app_manifest(
            tauri_build::AppManifest::new().commands(&[
                "toggle_fullscreen",
                "navigate_home",
                "toggle_devtools",
                "exit_app",
                "create_desktop_shortcut",
                "update_session_state",
            ]),
        ),
    )
    .expect("failed to run tauri-build");
}
