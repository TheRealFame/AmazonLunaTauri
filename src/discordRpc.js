'use strict';

const fs = require('fs');
const net = require('net');
const path = require('path');

const DISCORD_CLIENT_ID = '1312480000000000000';

class DiscordRpc {
  constructor(disabled) {
    this.disabled = Boolean(disabled);
    this.socket = null;
    this.nonce = 1;
    this.startTimestamp = Math.floor(Date.now() / 1000);
    this.state = { gameTitle: null, inGame: false };
    this.timer = null;

    if (!this.disabled) {
      this.connect();
      this.timer = setInterval(() => {
        if (!this.socket) this.connect();
      }, 15000);
      this.timer.unref();
    }
  }

  candidatePaths() {
    const dirs = [];
    if (process.env.XDG_RUNTIME_DIR) {
      dirs.push(
        process.env.XDG_RUNTIME_DIR,
        path.join(process.env.XDG_RUNTIME_DIR, 'app/com.discordapp.Discord'),
        path.join(process.env.XDG_RUNTIME_DIR, 'snap.discord')
      );
    }
    dirs.push('/tmp');
    const paths = [];
    for (const dir of dirs) {
      for (let i = 0; i < 10; i += 1) {
        paths.push(path.join(dir, `discord-ipc-${i}`));
      }
    }
    return paths;
  }

  writeFrame(opcode, payloadObj) {
    if (!this.socket || this.socket.destroyed) return;
    const json = Buffer.from(JSON.stringify(payloadObj), 'utf8');
    const header = Buffer.alloc(8);
    header.writeUInt32LE(opcode, 0);
    header.writeUInt32LE(json.length, 4);
    this.socket.write(Buffer.concat([header, json]));
  }

  connect() {
    if (this.disabled || this.socket) return;
    const sockPath = this.candidatePaths().find((p) => {
      try {
        return fs.existsSync(p);
      } catch {
        return false;
      }
    });
    if (!sockPath) return;

    const sock = net.createConnection(sockPath, () => {
      this.socket = sock;
      this.writeFrame(0, { v: 1, client_id: DISCORD_CLIENT_ID });
      this.sendActivity();
    });
    sock.on('error', () => {
      this.socket = null;
    });
    sock.on('close', () => {
      this.socket = null;
    });
  }

  sendActivity() {
    if (!this.socket || this.socket.destroyed) return;
    this.nonce += 1;
    const { gameTitle, inGame } = this.state;
    const details = inGame
      ? gameTitle
        ? `Playing ${gameTitle}`
        : 'Playing on Amazon Luna'
      : gameTitle
        ? `Viewing ${gameTitle}`
        : 'Browsing Amazon Luna';

    this.writeFrame(1, {
      cmd: 'SET_ACTIVITY',
      args: {
        pid: process.pid,
        activity: {
          details,
          state: inGame ? 'In Game — Amazon Luna' : 'Amazon Luna Library',
          timestamps: { start: this.startTimestamp },
        },
      },
      nonce: String(this.nonce),
    });
  }

  update(gameTitle, inGame) {
    if (this.disabled) return;
    const nextTitle = gameTitle || null;
    const nextInGame = Boolean(inGame);
    if (this.state.gameTitle === nextTitle && this.state.inGame === nextInGame) {
      return;
    }
    this.state = { gameTitle: nextTitle, inGame: nextInGame };
    if (!this.socket) this.connect();
    this.sendActivity();
  }

  shutdown() {
    if (this.timer) {
      clearInterval(this.timer);
      this.timer = null;
    }
    if (this.socket) {
      try {
        this.socket.destroy();
      } catch {
        // ignore
      }
      this.socket = null;
    }
  }
}

module.exports = { DiscordRpc };
