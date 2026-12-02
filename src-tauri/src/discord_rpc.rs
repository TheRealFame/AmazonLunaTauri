use serde_json::json;
use std::env;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const DISCORD_CLIENT_ID: &str = "1312480000000000000";

#[derive(Debug, Clone)]
enum RpcCommand {
    Update {
        game_title: Option<String>,
        in_game: bool,
    },
    Shutdown,
}

#[derive(Clone)]
pub struct DiscordRpcHandle {
    tx: Option<Sender<RpcCommand>>,
}

impl DiscordRpcHandle {
    pub fn start(disabled: bool) -> Self {
        if disabled {
            return Self { tx: None };
        }

        let (tx, rx) = mpsc::channel::<RpcCommand>();
        thread::Builder::new()
            .name("discord-rpc".to_string())
            .spawn(move || {
                let mut stream: Option<UnixStream> = None;
                let mut nonce: u64 = 1;
                let session_start = unix_timestamp();
                let mut current_state: (Option<String>, bool) = (None, false);

                // Initial connect & presence attempt
                if let Some(mut s) = connect_and_handshake() {
                    let _ = send_activity(&mut s, &current_state.0, current_state.1, session_start, &mut nonce);
                    stream = Some(s);
                }

                loop {
                    match rx.recv_timeout(Duration::from_secs(15)) {
                        Ok(RpcCommand::Update { game_title, in_game }) => {
                            let next = (game_title, in_game);
                            if next == current_state && stream.is_some() {
                                continue;
                            }
                            current_state = next;
                            if stream.is_none() {
                                stream = connect_and_handshake();
                            }
                            if let Some(s) = stream.as_mut() {
                                if send_activity(s, &current_state.0, current_state.1, session_start, &mut nonce).is_err() {
                                    stream = None;
                                }
                            }
                        }
                        Ok(RpcCommand::Shutdown) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                            break;
                        }
                        Err(mpsc::RecvTimeoutError::Timeout) => {
                            if stream.is_none() {
                                if let Some(mut s) = connect_and_handshake() {
                                    let _ = send_activity(
                                        &mut s,
                                        &current_state.0,
                                        current_state.1,
                                        session_start,
                                        &mut nonce,
                                    );
                                    stream = Some(s);
                                }
                            }
                        }
                    }
                }
            })
            .ok();

        Self { tx: Some(tx) }
    }

    pub fn update(&self, game_title: Option<String>, in_game: bool) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(RpcCommand::Update { game_title, in_game });
        }
    }

    pub fn shutdown(&self) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(RpcCommand::Shutdown);
        }
    }
}

fn unix_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn candidate_socket_paths() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(xdg) = env::var("XDG_RUNTIME_DIR") {
        let base = PathBuf::from(&xdg);
        dirs.push(base.clone());
        dirs.push(base.join("app/com.discordapp.Discord"));
        dirs.push(base.join("snap.discord"));
    }
    dirs.push(PathBuf::from("/tmp"));

    let mut paths = Vec::new();
    for dir in dirs {
        for i in 0..10 {
            paths.push(dir.join(format!("discord-ipc-{i}")));
        }
    }
    paths
}

fn connect_and_handshake() -> Option<UnixStream> {
    for path in candidate_socket_paths() {
        if !path.exists() {
            continue;
        }
        if let Ok(mut stream) = UnixStream::connect(&path) {
            let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
            let _ = stream.set_write_timeout(Some(Duration::from_millis(500)));
            let handshake = json!({
                "v": 1,
                "client_id": DISCORD_CLIENT_ID
            });
            if write_frame(&mut stream, 0, &handshake.to_string()).is_ok() {
                let mut hdr = [0u8; 8];
                if stream.read_exact(&mut hdr).is_ok() {
                    let len = u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]) as usize;
                    if len <= 65536 {
                        let mut buf = vec![0u8; len];
                        let _ = stream.read_exact(&mut buf);
                        return Some(stream);
                    }
                }
            }
        }
    }
    None
}

fn send_activity(
    stream: &mut UnixStream,
    game_title: &Option<String>,
    in_game: bool,
    start_ts: u64,
    nonce: &mut u64,
) -> std::io::Result<()> {
    *nonce += 1;
    let details = match (in_game, game_title) {
        (true, Some(title)) if !title.is_empty() => format!("Playing {title}"),
        (true, _) => "Playing on Amazon Luna".to_string(),
        (false, Some(title)) if !title.is_empty() => format!("Viewing {title}"),
        (false, _) => "Browsing Amazon Luna".to_string(),
    };
    let state = if in_game {
        "In Game — Amazon Luna"
    } else {
        "Amazon Luna Library"
    };

    let payload = json!({
        "cmd": "SET_ACTIVITY",
        "args": {
            "pid": std::process::id(),
            "activity": {
                "details": details,
                "state": state,
                "timestamps": {
                    "start": start_ts
                }
            }
        },
        "nonce": nonce.to_string()
    });

    write_frame(stream, 1, &payload.to_string())
}

fn write_frame(stream: &mut UnixStream, opcode: u32, payload: &str) -> std::io::Result<()> {
    let bytes = payload.as_bytes();
    let len = bytes.len() as u32;
    let mut frame = Vec::with_capacity(8 + bytes.len());
    frame.extend_from_slice(&opcode.to_le_bytes());
    frame.extend_from_slice(&len.to_le_bytes());
    frame.extend_from_slice(bytes);
    stream.write_all(&frame)
}
