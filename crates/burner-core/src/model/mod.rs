mod approvals;
mod audit;
mod delegation;
mod doc_status;
mod gate;
mod governance;
mod knowledge;
mod phase;
mod records;
mod review;
mod state;
mod tracker;

pub use approvals::*;
pub use audit::*;
pub use delegation::*;
pub use doc_status::*;
pub use gate::*;
pub use governance::*;
pub use knowledge::*;
pub use phase::*;
pub use records::*;
pub use review::*;
pub use state::*;
pub use tracker::*;

fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}
