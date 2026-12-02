use std::env;
use std::fs;
use std::path::PathBuf;

pub fn create_game_desktop_shortcut(game_id: &str, game_title: &str) -> Result<String, String> {
    let clean_id = game_id.trim();
    if clean_id.is_empty() {
        return Err("No active game ID detected to create a shortcut.".to_string());
    }

    let clean_title = if game_title.trim().is_empty() {
        "Amazon Luna Game"
    } else {
        game_title.trim()
    };

    let slug: String = clean_title
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string();

    let slug = if slug.is_empty() {
        "game".to_string()
    } else {
        slug
    };

    let apps_dir = applications_dir()?;
    fs::create_dir_all(&apps_dir)
        .map_err(|e| format!("Failed to create applications directory: {e}"))?;

    let exe_path = env::current_exe()
        .map_err(|e| format!("Failed to resolve executable path: {e}"))?;
    let exe_escaped = exe_path.to_string_lossy().replace('"', "\\\"");
    let id_escaped = clean_id.replace('"', "\\\"");

    let desktop_contents = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name={clean_title} (Amazon Luna)\n\
         Comment=Launch {clean_title} directly in Amazon Luna\n\
         Exec=\"{exe_escaped}\" --direct-start \"{id_escaped}\"\n\
         Icon=amazon-luna-tauri\n\
         Terminal=false\n\
         Categories=Game;\n\
         StartupNotify=true\n"
    );

    let file_path = apps_dir.join(format!("amazon-luna-{slug}.desktop"));
    fs::write(&file_path, desktop_contents)
        .map_err(|e| format!("Failed to write desktop shortcut: {e}"))?;

    Ok(file_path.to_string_lossy().to_string())
}

fn applications_dir() -> Result<PathBuf, String> {
    if let Ok(xdg_data) = env::var("XDG_DATA_HOME") {
        if !xdg_data.is_empty() {
            return Ok(PathBuf::from(xdg_data).join("applications"));
        }
    }
    let home = env::var("HOME").map_err(|_| "HOME environment variable is not set".to_string())?;
    Ok(PathBuf::from(home).join(".local/share/applications"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_game_id() {
        let res = create_game_desktop_shortcut("   ", "Test Game");
        assert!(res.is_err());
    }
}
