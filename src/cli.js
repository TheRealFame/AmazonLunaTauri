'use strict';

function envFlag(name) {
  const val = process.env[name];
  return val === '1' || val === 'true' || val === 'TRUE' || val === 'yes';
}

function envInt(name) {
  const raw = process.env[name];
  if (!raw) return null;
  const parsed = Number.parseInt(raw, 10);
  return Number.isFinite(parsed) && parsed > 0 ? parsed : null;
}

function detectSteamDeck() {
  return (
    envFlag('SteamDeck') ||
    Boolean(process.env.GAMESCOPE_WAYLAND_DISPLAY) ||
    (process.env.XDG_CURRENT_DESKTOP || '').toLowerCase() === 'gamescope'
  );
}

function parseConfig(argv = process.argv) {
  const cfg = {
    directStart: process.env.LUNA_DIRECT_START_ID || null,
    disableRpc: envFlag('LUNA_DISABLE_RPC'),
    spoofChromeOs: false,
    spoofWindows: false,
    userAgent: process.env.LUNA_USER_AGENT || null,
    forceFullscreen: null,
    safeGpu: envFlag('LUNA_SAFE_GPU'),
    experimentalGpu: envFlag('LUNA_ENABLE_EXPERIMENTAL_GPU_FLAGS'),
    resolutionWidth: envInt('LUNA_RESOLUTION_WIDTH'),
    resolutionHeight: envInt('LUNA_RESOLUTION_HEIGHT'),
    refreshRate: envInt('LUNA_REFRESH_RATE'),
    isSteamDeck: detectSteamDeck(),
    help: false,
    version: false,
  };

  for (let i = 1; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg.startsWith('--direct-start=')) {
      cfg.directStart = arg.slice('--direct-start='.length) || cfg.directStart;
    } else if (arg === '--direct-start' && argv[i + 1]) {
      cfg.directStart = argv[++i];
    } else if (arg === '--disable-rpc') {
      cfg.disableRpc = true;
    } else if (arg === '--spoof-chromeos') {
      cfg.spoofChromeOs = true;
    } else if (arg === '--spoof-windows') {
      cfg.spoofWindows = true;
    } else if (arg.startsWith('--user-agent=')) {
      cfg.userAgent = arg.slice('--user-agent='.length) || cfg.userAgent;
    } else if (arg === '--user-agent' && argv[i + 1]) {
      cfg.userAgent = argv[++i];
    } else if (arg === '--fullscreen') {
      cfg.forceFullscreen = true;
    } else if (arg === '--windowed') {
      cfg.forceFullscreen = false;
    } else if (arg === '--safe-gpu' || arg === '--disable-gpu') {
      cfg.safeGpu = true;
    } else if (arg === '--help' || arg === '-h') {
      cfg.help = true;
    } else if (arg === '--version' || arg === '-v') {
      cfg.version = true;
    }
  }

  return cfg;
}

function resolveTargetUrl(cfg) {
  if (!cfg.directStart) return 'https://luna.amazon.com';
  if (cfg.directStart.startsWith('https://') || cfg.directStart.startsWith('http://')) {
    return cfg.directStart;
  }
  return `https://luna.amazon.com/game/${cfg.directStart.replace(/^\/+/, '')}`;
}

function resolveUserAgent(cfg) {
  if (cfg.userAgent) return cfg.userAgent;
  if (cfg.spoofChromeOs) {
    return 'Mozilla/5.0 (X11; CrOS x86_64 14541.0.0) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36';
  }
  return 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36';
}

function printHelp(version) {
  console.log(`Amazon Luna Desktop v${version}

USAGE:
  amazon-luna-tauri [OPTIONS]

OPTIONS:
  --direct-start <id>     Launch directly into a game by Luna ID or URL
  --disable-rpc           Disable Discord Rich Presence
  --spoof-chromeos        Use a ChromeOS User-Agent
  --spoof-windows         Use a Windows User-Agent (default)
  --user-agent <ua>       Use a custom User-Agent string
  --fullscreen            Start in fullscreen mode
  --windowed              Start in windowed mode
  --safe-gpu              Disable hardware GPU acceleration fallback
  -h, --help              Print help
  -v, --version           Print version

ENVIRONMENT:
  LUNA_DIRECT_START_ID    Same as --direct-start
  LUNA_DISABLE_RPC=1      Same as --disable-rpc
  LUNA_RESOLUTION_WIDTH   Override reported screen width (px)
  LUNA_RESOLUTION_HEIGHT  Override reported screen height (px)
  LUNA_REFRESH_RATE       Override reported refresh rate (Hz)
  LUNA_SAFE_GPU=1         Disable hardware GPU acceleration fallback`);
}

module.exports = {
  parseConfig,
  resolveTargetUrl,
  resolveUserAgent,
  printHelp,
};
