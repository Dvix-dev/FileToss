mod api;
mod cleanup;
mod dupes;
mod mime;
mod model;
mod peek;
#[cfg(windows)]
mod phone;
#[cfg(not(windows))]
#[path = "phone_stub.rs"]
mod phone;
mod safety;
mod scan;
mod shell;
mod static_files;
mod treemap;
mod util;

use std::io::{IsTerminal, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use tokio::net::TcpListener;

const DEFAULT_PORT: u16 = 8765;

fn fail_and_exit(message: &str) -> ! {
    eprintln!("{message}");
    if std::io::stdin().is_terminal() {
        eprintln!("Press Enter to close this window.");
        let mut line = String::new();
        let _ = std::io::stdin().read_line(&mut line);
    }
    std::process::exit(1);
}

enum PortState {
    Free,
    AlreadyRunning,
    OtherProgram,
}

fn probe_port(port: u16) -> PortState {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(600)) else {
        return PortState::Free;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
    let req = format!(
        "GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
    );
    if stream.write_all(req.as_bytes()).is_err() {
        return PortState::OtherProgram;
    }
    let mut buf = Vec::new();
    let _ = stream.take(64 * 1024).read_to_end(&mut buf);
    let body = String::from_utf8_lossy(&buf).to_ascii_lowercase();
    if body.contains("<title") && body.contains("filetoss") {
        PortState::AlreadyRunning
    } else {
        PortState::OtherProgram
    }
}

#[tokio::main(worker_threads = 2)]
async fn main() {
    shell::set_console_title("FileToss");
    phone::clear_preview_cache();

    let no_browser = std::env::args().any(|a| a == "--no-browser");
    let port = std::env::var("FILETOSS_PORT")
        .ok()
        .and_then(|v| v.trim().parse::<u16>().ok())
        .filter(|p| *p != 0)
        .unwrap_or(DEFAULT_PORT);

    match probe_port(port) {
        PortState::AlreadyRunning => {
            let url = format!("http://127.0.0.1:{port}/");
            if !no_browser {
                let _ = shell::open_url(&url);
            }
            println!("FileToss is already running - opened it in your browser.");
            return;
        }
        PortState::OtherProgram => {
            fail_and_exit(&format!(
                "Port {port} is in use by another program. Free it or set FILETOSS_PORT to a different port."
            ));
        }
        PortState::Free => {}
    }

    let listener = match TcpListener::bind(("127.0.0.1", port)).await {
        Ok(l) => l,
        Err(_) => fail_and_exit(&format!(
            "Port {port} is in use by another program. Free it or set FILETOSS_PORT to a different port."
        )),
    };

    let url = format!("http://127.0.0.1:{port}/");
    println!("FileToss running at {url}  -  close this window (or press Ctrl+C) to stop FileToss.");
    if !no_browser {
        let browser_url = url.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(600)).await;
            let _ = shell::open_url(&browser_url);
        });
    }

    let app = api::router(api::AppState::new());
    let server = axum::serve(listener, app).with_graceful_shutdown(async {
        let _ = tokio::signal::ctrl_c().await;
    });
    if let Err(e) = server.await {
        fail_and_exit(&format!("Server error: {e}"));
    }
}
