# Local environment

Lifecycle status: current implementation

- Install on Windows with `scripts/install-local.ps1`. Install on macOS or Linux with `scripts/install-local.sh`. Both build `burner-mcp` in release mode and copy the plugin to `~/.cursor/plugins/local/burner` by default.
- The server reads `BURNER_WORKSPACE` and writes state under `.burner/` in that workspace.
- No network calls are made unless `BURNER_CONTROL_PLANE_URL` is set.
- Reload the editor window after installing so the plugin is loaded.
