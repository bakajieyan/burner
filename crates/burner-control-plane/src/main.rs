//! Burner control plane: signed policy bundles, kill switches, release channels,
//! tamper-evident audit ingestion and tracker relay. Self-hosted; operated by the repository owner.

mod admin_log;
mod audit;
mod http;
mod killswitch;
mod policy;
mod routes;
mod store;
#[cfg(test)]
mod tests;
mod tracker;

use http::{read_request, rejection, write_response, Request, Response};
use routes::route;
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::time::Duration;
use store::Db;

struct Config {
    data_dir: PathBuf,
    signing_key: Option<String>,
    admin_token: Option<String>,
    auditor_token: Option<String>,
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

fn serve(cfg: &Config, db: &mut Db, req: &Request) -> Response {
    let (resp, changed) = route(cfg, db, req);
    if !changed {
        return resp;
    }
    if let Err(e) = db.save(&cfg.data_dir) {
        eprintln!("burner-control-plane: persist failed: {e}");
    }
    resp
}

fn handle(cfg: &Config, db: &mut Db, stream: &mut TcpStream) {
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok();
    stream.set_write_timeout(Some(Duration::from_secs(5))).ok();
    let resp = match read_request(stream) {
        Ok(req) => serve(cfg, db, &req),
        Err(e) => rejection(&e),
    };
    write_response(stream, &resp);
}

fn main() {
    let addr = std::env::var("BURNER_CP_ADDR").unwrap_or_else(|_| "127.0.0.1:8787".into());
    let cfg = Config::from_env();
    let mut db = Db::load(&cfg.data_dir);
    let listener = match TcpListener::bind(&addr) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("burner-control-plane: cannot bind {addr}: {e}");
            std::process::exit(1);
        }
    };
    eprintln!(
        "burner-control-plane {} listening on {addr} (signing: {}, admin: {})",
        env!("CARGO_PKG_VERSION"),
        cfg.signing_key.is_some(),
        cfg.admin_token.is_some()
    );
    for mut stream in listener.incoming().flatten() {
        handle(&cfg, &mut db, &mut stream);
    }
}
