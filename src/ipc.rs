use gtk::glib::Sender;
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::thread;

const SOCKET_NAME: &str = "xp-spotlight.sock";

pub fn notify_running_instance() -> bool {
    let Some(path) = socket_path() else {
        return false;
    };

    let Ok(mut stream) = UnixStream::connect(path) else {
        return false;
    };

    stream.write_all(b"show").is_ok()
}

pub fn start_show_server(sender: Sender<()>) {
    let Some(path) = socket_path() else {
        return;
    };

    if path.exists() && UnixStream::connect(&path).is_err() {
        let _ = fs::remove_file(&path);
    }

    let Ok(listener) = UnixListener::bind(&path) else {
        return;
    };

    thread::spawn(move || {
        for incoming in listener.incoming() {
            let Ok(mut stream) = incoming else {
                continue;
            };

            let mut buffer = [0_u8; 4];
            let _ = stream.read(&mut buffer);
            let _ = sender.send(());
        }
    });
}

fn socket_path() -> Option<PathBuf> {
    let base_dir = env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .or_else(|| env::var_os("TMPDIR").map(PathBuf::from))
        .or_else(|| Some(env::temp_dir()))?;

    Some(base_dir.join(SOCKET_NAME))
}
