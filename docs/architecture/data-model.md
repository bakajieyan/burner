# Data model

Lifecycle status: current implementation

This document lists the persisted stores. The full field list of each record is in `crates/burner-core/src/model/`.

| Store | Location | Contents | Authority |
| --- | --- | --- | --- |
| Change state | `.burner/state.json` | Change ID, title, phase, transitions, gate evaluations, artifacts, checks, evidence, findings, approvals, assumptions, completeness items, contracts, receipts, release version | Authoritative |
| Audit chain | Inside the state store | Entries with `seq`, `timestamp`, `event`, `prev_hash`, `hash` | Authoritative for history |
| Staged approvals | `.burner/staged/<id>.json` | Approval manifest with `status: staged_for_human_execution` | Authoritative for pending human action |
| Documents | `docs/` | Markdown with a `Lifecycle status:` line | Checked by `burner_docs_validate` |
| Control-plane data | `BURNER_CP_DATA_DIR` (default `cp-data`) | Policy bundles, kill switches, audit ingest | Control-plane side |

Blobs larger than the inline limit are offloaded and read back by SHA-256 through `burner_blob_get`.
