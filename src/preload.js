'use strict';

const { contextBridge, ipcRenderer, webFrame } = require('electron');

const resWidth = process.env.LUNA_RESOLUTION_WIDTH
  ? Number.parseInt(process.env.LUNA_RESOLUTION_WIDTH, 10)
  : null;
const resHeight = process.env.LUNA_RESOLUTION_HEIGHT
  ? Number.parseInt(process.env.LUNA_RESOLUTION_HEIGHT, 10)
  : null;
const refreshRate = process.env.LUNA_REFRESH_RATE
  ? Number.parseInt(process.env.LUNA_REFRESH_RATE, 10)
  : null;

contextBridge.exposeInMainWorld('__lunaBridge', {
  updateSessionState: (payload) => ipcRenderer.send('luna:session-state', payload),
  createDesktopShortcut: (payload) => ipcRenderer.invoke('luna:create-shortcut', payload),
});

ipcRenderer.on('luna:toggle-mic', () => {
  window.dispatchEvent(new CustomEvent('luna-toggle-mic'));
});

ipcRenderer.on('luna:request-shortcut', () => {
  window.dispatchEvent(new CustomEvent('luna-request-shortcut'));
});

const mainWorldScript = `(function() {
  'use strict';
  if (window.__LUNA_DESKTOP_INIT__) return;
  window.__LUNA_DESKTOP_INIT__ = true;

  const RES_WIDTH = ${Number.isFinite(resWidth) ? resWidth : 'null'};
  const RES_HEIGHT = ${Number.isFinite(resHeight) ? resHeight : 'null'};
  const REFRESH_RATE = ${Number.isFinite(refreshRate) ? refreshRate : 'null'};

  // 0. Spoof Windows/ChromeOS platform & Client Hints so Amazon Luna never
  //    rejects Linux with "Unsupported OS".
  try {
    const isCrOS = navigator.userAgent.includes('CrOS');
    const plat = isCrOS ? 'Linux x86_64' : 'Win32';
    const uadPlat = isCrOS ? 'Chrome OS' : 'Windows';
    Object.defineProperty(navigator, 'platform', { get: () => plat, configurable: true });
    Object.defineProperty(navigator, 'vendor', { get: () => 'Google Inc.', configurable: true });
    if (!window.chrome) {
      Object.defineProperty(window, 'chrome', {
        value: { runtime: {}, app: { isInstalled: false } },
        configurable: true,
        enumerable: true
      });
    }
    const brands = [
      { brand: 'Google Chrome', version: '131' },
      { brand: 'Chromium', version: '131' },
      { brand: 'Not_A Brand', version: '24' }
    ];
    Object.defineProperty(navigator, 'userAgentData', {
      get: () => ({
        brands,
        mobile: false,
        platform: uadPlat,
        getHighEntropyValues: async () => ({
          brands,
          mobile: false,
          platform: uadPlat,
          platformVersion: isCrOS ? '14541.0.0' : '15.0.0',
          architecture: 'x86',
          bitness: '64',
          model: '',
          uaFullVersion: '131.0.6778.204'
        }),
        toJSON: () => ({ brands, mobile: false, platform: uadPlat })
      }),
      configurable: true
    });
  } catch (_) {}

  // 1. Optional screen resolution / refresh rate overrides
  if (RES_WIDTH && RES_HEIGHT) {
    try {
      Object.defineProperty(window.screen, 'width', { get: () => RES_WIDTH, configurable: true });
      Object.defineProperty(window.screen, 'height', { get: () => RES_HEIGHT, configurable: true });
      Object.defineProperty(window.screen, 'availWidth', { get: () => RES_WIDTH, configurable: true });
      Object.defineProperty(window.screen, 'availHeight', { get: () => RES_HEIGHT, configurable: true });
    } catch (_) {}
  }
  if (REFRESH_RATE) {
    window.__LUNA_REFRESH_RATE_OVERRIDE__ = REFRESH_RATE;
  }

  // 2. OSD toast helper
  let toastEl = null;
  let toastTimer = null;
  function showToast(msg) {
    try {
      if (!document.body) return;
      if (!toastEl) {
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
      }
      toastEl.textContent = msg;
      toastEl.style.opacity = '1';
      clearTimeout(toastTimer);
      toastTimer = setTimeout(() => {
        if (toastEl) toastEl.style.opacity = '0';
      }, 2600);
    } catch (_) {}
  }

  function isGameStreamActive() {
    if (document.pointerLockElement) return true;
    const url = window.location.href || '';
    const hasGameUrl = /\\/(game|play)\\//i.test(url);
    const videos = document.querySelectorAll('video');
    for (const v of videos) {
      const rect = v.getBoundingClientRect();
      if (rect.width >= window.innerWidth * 0.7 && rect.height >= window.innerHeight * 0.7 && !v.paused) {
        return true;
      }
    }
    return hasGameUrl && Boolean(document.fullscreenElement);
  }

  // 3. Mouse Fix: Hold Right-Click + Press Left-Click downward shift guard
  try {
    const origRequestPointerLock = Element.prototype.requestPointerLock;
    if (typeof origRequestPointerLock === 'function') {
      Element.prototype.requestPointerLock = function(options) {
        try {
          const res = origRequestPointerLock.call(this, options);
          if (res && typeof res.catch === 'function') {
            return res.catch((err) => {
              if (options && options.unadjustedMovement) {
                return origRequestPointerLock.call(this);
              }
              throw err;
            });
          }
          return res;
        } catch (err) {
          if (options && options.unadjustedMovement) {
            return origRequestPointerLock.call(this);
          }
          throw err;
        }
      };
    }

    const movementYOverrides = new WeakMap();
    const origMovXDesc = Object.getOwnPropertyDescriptor(MouseEvent.prototype, 'movementX');
    const origMovYDesc = Object.getOwnPropertyDescriptor(MouseEvent.prototype, 'movementY');

    if (origMovYDesc && origMovYDesc.get && origMovYDesc.configurable) {
      Object.defineProperty(MouseEvent.prototype, 'movementY', {
        configurable: true,
        enumerable: origMovYDesc.enumerable,
        get: function() {
          const ov = movementYOverrides.get(this);
          return ov !== undefined ? ov : origMovYDesc.get.call(this);
        }
      });
    }

    let rightHeld = false;
    let chordTransitionTs = 0;
    let recentAvgAbsY = 0;

    function onMouseDownCapture(e) {
      if (e.button === 2) {
        rightHeld = true;
      } else if (e.button === 0 && (rightHeld || (e.buttons & 2) !== 0)) {
        chordTransitionTs = performance.now();
      }
    }

    function onMouseUpCapture(e) {
      if (e.button === 2 || (e.buttons & 2) === 0) {
        rightHeld = false;
      }
    }

    function onMoveCapture(e) {
      const rawY = origMovYDesc && origMovYDesc.get ? origMovYDesc.get.call(e) : e.movementY;
      const rawX = origMovXDesc && origMovXDesc.get ? origMovXDesc.get.call(e) : e.movementX;
      const now = performance.now();

      if ((document.pointerLockElement || isGameStreamActive()) && chordTransitionTs > 0 && (now - chordTransitionTs) <= 60) {
        const isSuddenDownSpike = rawY > 8 && rawY > Math.max(12, recentAvgAbsY * 3.5) && Math.abs(rawX) <= 6;
        if (isSuddenDownSpike) {
          movementYOverrides.set(e, 0);
          chordTransitionTs = 0;
          return;
        }
      }

      recentAvgAbsY = recentAvgAbsY * 0.7 + Math.min(Math.abs(rawY || 0), 40) * 0.3;
    }

    window.addEventListener('mousedown', onMouseDownCapture, { capture: true, passive: true });
    window.addEventListener('pointerdown', onMouseDownCapture, { capture: true, passive: true });
    window.addEventListener('mouseup', onMouseUpCapture, { capture: true, passive: true });
    window.addEventListener('pointerup', onMouseUpCapture, { capture: true, passive: true });
    window.addEventListener('mousemove', onMoveCapture, { capture: true, passive: true });
    window.addEventListener('pointermove', onMoveCapture, { capture: true, passive: true });
    window.addEventListener('blur', () => { rightHeld = false; chordTransitionTs = 0; }, { passive: true });

    window.addEventListener('contextmenu', (e) => {
      if (document.pointerLockElement || isGameStreamActive()) {
        e.preventDefault();
        e.stopPropagation();
      }
    }, { capture: true });
  } catch (_) {}

  // 4. Microphone mute toggle (Ctrl + M)
  let micMuted = false;
  const trackedAudioTracks = new Set();
  try {
    if (navigator.mediaDevices && typeof navigator.mediaDevices.getUserMedia === 'function') {
      const origGetUserMedia = navigator.mediaDevices.getUserMedia.bind(navigator.mediaDevices);
      navigator.mediaDevices.getUserMedia = async function(constraints) {
        const stream = await origGetUserMedia(constraints);
        if (stream && typeof stream.getAudioTracks === 'function') {
          for (const track of stream.getAudioTracks()) {
            trackedAudioTracks.add(track);
            track.enabled = !micMuted;
            track.addEventListener('ended', () => trackedAudioTracks.delete(track), { once: true });
          }
        }
        return stream;
      };
    }
  } catch (_) {}

  window.addEventListener('luna-toggle-mic', () => {
    micMuted = !micMuted;
    for (const track of trackedAudioTracks) {
      try { track.enabled = !micMuted; } catch (_) {}
    }
    showToast(micMuted ? 'Microphone Muted' : 'Microphone Unmuted');
  });

  // 5. Game metadata & session reporting
  function extractGameInfo() {
    const url = window.location.href || '';
    const match = url.match(/\\/game\\/([^/?#]+)(?:\\/([^/?#]+))?/i);
    let gameId = null;
    if (match) {
      gameId = match[2] ? match[1] + '/' + match[2] : match[1];
    }
    let title = (document.title || '')
      .replace(/\\s*[-|•]\\s*Amazon Luna.*$/i, '')
      .replace(/^Amazon Luna\\s*[-|•]\\s*/i, '')
      .trim();
    if (!title && match && match[1]) {
      title = decodeURIComponent(match[1]).replace(/[-_]+/g, ' ').trim();
    }
    return { url, gameId, title, inGame: isGameStreamActive() };
  }

  let lastKey = '';
  function reportSession() {
    const info = extractGameInfo();
    const key = info.inGame + '|' + info.title + '|' + (info.gameId || '');
    if (key !== lastKey && window.__lunaBridge) {
      lastKey = key;
      window.__lunaBridge.updateSessionState({
        gameTitle: info.title || null,
        inGame: info.inGame
      });
    }
  }

  setInterval(reportSession, 2000);
  window.addEventListener('popstate', reportSession);
  document.addEventListener('pointerlockchange', reportSession);
  document.addEventListener('fullscreenchange', reportSession);

  window.addEventListener('luna-request-shortcut', () => {
    const info = extractGameInfo();
    if (!info.gameId) {
      showToast('Open a game page first to create a shortcut');
      return;
    }
    if (window.__lunaBridge) {
      window.__lunaBridge.createDesktopShortcut({
        gameId: info.gameId,
        gameTitle: info.title || info.gameId
      }).then((ok) => {
        if (ok) showToast('Desktop shortcut created!');
      });
    }
  });
})();`;

webFrame.executeJavaScript(mainWorldScript).catch(() => {});
