//! Burner control plane: signed policy bundles, kill switches, release channels,
//! tamper-evident audit ingestion and tracker relay. Self-hosted; operated by the repository owner.

mod admin_log;
mod audit;
mod event;
mod http;
mod killswitch;
mod policy;
mod routes;
mod store;
#[cfg(test)]
mod tests;
mod tracker;

use event::WideEvent;
use http::{err, read_request, rejection, write_response, Request, Response};
use routes::route;
use serde_json::json;
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::Duration;
use store::Db;

const MAX_QUEUED: usize = 64;

struct Config {
    data_dir: PathBuf,
    signing_key: Option<String>,
    admin_token: Option<String>,
    auditor_token: Option<String>,
}

struct ServerState {
    cfg: Config,
    db: Mutex<Db>,
}

impl Config {
    fn from_env() -> Config {
        let var = |k: &str| std::env::var(k).ok().filter(|v| !v.trim().is_empty());
        Config {
            data_dir: PathBuf::from(var("BURNER_CP_DATA_DIR").unwrap_or_else(|| "cp-data".into())),
            signing_key: var("BURNER_CP_SIGNING_KEY"),
            admin_token: var("BURNER_CP_ADMIN_TOKEN"),
            auditor_token: var("BURNER_CP_AUDITOR_TOKEN"),
        }
    }
}

fn worker_count() -> usize {
    thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(4)
        .clamp(2, 16)
}

fn serve(state: &ServerState, req: &Request, event: &mut WideEvent) -> Response {
    event.request(req);
    let mut db = state.db.lock().unwrap_or_else(|p| p.into_inner());
    let (resp, changed) = route(&state.cfg, &mut db, req);
    event.set("state_changed", changed);
    if !changed {
        return resp;
    }
    if let Err(e) = db.save(&state.cfg.data_dir) {
        event.set("persist_error", e.to_string());
    }
    resp
}

fn handle(state: &ServerState, stream: &mut TcpStream) {
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok();
    stream.set_write_timeout(Some(Duration::from_secs(5))).ok();
    let mut event = WideEvent::start();
    let resp = match read_request(stream) {
        Ok(req) => serve(state, &req, &mut event),
        Err(e) => rejection(&e),
    };
    write_response(stream, &resp);
    event.emit(&resp);
}

fn recv_stream(rx: &Mutex<mpsc::Receiver<TcpStream>>) -> Option<TcpStream> {
    rx.lock().ok()?.recv().ok()
}

fn worker_loop(state: Arc<ServerState>, rx: Arc<Mutex<mpsc::Receiver<TcpStream>>>) {
    while let Some(mut stream) = recv_stream(&rx) {
        handle(&state, &mut stream);
    }
}

fn spawn_workers(state: Arc<ServerState>, workers: usize) -> mpsc::SyncSender<TcpStream> {
    let (tx, rx) = mpsc::sync_channel::<TcpStream>(MAX_QUEUED);
    let rx = Arc::new(Mutex::new(rx));
    for _ in 0..workers {
        let s = Arc::clone(&state);
        let r = Arc::clone(&rx);
        thread::spawn(move || worker_loop(s, r));
    }
    tx
}

fn dispatch_stream(tx: &mpsc::SyncSender<TcpStream>, stream: TcpStream) {
    if let Err(mpsc::TrySendError::Full(mut s)) = tx.try_send(stream) {
        write_response(&mut s, &err(503, "server overloaded"));
    }
}

fn main() {
    let addr = std::env::var("BURNER_CP_ADDR").unwrap_or_else(|_| "127.0.0.1:8787".into());
    let cfg = Config::from_env();
    let db = Db::load(&cfg.data_dir);
    let listener = match TcpListener::bind(&addr) {
        Ok(l) => l,
        Err(e) => {
            event::service(
                "bind_failed",
                "error",
                json!({"addr": addr, "error": e.to_string()}),
            );
            std::process::exit(1);
        }
    };
    let workers = worker_count();
    let flags = json!({"addr": addr, "workers": workers, "signing": cfg.signing_key.is_some(), "admin": cfg.admin_token.is_some()});
    event::service("listening", "info", flags);
    let state = Arc::new(ServerState {
        cfg,
        db: Mutex::new(db),
    });
    let tx = spawn_workers(state, workers);
    for stream in listener.incoming().flatten() {
        dispatch_stream(&tx, stream);
    }
}
