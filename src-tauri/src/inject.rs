use crate::cli::AppConfig;

pub fn build_init_script(cfg: &AppConfig) -> String {
    let width_override = cfg
        .resolution_width
        .map(|w| w.to_string())
        .unwrap_or_else(|| "null".to_string());
    let height_override = cfg
        .resolution_height
        .map(|h| h.to_string())
        .unwrap_or_else(|| "null".to_string());
    let refresh_override = cfg
        .refresh_rate
        .map(|r| r.to_string())
        .unwrap_or_else(|| "null".to_string());
    let debug_enabled = std::env::var("LUNA_DEBUG").as_deref() == Ok("1");

    format!(
        r#"(function() {{
  'use strict';
  if (window.__LUNA_TAURI_INIT__) return;
  window.__LUNA_TAURI_INIT__ = true;

  const DEBUG = {debug_enabled};
  const RES_WIDTH = {width_override};
  const RES_HEIGHT = {height_override};
  const REFRESH_RATE = {refresh_override};

  // Spoof Chrome/Windows browser surface so Amazon Luna does not show
  // "This browser is not fully supported" on WebKitGTK.
  try {{
    const isCrOS = navigator.userAgent.includes('CrOS');
    const plat = isCrOS ? 'Linux x86_64' : 'Win32';
    const uadPlat = isCrOS ? 'Chrome OS' : 'Windows';
    Object.defineProperty(navigator, 'platform', {{ get: () => plat, configurable: true }});
    Object.defineProperty(navigator, 'vendor', {{ get: () => 'Google Inc.', configurable: true }});
    if (!window.chrome) {{
      Object.defineProperty(window, 'chrome', {{
        value: {{ runtime: {{}}, app: {{ isInstalled: false }} }},
        configurable: true,
        enumerable: true
      }});
    }}
    if (!navigator.userAgentData) {{
      const brands = [
        {{ brand: 'Google Chrome', version: '131' }},
        {{ brand: 'Chromium', version: '131' }},
        {{ brand: 'Not_A Brand', version: '24' }}
      ];
      Object.defineProperty(navigator, 'userAgentData', {{
        get: () => ({{
          brands,
          mobile: false,
          platform: uadPlat,
          getHighEntropyValues: async () => ({{
            brands,
            mobile: false,
            platform: uadPlat,
            platformVersion: isCrOS ? '14541.0.0' : '15.0.0',
            architecture: 'x86',
            bitness: '64',
            uaFullVersion: '131.0.6778.204'
          }})
        }}),
        configurable: true
      }});
    }}
  }} catch (_) {{}}

  // Amazon Luna's bootstrap script checks:
  //   const isMac = window.webkit && !isIOS;
  //   const isWindows = typeof CefSharp !== 'undefined';
  //   if (!(isMac ? !isWindows : isWindows)) {{ window.tempo.initialize(configuration); }}
  // Because WebKitGTK/Wry exposes `window.webkit` (non-configurable), `isMac` evaluates
  // to true on Linux and `tempo.initialize` is skipped, leaving a blank purple screen.
  // Defining a temporary `CefSharp` sentinel during initial HTML parse makes the guard
  // evaluate to `true` so `tempo.initialize(configuration)` runs, then we delete it on
  // DOMContentLoaded.
  try {{
    if (window.webkit && typeof window.CefSharp === 'undefined' && document.readyState === 'loading') {{
      window.CefSharp = {{}};
      const cleanupCef = () => {{
        try {{ delete window.CefSharp; }} catch (_) {{ window.CefSharp = undefined; }}
      }};
      document.addEventListener('DOMContentLoaded', cleanupCef, {{ once: true }});
      window.addEventListener('load', cleanupCef, {{ once: true }});
    }}
  }} catch (_) {{}}

  function tauriInvoke(cmd, args) {{
    try {{
      const core = window.__TAURI__ && window.__TAURI__.core;
      if (core && typeof core.invoke === 'function') {{
        return core.invoke(cmd, args || {{}});
      }}
    }} catch (_) {{}}
    return Promise.resolve(null);
  }}

  if (DEBUG) {{
    window.__LUNA_EARLY_ERRS = window.__LUNA_EARLY_ERRS || [];
    window.addEventListener('error', (e) => {{
      window.__LUNA_EARLY_ERRS.push('err:' + e.message + '@' + (e.filename || '') + ':' + e.lineno);
    }}, true);
    window.addEventListener('unhandledrejection', (e) => {{
      window.__LUNA_EARLY_ERRS.push('rej:' + String(e.reason));
    }});
    const origErr = console.error;
    console.error = function(...args) {{
      window.__LUNA_EARLY_ERRS.push('ce:' + args.map(String).join(' '));
      return origErr.apply(this, args);
    }};
  }}

  // ---------------------------------------------------------------------------
  // 1. Stream Resolution / Refresh Rate Overrides (if configured via env)
  // ---------------------------------------------------------------------------
  if (RES_WIDTH && RES_HEIGHT) {{
    try {{
      Object.defineProperty(window.screen, 'width', {{ get: () => RES_WIDTH, configurable: true }});
      Object.defineProperty(window.screen, 'height', {{ get: () => RES_HEIGHT, configurable: true }});
      Object.defineProperty(window.screen, 'availWidth', {{ get: () => RES_WIDTH, configurable: true }});
      Object.defineProperty(window.screen, 'availHeight', {{ get: () => RES_HEIGHT, configurable: true }});
    }} catch (_) {{}}
  }}
  if (REFRESH_RATE) {{
    window.__LUNA_REFRESH_RATE_OVERRIDE__ = REFRESH_RATE;
  }}

  // ---------------------------------------------------------------------------
  // 2. OSD Toast Helper
  // ---------------------------------------------------------------------------
  let toastEl = null;
  let toastTimer = null;
  function showToast(msg) {{
    try {{
      if (!document.body) return;
      if (!toastEl) {{
        toastEl = document.createElement('div');
        toastEl.style.cssText = [
          'position:fixed',
          'top:20px',
          'right:20px',
          'z-index:2147483647',
          'background:rgba(20,16,36,0.92)',
          'color:#f4f4f6',
          'border:1px solid rgba(145,70,255,0.6)',
          'border-radius:8px',
          'padding:10px 16px',
          'font:600 13px/1.4 system-ui,-apple-system,sans-serif',
          'box-shadow:0 8px 24px rgba(0,0,0,0.45)',
          'pointer-events:none',
          'transition:opacity 0.2s ease',
          'opacity:0'
        ].join(';');
        document.body.appendChild(toastEl);
      }}
      toastEl.textContent = msg;
      toastEl.style.opacity = '1';
      clearTimeout(toastTimer);
      toastTimer = setTimeout(() => {{
        if (toastEl) toastEl.style.opacity = '0';
      }}, 2600);
    }} catch (_) {{}}
  }}

  // ---------------------------------------------------------------------------
  // 3. Mouse Fix: Hold Right-Click + Press Left-Click Downward Shift Guard
  //
  // On Linux / WebKitGTK, holding Right Mouse Button (button 2) and pressing
  // Left Mouse Button (button 0) while Pointer Lock is active (or during a
  // right-click context/grab transition) can emit a synthetic mousemove /
  // pointermove with a sudden downward movementY spike (or clientY jump).
  //
  // We fix this cleanly by:
  //   a) Gracefully falling back if requestPointerLock({{ unadjustedMovement }})
  //      rejects in WebKitGTK.
  //   b) Suppressing native contextmenu during active pointer lock / streaming.
  //   c) Patching MouseEvent.prototype.movementY / movementX via a WeakMap so
  //      anomalous downward-only spikes within 45ms of a right+left button chord
  //      are neutralized before any game/stream listener receives them.
  // ---------------------------------------------------------------------------
  try {{
    const origRequestPointerLock = Element.prototype.requestPointerLock;
    if (typeof origRequestPointerLock === 'function') {{
      Element.prototype.requestPointerLock = function(options) {{
        try {{
          const res = origRequestPointerLock.call(this, options);
          if (res && typeof res.catch === 'function') {{
            return res.catch((err) => {{
              if (options && options.unadjustedMovement) {{
                return origRequestPointerLock.call(this);
              }}
              throw err;
            }});
          }}
          return res;
        }} catch (err) {{
          if (options && options.unadjustedMovement) {{
            return origRequestPointerLock.call(this);
          }}
          throw err;
        }}
      }};
    }}

    const movementXOverrides = new WeakMap();
    const movementYOverrides = new WeakMap();
    const origMovXDesc = Object.getOwnPropertyDescriptor(MouseEvent.prototype, 'movementX');
    const origMovYDesc = Object.getOwnPropertyDescriptor(MouseEvent.prototype, 'movementY');

    if (origMovXDesc && origMovXDesc.get && origMovXDesc.configurable) {{
      Object.defineProperty(MouseEvent.prototype, 'movementX', {{
        configurable: true,
        enumerable: origMovXDesc.enumerable,
        get: function() {{
          const ov = movementXOverrides.get(this);
          return ov !== undefined ? ov : origMovXDesc.get.call(this);
        }}
      }});
    }}
    if (origMovYDesc && origMovYDesc.get && origMovYDesc.configurable) {{
      Object.defineProperty(MouseEvent.prototype, 'movementY', {{
        configurable: true,
        enumerable: origMovYDesc.enumerable,
        get: function() {{
          const ov = movementYOverrides.get(this);
          return ov !== undefined ? ov : origMovYDesc.get.call(this);
        }}
      }});
    }}

    let rightHeld = false;
    let chordTransitionTs = 0;
    let recentAvgAbsY = 0;

    function onMouseDownCapture(e) {{
      if (e.button === 2) {{
        rightHeld = true;
      }} else if (e.button === 0 && (rightHeld || (e.buttons & 2) !== 0)) {{
        chordTransitionTs = performance.now();
      }}
    }}

    function onMouseUpCapture(e) {{
      if (e.button === 2 || (e.buttons & 2) === 0) {{
        rightHeld = false;
      }}
    }}

    function onMoveCapture(e) {{
      const rawY = origMovYDesc && origMovYDesc.get ? origMovYDesc.get.call(e) : e.movementY;
      const rawX = origMovXDesc && origMovXDesc.get ? origMovXDesc.get.call(e) : e.movementX;
      const now = performance.now();

      if ((document.pointerLockElement || isGameStreamActive()) && chordTransitionTs > 0 && (now - chordTransitionTs) <= 60) {{
        // Detect sudden downward warp spike (positive movementY jump with minimal X)
        const isSuddenDownSpike = rawY > 8 && rawY > Math.max(12, recentAvgAbsY * 3.5) && Math.abs(rawX) <= 6;
        if (isSuddenDownSpike) {{
          movementYOverrides.set(e, 0);
          chordTransitionTs = 0;
          return;
        }}
      }}

      // Track smooth rolling baseline of normal vertical movement
      recentAvgAbsY = recentAvgAbsY * 0.7 + Math.min(Math.abs(rawY || 0), 40) * 0.3;
    }}

    window.addEventListener('mousedown', onMouseDownCapture, {{ capture: true, passive: true }});
    window.addEventListener('pointerdown', onMouseDownCapture, {{ capture: true, passive: true }});
    window.addEventListener('mouseup', onMouseUpCapture, {{ capture: true, passive: true }});
    window.addEventListener('pointerup', onMouseUpCapture, {{ capture: true, passive: true }});
    window.addEventListener('mousemove', onMoveCapture, {{ capture: true, passive: true }});
    window.addEventListener('pointermove', onMoveCapture, {{ capture: true, passive: true }});
    window.addEventListener('blur', () => {{ rightHeld = false; chordTransitionTs = 0; }}, {{ passive: true }});

    window.addEventListener('contextmenu', (e) => {{
      if (document.pointerLockElement || isGameStreamActive()) {{
        e.preventDefault();
        e.stopPropagation();
      }}
    }}, {{ capture: true }});
  }} catch (_) {{}}

  // ---------------------------------------------------------------------------
  // 4. Microphone Mute Toggle (Ctrl + M)
  // ---------------------------------------------------------------------------
  let micMuted = false;
  const trackedAudioTracks = new Set();

  try {{
    if (navigator.mediaDevices && typeof navigator.mediaDevices.getUserMedia === 'function') {{
      const origGetUserMedia = navigator.mediaDevices.getUserMedia.bind(navigator.mediaDevices);
      navigator.mediaDevices.getUserMedia = async function(constraints) {{
        const stream = await origGetUserMedia(constraints);
        if (stream && typeof stream.getAudioTracks === 'function') {{
          for (const track of stream.getAudioTracks()) {{
            trackedAudioTracks.add(track);
            track.enabled = !micMuted;
            track.addEventListener('ended', () => trackedAudioTracks.delete(track), {{ once: true }});
          }}
        }}
        return stream;
      }};
    }}
  }} catch (_) {{}}

  function toggleMicrophone() {{
    micMuted = !micMuted;
    for (const track of trackedAudioTracks) {{
      try {{ track.enabled = !micMuted; }} catch (_) {{}}
    }}
    showToast(micMuted ? 'Microphone Muted' : 'Microphone Unmuted');
  }}

  // ---------------------------------------------------------------------------
  // 5. Game State & Metadata Detection (Auto-Fullscreen + Discord RPC + Shortcut)
  // ---------------------------------------------------------------------------
  function extractGameInfo() {{
    const url = window.location.href || '';
    const match = url.match(/\/game\/([^/?#]+)(?:\/([^/?#]+))?/i);
    let gameId = null;
    if (match) {{
      gameId = match[2] ? `${{match[1]}}/${{match[2]}}` : match[1];
    }}

    let title = (document.title || '')
      .replace(/\s*[-|•]\s*Amazon Luna.*$/i, '')
      .replace(/^Amazon Luna\s*[-|•]\s*/i, '')
      .trim();

    if (!title && match && match[1]) {{
      title = decodeURIComponent(match[1]).replace(/[-_]+/g, ' ').trim();
    }}

    const inGame = isGameStreamActive();
    return {{ url, gameId, title, inGame }};
  }}

  function isGameStreamActive() {{
    if (document.pointerLockElement) return true;
    const url = window.location.href || '';
    const hasGameUrl = /\/(game|play)\//i.test(url);
    const videos = document.querySelectorAll('video');
    for (const v of videos) {{
      const rect = v.getBoundingClientRect();
      if (rect.width >= window.innerWidth * 0.7 && rect.height >= window.innerHeight * 0.7 && !v.paused) {{
        return true;
      }}
    }}
    return hasGameUrl && !!document.fullscreenElement;
  }}

  let lastReportedKey = '';
  function reportSessionState() {{
    const info = extractGameInfo();
    const key = `${{info.inGame}}|${{info.title}}|${{info.gameId || ''}}`;
    if (key !== lastReportedKey) {{
      lastReportedKey = key;
      tauriInvoke('update_session_state', {{
        gameTitle: info.title || null,
        inGame: info.inGame
      }});
    }}
  }}

  setInterval(reportSessionState, 2000);
  window.addEventListener('popstate', reportSessionState);
  document.addEventListener('pointerlockchange', reportSessionState);
  document.addEventListener('fullscreenchange', reportSessionState);

  // ---------------------------------------------------------------------------
  // 6. Keyboard Shortcuts (1:1 with gfn-electron)
  // ---------------------------------------------------------------------------
  window.addEventListener('keydown', (e) => {{
    const key = e.key;
    const lower = key ? key.toLowerCase() : '';

    // F11 or Super + F -> Toggle Fullscreen
    if (key === 'F11' || (e.metaKey && lower === 'f')) {{
      e.preventDefault();
      e.stopPropagation();
      tauriInvoke('toggle_fullscreen');
      return;
    }}

    // Alt + Home -> Navigate to Amazon Luna Home
    if (e.altKey && key === 'Home') {{
      e.preventDefault();
      e.stopPropagation();
      tauriInvoke('navigate_home');
      return;
    }}

    // Alt + F4 or F4 -> Exit App
    if (key === 'F4' && (e.altKey || !isTypingTarget(e.target))) {{
      e.preventDefault();
      e.stopPropagation();
      tauriInvoke('exit_app');
      return;
    }}

    // Ctrl + M -> Toggle Microphone
    if (e.ctrlKey && !e.shiftKey && !e.altKey && lower === 'm') {{
      e.preventDefault();
      e.stopPropagation();
      toggleMicrophone();
      return;
    }}

    // Ctrl + Shift + I or F12 -> Toggle DevTools
    if (key === 'F12' || (e.ctrlKey && e.shiftKey && lower === 'i')) {{
      e.preventDefault();
      e.stopPropagation();
      tauriInvoke('toggle_devtools');
      return;
    }}

    // Ctrl + Shift + P -> Create Desktop Shortcut for active game
    if (e.ctrlKey && e.shiftKey && lower === 'p') {{
      e.preventDefault();
      e.stopPropagation();
      const info = extractGameInfo();
      if (!info.gameId) {{
        showToast('Open a game page first to create a shortcut');
        return;
      }}
      tauriInvoke('create_desktop_shortcut', {{
        gameId: info.gameId,
        gameTitle: info.title || info.gameId
      }}).then((path) => {{
        if (path) showToast('Desktop shortcut created!');
      }});
    }}
  }}, {{ capture: true }});

  function isTypingTarget(el) {{
    if (!el) return false;
    const tag = (el.tagName || '').toLowerCase();
    return tag === 'input' || tag === 'textarea' || el.isContentEditable;
  }}
}})();"#,
    )
}
