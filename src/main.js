'use strict';

const fs = require('fs');
const os = require('os');
const path = require('path');
const { app, BrowserWindow, ipcMain, session, shell } = require('electron');

const pkg = require('../package.json');
const { parseConfig, resolveTargetUrl, resolveUserAgent, printHelp } = require('./cli');
const { DiscordRpc } = require('./discordRpc');
const { createGameDesktopShortcut } = require('./shortcuts');

const config = parseConfig(process.argv);

if (config.help) {
  printHelp(pkg.version);
  process.exit(0);
}
if (config.version) {
  console.log(`amazon-luna-tauri ${pkg.version}`);
  process.exit(0);
}

// GPU crash recovery marker & Linux Chromium flags
const cacheBase = process.env.XDG_CACHE_HOME || path.join(os.homedir(), '.cache');
const gpuMarkerDir = path.join(cacheBase, 'amazon-luna-tauri');
const gpuMarkerPath = path.join(gpuMarkerDir, 'gpu_init.lock');
const crashedPreviously = fs.existsSync(gpuMarkerPath);

app.commandLine.appendSwitch('ozone-platform-hint', 'auto');
if (config.safeGpu || crashedPreviously) {
  app.commandLine.appendSwitch('disable-gpu-sandbox');
  app.commandLine.appendSwitch('use-gl', 'angle');
} else {
  app.commandLine.appendSwitch('ignore-gpu-blocklist');
  app.commandLine.appendSwitch('enable-gpu-rasterization');
  app.commandLine.appendSwitch('enable-zero-copy');
  const features = ['VaapiVideoDecodeLinuxGL', 'VaapiVideoDecoder', 'UseOzonePlatform'];
  if (config.experimentalGpu) {
    features.push('Vulkan', 'WebGPU');
  }
  app.commandLine.appendSwitch('enable-features', features.join(','));
}

try {
  fs.mkdirSync(gpuMarkerDir, { recursive: true });
  fs.writeFileSync(gpuMarkerPath, 'init', 'utf8');
} catch {
  // ignore
}

const ALLOWED_HOST_SUFFIXES = [
  'amazon.com',
  'amazon.co.uk',
  'amazon.de',
  'amazon.ca',
  'amazon.fr',
  'amazon.it',
  'amazon.es',
  'amazon.co.jp',
  'twitch.tv',
  'ubisoft.com',
  'ubi.com',
  'epicgames.com',
  'gog.com',
  'ea.com',
  'origin.com',
  'login.live.com',
  'microsoftonline.com',
  'accounts.google.com',
  'cloudfront.net',
];

function isAllowedInAppUrl(rawUrl) {
  try {
    const parsed = new URL(rawUrl);
    if (parsed.protocol === 'about:' || parsed.protocol === 'blob:' || parsed.protocol === 'data:') {
      return true;
    }
    const host = parsed.hostname.toLowerCase();
    return ALLOWED_HOST_SUFFIXES.some(
      (suffix) => host === suffix || host.endsWith(`.${suffix}`)
    );
  } catch {
    return false;
  }
}

let mainWindow = null;
const rpc = new DiscordRpc(config.disableRpc);
const sessionState = {
  inGame: false,
  autoFullscreenActive: false,
};

const gotLock = app.requestSingleInstanceLock();
if (!gotLock) {
  app.quit();
} else {
  app.on('second-instance', (_event, argv) => {
    const incoming = parseConfig(argv);
    if (mainWindow) {
      if (mainWindow.isMinimized()) mainWindow.restore();
      mainWindow.focus();
      if (incoming.directStart) {
        mainWindow.loadURL(resolveTargetUrl(incoming));
      }
    }
  });
}

function createWindow() {
  const startFullscreen =
    config.forceFullscreen !== null ? config.forceFullscreen : config.isSteamDeck;

  const iconPath = path.join(__dirname, '..', 'assets', 'icon.png');
  mainWindow = new BrowserWindow({
    width: 1280,
    height: 720,
    minWidth: 800,
    minHeight: 600,
    title: 'Amazon Luna',
    backgroundColor: '#0e0e14',
    autoHideMenuBar: true,
    fullscreen: startFullscreen,
    icon: fs.existsSync(iconPath) ? iconPath : undefined,
    webPreferences: {
      preload: path.join(__dirname, 'preload.js'),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: false,
      webSecurity: true,
    },
  });

  mainWindow.setMenuBarVisibility(false);

  const userAgent = resolveUserAgent(config);
  mainWindow.webContents.setUserAgent(userAgent);

  // Navigation & OAuth popup routing
  mainWindow.webContents.on('will-navigate', (event, url) => {
    if (!isAllowedInAppUrl(url)) {
      event.preventDefault();
      shell.openExternal(url);
    }
  });

  mainWindow.webContents.setWindowOpenHandler(({ url }) => {
    if (isAllowedInAppUrl(url)) {
      return {
        action: 'allow',
        overrideBrowserWindowOptions: {
          autoHideMenuBar: true,
          backgroundColor: '#0e0e14',
          webPreferences: {
            preload: path.join(__dirname, 'preload.js'),
            contextIsolation: true,
            nodeIntegration: false,
            sandbox: false,
          },
        },
      };
    }
    shell.openExternal(url);
    return { action: 'deny' };
  });

  // 1:1 Keyboard shortcuts
  mainWindow.webContents.on('before-input-event', (event, input) => {
    if (input.type !== 'keyDown') return;
    const key = (input.key || '').toLowerCase();

    if (input.key === 'F11' || (input.meta && key === 'f')) {
      event.preventDefault();
      mainWindow.setFullScreen(!mainWindow.isFullScreen());
      sessionState.autoFullscreenActive = false;
    } else if (input.alt && input.key === 'Home') {
      event.preventDefault();
      mainWindow.loadURL('https://luna.amazon.com');
    } else if (input.key === 'F4' && (input.alt || !input.control)) {
      event.preventDefault();
      app.quit();
    } else if (input.control && !input.shift && !input.alt && key === 'm') {
      event.preventDefault();
      mainWindow.webContents.send('luna:toggle-mic');
    } else if (input.key === 'F12' || (input.control && input.shift && key === 'i')) {
      event.preventDefault();
      mainWindow.webContents.toggleDevTools();
    } else if (input.control && input.shift && key === 'p') {
      event.preventDefault();
      mainWindow.webContents.send('luna:request-shortcut');
    }
  });

  mainWindow.loadURL(resolveTargetUrl(config));

  setTimeout(() => {
    try {
      fs.unlinkSync(gpuMarkerPath);
    } catch {
      // ignore
    }
  }, 4000);
}

app.whenReady().then(() => {
  const userAgent = resolveUserAgent(config);
  app.userAgentFallback = userAgent;

  // Override Sec-CH-UA* Client Hints headers so Amazon Luna sees Windows/ChromeOS
  const chPlatform = config.spoofChromeOs ? '"Chrome OS"' : '"Windows"';
  session.defaultSession.webRequest.onBeforeSendHeaders((details, callback) => {
    const headers = details.requestHeaders || {};
    headers['User-Agent'] = userAgent;
    headers['Sec-CH-UA'] = '"Google Chrome";v="131", "Chromium";v="131", "Not_A Brand";v="24"';
    headers['Sec-CH-UA-Platform'] = chPlatform;
    headers['Sec-CH-UA-Mobile'] = '?0';
    callback({ requestHeaders: headers });
  });

  // Deny camera access by default; allow microphone, pointer lock, fullscreen, HID
  session.defaultSession.setPermissionRequestHandler((_webContents, permission, callback, details) => {
    if (permission === 'media') {
      const types = Array.isArray(details && details.mediaTypes) ? details.mediaTypes : [];
      if (types.includes('video')) {
        callback(false);
        return;
      }
      callback(true);
      return;
    }
    const allowed = new Set(['pointerLock', 'fullscreen', 'hid', 'clipboard-sanitized-write']);
    callback(allowed.has(permission));
  });

  ipcMain.on('luna:session-state', (_event, payload) => {
    const gameTitle = payload && payload.gameTitle ? String(payload.gameTitle) : null;
    const inGame = Boolean(payload && payload.inGame);
    rpc.update(gameTitle, inGame);

    if (!mainWindow) return;
    if (inGame && !sessionState.inGame) {
      sessionState.inGame = true;
      if (config.forceFullscreen !== false && !mainWindow.isFullScreen()) {
        mainWindow.setFullScreen(true);
        sessionState.autoFullscreenActive = true;
      }
    } else if (!inGame && sessionState.inGame) {
      sessionState.inGame = false;
      if (sessionState.autoFullscreenActive && config.forceFullscreen !== true && !config.isSteamDeck) {
        mainWindow.setFullScreen(false);
        sessionState.autoFullscreenActive = false;
      }
    }
  });

  ipcMain.handle('luna:create-shortcut', (_event, payload) => {
    try {
      const gameId = payload && payload.gameId ? payload.gameId : '';
      const gameTitle = payload && payload.gameTitle ? payload.gameTitle : '';
      return createGameDesktopShortcut(gameId, gameTitle);
    } catch {
      return null;
    }
  });

  createWindow();

  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) createWindow();
  });
});

app.on('before-quit', () => {
  rpc.shutdown();
});

app.on('window-all-closed', () => {
  rpc.shutdown();
  app.quit();
});
