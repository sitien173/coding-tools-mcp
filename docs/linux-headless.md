# Linux Headless Mode & Server Deployment Guide

Coding Tools MCP provides two runtime modes on Linux:

| Mode | Use Cases | Dependencies | Installation |
| --- | --- | --- | --- |
| **Linux Headless (CLI / Daemon)** | Cloud servers, home labs (NAS), SSH dev boxes, CI / container hosts | **Zero GTK / zero WebKit / zero X11**, single standalone binary `coding-tools-mcp` | One-click installer / Release `tar.gz` / Build from source |
| **Linux Desktop (GUI)** | Ubuntu / Debian workstations with desktop environments | `libwebkit2gtk-4.1-0`, `libgtk-3-0`, `libayatana-appindicator3-1` | Release `.deb` / `.AppImage` |

The headless daemon shares the exact same Rust tool core, Global MCP gateway, and configuration format as the desktop app. MCP-compatible harnesses can access registered Git projects on the server while upstream AI clients handle task orchestration.

Local harnesses can connect via stdio or loopback HTTP, and remote web AI can connect via HTTPS. See [General Harness Connection Guide](./harness-connectors.md). Run the service under a dedicated least-privilege account whenever possible; running as `root` expands command execution privileges.

---

## 1. One-Click Installation (Recommended)

Supports `x86_64` and `aarch64` (ARM64) Linux servers.

### 1. Install CLI and headless binary only

```bash
curl -fsSL https://raw.githubusercontent.com/lengsukq/coding-tools-mcp/main/scripts/install-linux.sh | bash
```

- Non-root users default to `~/.local/bin/coding-tools-mcp` (or `/usr/local/bin` if writable).
- `root` / `sudo` defaults to `/usr/local/bin/coding-tools-mcp`.

### 2. One-click install + systemd service + auto-discover code directory

**Regular user (user-level `systemd --user`):**

```bash
curl -fsSL https://raw.githubusercontent.com/lengsukq/coding-tools-mcp/main/scripts/install-linux.sh | \
  bash -s -- --service --auto-root ~/code

# Keep running after SSH logout or reboot without login:
sudo loginctl enable-linger "$USER"
```

**Root system-level service (`/etc/systemd/system/coding-tools-mcp.service`, starts on boot without linger):**

```bash
curl -fsSL https://raw.githubusercontent.com/lengsukq/coding-tools-mcp/main/scripts/install-linux.sh | \
  sudo bash -s -- --service --auto-root /srv/code
```

### 3. Mirror acceleration / build from source / offline install

```bash
# Use a GitHub download mirror prefix
curl -fsSL https://gh-proxy.com/https://raw.githubusercontent.com/lengsukq/coding-tools-mcp/main/scripts/install-linux.sh | \
  bash -s -- --mirror https://gh-proxy.com/ --service

# Build zero-GTK headless binary directly from main source (requires git + Rust cargo only)
curl -fsSL https://raw.githubusercontent.com/lengsukq/coding-tools-mcp/main/scripts/install-linux.sh | \
  bash -s -- --from-source --service

# Offline install from a downloaded coding-tools-mcp-v*-linux-*-headless.tar.gz archive
bash scripts/install-linux.sh --archive ./coding-tools-mcp-v0.3.9-linux-x86_64-headless.tar.gz --service
```

### 4. Smooth upgrade and uninstall

```bash
# Re-run the installer to atomically replace the binary and smoothly restart a running systemd service
curl -fsSL https://raw.githubusercontent.com/lengsukq/coding-tools-mcp/main/scripts/install-linux.sh | bash

# Uninstall systemd service and binary (keeps config under ~/.config/coding-tools-mcp by default)
curl -fsSL https://raw.githubusercontent.com/lengsukq/coding-tools-mcp/main/scripts/install-linux.sh | bash -s -- --uninstall
```

### Installer Flags Reference

| Flag | Description |
| --- | --- |
| `--version <TAG>` | Install a specific version (e.g. `v0.3.9`); defaults to `latest` release with Linux headless assets |
| `--install-dir <DIR>` | Custom binary install directory |
| `--mirror <URL>` | GitHub download mirror prefix (also via `GITHUB_MIRROR`) |
| `--service` | Automatically run `coding-tools-mcp service install` and start after install |
| `--port <PORT>` | Set Global MCP listening port (default `28765`) |
| `--auto-root <DIR>` | Register a parent directory for auto-discovery (repeatable); manages immediate child `.git` repos |
| `--from-source` | Build zero-GTK binary from source (`cargo build --release --locked --no-default-features --bin coding-tools-mcp`) |
| `--ref <BRANCH\|TAG>` | Branch or tag to clone with `--from-source` (default `main`) |
| `--archive <FILE>` | Install offline from a local `.tar.gz` archive or raw binary |
| `--no-restart` | Do not automatically restart a running systemd service on upgrade |
| `--uninstall` | Uninstall systemd service and remove the binary |

---

## 2. Register Projects & Connect AI Clients

### Step 1: Register project directories on Linux

```bash
# Option A: Auto-discover immediate child .git repos under a parent directory (recommended)
coding-tools-mcp workspace auto-root add ~/code

# Option B: Manually register a single project directory
coding-tools-mcp workspace add /srv/my-app --name my-app

# List managed workspaces
coding-tools-mcp workspace list
```

### Step 2: Connect AI clients

- **Harnesses on the same server**: use `coding-tools-mcp mcp-stdio http://127.0.0.1:28765/mcp` or loopback HTTP `http://127.0.0.1:28765/mcp`.
- **Other machines on the same network**: start with `serve --allow-lan-mcp` or run `config set allow-lan-mcp true`, then connect to `http://<server-ip>:28765/mcp`. Non-loopback requests still require the configured authentication mode.
- **Remote web AI**: configure an FRP / Cloudflare tunnel or external reverse proxy and use the HTTPS `/mcp` URL.

Once connected, call `workspace_list` and `workspace_select` to choose a project, then read code, apply patches, or run commands according to permissions.

---

## 3. Complete CLI Reference

### Daemon Lifecycle

```bash
coding-tools-mcp serve [options]  # Run the headless daemon in the foreground
  --port <PORT>                   # Override local listening port (default 28765)
  --allow-lan-mcp                 # Allow direct LAN /mcp connections (disabled by default)
  --auto-root <DIR>               # Register parent directory for auto-discovery and scan

coding-tools-mcp status           # Show daemon PID, port, and workspace/session counts
coding-tools-mcp reload           # Signal daemon to hot-reload config via local Unix socket
coding-tools-mcp stop             # Gracefully stop the background daemon
```

### Workspace Management

```bash
coding-tools-mcp workspace list                        # List registered and auto-discovered workspaces (alias: ws)
coding-tools-mcp workspace add <DIR> [--name <NAME>]   # Register a directory (idempotent, triggers hot reload)
coding-tools-mcp workspace remove <ID|NAME|DIR>        # Remove a workspace and clean up sessions
coding-tools-mcp workspace auto-root list              # List auto-discovery parent directories
coding-tools-mcp workspace auto-root add <DIR>         # Add parent directory and scan immediate .git repos
coding-tools-mcp workspace auto-root remove <DIR>      # Remove auto-discovery parent directory
coding-tools-mcp workspace scan                        # Re-scan immediately and persist new repos
```

> The daemon automatically refreshes its in-memory cache when `profiles.json` changes across processes, so CLI workspace changes take effect immediately without restarting.

### Global Config & systemd Management

```bash
coding-tools-mcp config show                    # Show all current configuration settings
coding-tools-mcp config set <KEY> <VALUE>       # Update setting and notify daemon to hot-reload
# Supported keys:
#   port | auth (oauth/bearer/noauth) | server-name |
#   allow-local-noauth | allow-lan-mcp | proxy-mode (none/system/manual) | proxy-url

coding-tools-mcp service install                # Generate and enable systemd service (system-level for root, user-level otherwise)
coding-tools-mcp service status                 # Show unit file path and active status
coding-tools-mcp service print                  # Preview generated systemd unit without installing
coding-tools-mcp service uninstall              # Disable and remove systemd unit file

coding-tools-mcp mcp-stdio http://127.0.0.1:28765/mcp  # Start local MCP stdio-to-HTTP bridge
```

---

## 4. systemd Operations & Troubleshooting

### 1. View background logs

- **Root system-level service**:
  ```bash
  sudo systemctl status coding-tools-mcp.service
  sudo journalctl -u coding-tools-mcp.service -f
  ```
- **User-level service**:
  ```bash
  systemctl --user status coding-tools-mcp.service
  journalctl --user -u coding-tools-mcp.service -f
  ```

### 2. Root systemd & interactive SSH IPC addressing

The daemon accepts local control commands (`status` / `reload` / `stop`) over a `0600` Unix Domain Socket (`daemon.sock`) inside a `0700` directory:

- When running system-level systemd as `root`, the socket is placed at `/run/coding-tools-mcp/daemon.sock`, so `coding-tools-mcp status` in any `root` SSH session reliably reaches the running daemon.
- When running as a regular user, the socket is placed at `$XDG_RUNTIME_DIR/coding-tools-mcp/daemon.sock` (falling back to `/tmp/coding-tools-mcp-<uid>/daemon.sock`).

### 3. Build headless binary manually from source

```bash
cd src-tauri
cargo build --release --locked --no-default-features --bin coding-tools-mcp
# Output binary: src-tauri/target/release/coding-tools-mcp
```

> Building the headless target does not require `libwebkit2gtk`, `libgtk-3`, or Node.js.
