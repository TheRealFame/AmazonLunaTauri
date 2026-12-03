'use strict';

const fs = require('fs');
const os = require('os');
const path = require('path');

function applicationsDir() {
  if (process.env.XDG_DATA_HOME) {
    return path.join(process.env.XDG_DATA_HOME, 'applications');
  }
  return path.join(os.homedir(), '.local/share/applications');
}

function createGameDesktopShortcut(gameId, gameTitle) {
  const cleanId = String(gameId || '').trim();
  if (!cleanId) {
    throw new Error('No active game ID detected to create a shortcut.');
  }

  const cleanTitle = String(gameTitle || '').trim() || 'Amazon Luna Game';
  const slug =
    cleanTitle
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, '-')
      .replace(/^-+|-+$/g, '') || 'game';

  const appsDir = applicationsDir();
  fs.mkdirSync(appsDir, { recursive: true });

  const execCmd = process.env.APPIMAGE
    ? `"${process.env.APPIMAGE.replace(/"/g, '\\"')}"`
    : `"${process.execPath.replace(/"/g, '\\"')}"`;
  const idEscaped = cleanId.replace(/"/g, '\\"');

  const content = `[Desktop Entry]
Type=Application
Name=${cleanTitle} (Amazon Luna)
Comment=Launch ${cleanTitle} directly in Amazon Luna
Exec=${execCmd} --direct-start "${idEscaped}"
Icon=amazon-luna-tauri
Terminal=false
Categories=Game;
StartupNotify=true
`;

  const filePath = path.join(appsDir, `amazon-luna-${slug}.desktop`);
  fs.writeFileSync(filePath, content, 'utf8');
  return filePath;
}

module.exports = { createGameDesktopShortcut };
