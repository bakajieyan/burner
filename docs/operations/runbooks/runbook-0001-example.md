# Runbook: run the control plane locally

Lifecycle status: current implementation

Purpose: start `burner-control-plane` on a trusted workstation and check that it is healthy.

Steps:

1. Set secrets in the process environment, not in files:
   - `BURNER_CP_SIGNING_KEY`
   - `BURNER_CP_ADMIN_TOKEN`
2. Optional: set `BURNER_CP_ADDR` (default `127.0.0.1:8787`) and `BURNER_CP_DATA_DIR` (default `cp-data`).
3. Start the server with `cargo run -p burner-control-plane` from the repository root, or run the container with `docker compose up` (the port is published on `127.0.0.1` only).
4. Check `GET /health` on the bind address.

If the bind fails, the service writes a `bind_failed` event (see `docs/architecture/api-contracts.md`). Check that the address is free.

To stop, press Ctrl+C in the terminal, or run `docker compose down`.
