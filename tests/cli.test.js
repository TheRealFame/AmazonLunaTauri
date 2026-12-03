'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const { parseConfig, resolveTargetUrl, resolveUserAgent } = require('../src/cli');
const { createGameDesktopShortcut } = require('../src/shortcuts');

test('parses CLI flags and direct-start URL', () => {
  const cfg = parseConfig([
    'amazon-luna-tauri',
    '--direct-start',
    'fortnite/B09ABC',
    '--disable-rpc',
    '--fullscreen',
  ]);
  assert.equal(cfg.directStart, 'fortnite/B09ABC');
  assert.equal(cfg.disableRpc, true);
  assert.equal(cfg.forceFullscreen, true);
  assert.equal(resolveTargetUrl(cfg), 'https://luna.amazon.com/game/fortnite/B09ABC');
  assert.ok(resolveUserAgent(cfg).includes('Windows NT 10.0'));
});

test('defaults to luna.amazon.com and ChromeOS UA override', () => {
  const cfg = parseConfig(['amazon-luna-tauri', '--spoof-chromeos']);
  assert.equal(resolveTargetUrl(cfg), 'https://luna.amazon.com');
  assert.ok(resolveUserAgent(cfg).includes('CrOS'));
});

test('rejects empty game ID for desktop shortcut', () => {
  assert.throws(() => createGameDesktopShortcut('   ', 'Test Game'));
});
