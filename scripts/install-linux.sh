#!/usr/bin/env bash
# Coding Tools MCP — Linux Headless One-Click Installer / Upgrader / Uninstaller
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/lengsukq/coding-tools-mcp/main/scripts/install-linux.sh | bash
#   curl -fsSL https://raw.githubusercontent.com/lengsukq/coding-tools-mcp/main/scripts/install-linux.sh | bash -s -- --service --auto-root ~/code

set -euo pipefail

REPO="${CODING_TOOLS_MCP_REPO:-lengsukq/coding-tools-mcp}"
BIN_NAME="coding-tools-mcp"
SERVICE_NAME="coding-tools-mcp.service"
HTTP_RETRY_COUNT=3
HTTP_RETRY_DELAY_SECS=1
HTTP_CONNECT_TIMEOUT_SECS=15
HTTP_MAX_TIME_SECS=120

VERSION="${CODING_TOOLS_MCP_VERSION:-latest}"
INSTALL_DIR="${CODING_TOOLS_MCP_INSTALL_DIR:-}"
GITHUB_MIRROR="${GITHUB_MIRROR:-${CODING_TOOLS_MCP_MIRROR:-}}"
ARCHIVE_PATH=""
SOURCE_REF=""
FROM_SOURCE="0"
ENABLE_SERVICE="0"
NO_RESTART="0"
UNINSTALL="0"
PORT=""
AUTO_ROOTS=()

TMP_DIR=""
STAGED_BIN=""
INSTALLED_BIN=""

cleanup() {
  if [[ -n "${TMP_DIR}" && -d "${TMP_DIR}" ]]; then
    rm -rf "${TMP_DIR}"
  fi
}
trap cleanup EXIT

info() {
  printf '[coding-tools-mcp] %s\n' "$*"
}

warn() {
  printf '[coding-tools-mcp] Warning: %s\n' "$*" >&2
}

die() {
  printf '[coding-tools-mcp] Error: %s\n' "$*" >&2
  exit 1
}

print_help() {
  cat <<'EOF'
Coding Tools MCP - Linux Headless One-Click Installer

Usage:
  curl -fsSL https://raw.githubusercontent.com/lengsukq/coding-tools-mcp/main/scripts/install-linux.sh | bash
  curl -fsSL https://raw.githubusercontent.com/lengsukq/coding-tools-mcp/main/scripts/install-linux.sh | bash -s -- [options]

Common options:
  --version <TAG>        Install a specific version (e.g. v0.3.9; defaults to latest release with Linux assets)
  --install-dir <DIR>    Target install directory (defaults to /usr/local/bin for root, ~/.local/bin otherwise)
  --mirror <URL>         GitHub download mirror prefix (e.g. https://gh-proxy.com/)
  --service              Register and start systemd service after install (system-level for root, --user otherwise)
  --port <PORT>          Set local Global MCP listening port (default 28765)
  --auto-root <DIR>      Register a parent directory for auto-discovery (manages child .git repos; repeatable)
  --from-source          Build zero-GTK headless binary from GitHub source (requires git and Rust cargo)
  --ref <BRANCH|TAG>     Branch or tag to clone with --from-source (default main)
  --archive <FILE>       Install from a local offline tar.gz archive or raw binary
  --no-restart           Do not automatically restart a running systemd service on upgrade
  --uninstall            Uninstall systemd service and remove installed binary (keeps user config)
  -h, --help             Show this help message

Environment variables:
  CODING_TOOLS_MCP_REPO         Override GitHub repository (default lengsukq/coding-tools-mcp)
  CODING_TOOLS_MCP_VERSION      Same as --version
  CODING_TOOLS_MCP_INSTALL_DIR  Same as --install-dir
  GITHUB_MIRROR                 Same as --mirror
  GITHUB_TOKEN                  Optional, avoids anonymous GitHub API rate limits

Examples:
  # Install binary for current user
  curl -fsSL https://raw.githubusercontent.com/lengsukq/coding-tools-mcp/main/scripts/install-linux.sh | bash

  # System-wide systemd service as root + auto-discover all Git repos under /srv/code
  curl -fsSL https://raw.githubusercontent.com/lengsukq/coding-tools-mcp/main/scripts/install-linux.sh | \
    sudo bash -s -- --service --auto-root /srv/code

  # Use a mirror prefix for faster downloads
  curl -fsSL https://gh-proxy.com/https://raw.githubusercontent.com/lengsukq/coding-tools-mcp/main/scripts/install-linux.sh | \
    bash -s -- --mirror https://gh-proxy.com/ --service
EOF
}

parse_args() {
  while [[ $# -gt 0 ]]; do
    case "$1" in
      --version|-v)
        [[ $# -ge 2 ]] || die "--version requires a version tag (e.g. v0.3.9)"
        VERSION="$2"
        shift 2
        ;;
      --install-dir|-d)
        [[ $# -ge 2 ]] || die "--install-dir requires a directory path"
        INSTALL_DIR="$2"
        shift 2
        ;;
      --mirror|-m)
        [[ $# -ge 2 ]] || die "--mirror requires a mirror URL"
        GITHUB_MIRROR="$2"
        shift 2
        ;;
      --archive|-a)
        [[ $# -ge 2 ]] || die "--archive requires a local file path"
        ARCHIVE_PATH="$2"
        shift 2
        ;;
      --ref)
        [[ $# -ge 2 ]] || die "--ref requires a branch name or tag"
        SOURCE_REF="$2"
        shift 2
        ;;
      --from-source)
        FROM_SOURCE="1"
        shift
        ;;
      --service)
        ENABLE_SERVICE="1"
        shift
        ;;
      --no-restart)
        NO_RESTART="1"
        shift
        ;;
      --lan|--pair-pin)
        warn "Option $1 was removed; ignoring."
        shift
        ;;
      --device-name)
        warn "Option --device-name was removed; ignoring."
        shift
        [[ $# -gt 0 ]] && shift
        ;;
      --port|-p)
        [[ $# -ge 2 ]] || die "--port requires a port number"
        PORT="$2"
        shift 2
        ;;
      --auto-root)
        [[ $# -ge 2 ]] || die "--auto-root requires a parent directory path"
        AUTO_ROOTS+=("$2")
        shift 2
        ;;
      --uninstall)
        UNINSTALL="1"
        shift
        ;;
      -h|--help)
        print_help
        exit 0
        ;;
      *)
        die "Unknown option: $1 (use --help for usage)"
        ;;
    esac
  done
}

detect_platform() {
  local os_name arch_name
  os_name="${CODING_TOOLS_MCP_OS:-$(uname -s)}"
  arch_name="${CODING_TOOLS_MCP_ARCH:-$(uname -m)}"

  if [[ "${os_name}" != "Linux" ]]; then
    die "This installer only supports Linux (detected: ${os_name}). Download desktop installers from GitHub Releases for macOS/Windows."
  fi

  case "${arch_name}" in
    x86_64|amd64)
      ARCH="x86_64"
      ;;
    aarch64|arm64)
      ARCH="aarch64"
      ;;
    *)
      die "Unsupported CPU architecture: ${arch_name} (prebuilt supports x86_64 / aarch64, or try --from-source)"
      ;;
  esac
}

resolve_install_dir() {
  if [[ -n "${INSTALL_DIR}" ]]; then
    return
  fi

  if [[ "${EUID:-$(id -u)}" -eq 0 ]]; then
    INSTALL_DIR="/usr/local/bin"
  elif [[ -d "/usr/local/bin" && -w "/usr/local/bin" ]]; then
    INSTALL_DIR="/usr/local/bin"
  else
    INSTALL_DIR="${HOME}/.local/bin"
  fi
}

have_cmd() {
  command -v "$1" >/dev/null 2>&1
}

apply_mirror() {
  local url="$1"
  if [[ -z "${GITHUB_MIRROR}" ]]; then
    printf '%s' "${url}"
    return
  fi
  local prefix="${GITHUB_MIRROR%/}"
  printf '%s/%s' "${prefix}" "${url}"
}

http_get_text() {
  local url="$1"
  if have_cmd curl; then
    if [[ -n "${GITHUB_TOKEN:-}" && "${url}" == https://api.github.com/* ]]; then
      curl -fsSL --connect-timeout "${HTTP_CONNECT_TIMEOUT_SECS}" --max-time "${HTTP_MAX_TIME_SECS}" \
        -H "Accept: application/vnd.github+json" -H "Authorization: Bearer ${GITHUB_TOKEN}" "${url}"
    else
      curl -fsSL --connect-timeout "${HTTP_CONNECT_TIMEOUT_SECS}" --max-time "${HTTP_MAX_TIME_SECS}" \
        -H "Accept: application/vnd.github+json" "${url}"
    fi
  elif have_cmd wget; then
    if [[ -n "${GITHUB_TOKEN:-}" && "${url}" == https://api.github.com/* ]]; then
      wget -qO- --timeout="${HTTP_CONNECT_TIMEOUT_SECS}" --tries="${HTTP_RETRY_COUNT}" \
        --header="Accept: application/vnd.github+json" --header="Authorization: Bearer ${GITHUB_TOKEN}" "${url}"
    else
      wget -qO- --timeout="${HTTP_CONNECT_TIMEOUT_SECS}" --tries="${HTTP_RETRY_COUNT}" \
        --header="Accept: application/vnd.github+json" "${url}"
    fi
  else
    die "Neither curl nor wget was found; please install one first."
  fi
}

http_download_file() {
  local url="$1"
  local dest="$2"
  if have_cmd curl; then
    curl -fL --connect-timeout "${HTTP_CONNECT_TIMEOUT_SECS}" --max-time "${HTTP_MAX_TIME_SECS}" \
      --retry "${HTTP_RETRY_COUNT}" --retry-delay "${HTTP_RETRY_DELAY_SECS}" --progress-bar -o "${dest}" "${url}"
  elif have_cmd wget; then
    wget --timeout="${HTTP_CONNECT_TIMEOUT_SECS}" --tries="${HTTP_RETRY_COUNT}" \
      --waitretry="${HTTP_RETRY_DELAY_SECS}" -O "${dest}" "${url}"
  else
    die "Neither curl nor wget was found; please install one first."
  fi
}

verify_archive_checksum() {
  local raw_archive_url="$1"
  local archive_file="$2"
  local asset_name="${raw_archive_url##*/}"
  local checksums_url
  checksums_url="$(apply_mirror "${raw_archive_url%/*}/SHA256SUMS.txt")"
  local checksums_file="${TMP_DIR}/SHA256SUMS.txt"

  if ! http_download_file "${checksums_url}" "${checksums_file}" 2>/dev/null; then
    warn "SHA256SUMS.txt not provided in this release; skipping checksum verification (normal for older releases)."
    return 0
  fi

  local expected_hash
  expected_hash="$(awk -v name="${asset_name}" '$2 == name || $2 == ("*" name) { print $1; exit }' "${checksums_file}")"
  if [[ -z "${expected_hash}" ]]; then
    warn "No entry for ${asset_name} in SHA256SUMS.txt; skipping verification."
    return 0
  fi

  local actual_hash=""
  if have_cmd sha256sum; then
    actual_hash="$(sha256sum "${archive_file}" | awk '{ print $1 }')"
  elif have_cmd shasum; then
    actual_hash="$(shasum -a 256 "${archive_file}" | awk '{ print $1 }')"
  else
    warn "sha256sum / shasum not found; skipping checksum verification."
    return 0
  fi

  if [[ "${actual_hash,,}" != "${expected_hash,,}" ]]; then
    die "SHA-256 verification failed for ${asset_name}: expected ${expected_hash}, got ${actual_hash}"
  fi
  info "SHA-256 verification passed (${asset_name})"
}

resolve_release_download_url() {
  local suffix="-linux-${ARCH}-headless.tar.gz"

  if [[ "${VERSION}" != "latest" ]]; then
    local tag="${VERSION}"
    [[ "${tag}" == v* ]] || tag="v${tag}"
    local bare="${tag#v}"
    printf 'https://github.com/%s/releases/download/%s/%s-v%s%s' \
      "${REPO}" "${tag}" "${BIN_NAME}" "${bare}" "${suffix}"
    return 0
  fi

  local api_url="https://api.github.com/repos/${REPO}/releases?per_page=15"
  local body=""
  if body="$(http_get_text "${api_url}" 2>/dev/null)"; then
    local matched
    matched="$(
      printf '%s' "${body}" \
        | grep -oE "\"browser_download_url\"[[:space:]]*:[[:space:]]*\"[^\"]+${BIN_NAME}-v[^\"]+${suffix}\"" \
        | head -n 1 \
        | sed -E 's/^"browser_download_url"[[:space:]]*:[[:space:]]*"([^"]+)"$/\1/' \
        || true
    )"
    if [[ -n "${matched}" ]]; then
      printf '%s' "${matched}"
      return 0
    fi
  fi

  # Fallback when GitHub API is rate-limited or unreachable: inspect /releases/latest redirect.
  if have_cmd curl; then
    local latest_url
    latest_url="$(apply_mirror "https://github.com/${REPO}/releases/latest")"
    local effective=""
    if effective="$(curl -fsSLI -o /dev/null -w '%{url_effective}' "${latest_url}" 2>/dev/null)"; then
      local tag="${effective##*/}"
      if [[ "${tag}" == v* ]]; then
        local bare="${tag#v}"
        printf 'https://github.com/%s/releases/download/%s/%s-v%s%s' \
          "${REPO}" "${tag}" "${BIN_NAME}" "${bare}" "${suffix}"
        return 0
      fi
    fi
  fi

  return 1
}

extract_or_stage_binary() {
  local archive="$1"
  local staged="${TMP_DIR}/${BIN_NAME}"

  [[ -f "${archive}" ]] || die "Archive file not found: ${archive}"

  if [[ "${archive}" == *.tar.gz || "${archive}" == *.tgz ]]; then
    have_cmd tar || die "tar is required to extract the archive; please install tar."
    mkdir -p "${TMP_DIR}/unpack"
    tar -xzf "${archive}" -C "${TMP_DIR}/unpack"
    local extracted
    extracted="$(find "${TMP_DIR}/unpack" -type f -name "${BIN_NAME}" | head -n 1 || true)"
    [[ -n "${extracted}" ]] || die "Executable ${BIN_NAME} not found in archive ${archive}"
    cp "${extracted}" "${staged}"
  else
    cp "${archive}" "${staged}"
  fi

  chmod 0755 "${staged}"
  STAGED_BIN="${staged}"
}

build_from_source() {
  have_cmd git || die "--from-source requires git; please install git."
  have_cmd cargo || die "--from-source requires the Rust toolchain (cargo). Install it via: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"

  local clone_url
  clone_url="$(apply_mirror "https://github.com/${REPO}.git")"
  local ref="${SOURCE_REF}"
  if [[ -z "${ref}" ]]; then
    if [[ "${VERSION}" != "latest" ]]; then
      ref="${VERSION}"
      [[ "${ref}" == v* ]] || ref="v${ref}"
    else
      ref="main"
    fi
  fi

  info "Cloning ${REPO} (${ref}) and building zero-GTK headless binary..."
  git clone --depth 1 --branch "${ref}" "${clone_url}" "${TMP_DIR}/src"
  (
    cd "${TMP_DIR}/src/src-tauri"
    cargo build --release --locked --no-default-features --bin "${BIN_NAME}"
  )

  local built="${TMP_DIR}/src/src-tauri/target/release/${BIN_NAME}"
  [[ -x "${built}" ]] || die "Source build did not produce the expected binary: ${built}"
  cp "${built}" "${TMP_DIR}/${BIN_NAME}"
  chmod 0755 "${TMP_DIR}/${BIN_NAME}"
  STAGED_BIN="${TMP_DIR}/${BIN_NAME}"
}

acquire_binary() {
  if [[ -n "${ARCHIVE_PATH}" ]]; then
    info "Using local archive: ${ARCHIVE_PATH}"
    extract_or_stage_binary "${ARCHIVE_PATH}"
    return 0
  fi

  if [[ "${FROM_SOURCE}" == "1" ]]; then
    build_from_source
    return 0
  fi

  local raw_url=""
  if raw_url="$(resolve_release_download_url)"; then
    local download_url
    download_url="$(apply_mirror "${raw_url}")"
    local archive_dest="${TMP_DIR}/${BIN_NAME}-headless.tar.gz"
    info "Downloading prebuilt headless archive (${ARCH}): ${download_url}"
    if http_download_file "${download_url}" "${archive_dest}"; then
      verify_archive_checksum "${raw_url}" "${archive_dest}"
      extract_or_stage_binary "${archive_dest}"
      return 0
    fi
    warn "Prebuilt archive download failed (Linux headless release asset may not be published yet)."
  else
    warn "No GitHub Release containing linux-${ARCH}-headless.tar.gz was found."
  fi

  if have_cmd git && have_cmd cargo; then
    warn "Detected local git and cargo; falling back to building from source..."
    build_from_source
    return 0
  fi

  die "No prebuilt linux-${ARCH} headless archive is available. Choose one option:\n  1) Retry after a release with Linux headless assets is published;\n  2) Install Rust (https://rustup.rs) and pass --from-source;\n  3) Download the archive manually and install offline with --archive <tar.gz>."
}

install_binary_atomically() {
  local staged="$1"
  local target="${INSTALL_DIR}/${BIN_NAME}"
  local tmp_target="${INSTALL_DIR}/.${BIN_NAME}.tmp.$$"

  mkdir -p "${INSTALL_DIR}"
  cp "${staged}" "${tmp_target}"
  chmod 0755 "${tmp_target}"
  # Atomic rename avoids ETXTBSY when upgrading a running daemon.
  mv -f "${tmp_target}" "${target}"
  INSTALLED_BIN="${target}"
}

systemd_is_active() {
  have_cmd systemctl || return 1
  if [[ "${EUID:-$(id -u)}" -eq 0 ]]; then
    systemctl is-active --quiet "${SERVICE_NAME}" 2>/dev/null
  else
    systemctl --user is-active --quiet "${SERVICE_NAME}" 2>/dev/null
  fi
}

systemd_restart() {
  have_cmd systemctl || return 0
  if [[ "${EUID:-$(id -u)}" -eq 0 ]]; then
    systemctl restart "${SERVICE_NAME}"
  else
    systemctl --user restart "${SERVICE_NAME}"
  fi
}

do_uninstall() {
  resolve_install_dir
  local target="${INSTALL_DIR}/${BIN_NAME}"
  if [[ ! -x "${target}" ]] && have_cmd "${BIN_NAME}"; then
    target="$(command -v "${BIN_NAME}")"
  fi

  if [[ -x "${target}" ]]; then
    info "Uninstalling systemd service..."
    if ! "${target}" service uninstall; then
      warn "systemd service uninstall returned non-zero (may not be installed or non-systemd environment); continuing to remove binary."
    fi
    rm -f "${target}"
    info "Removed binary: ${target}"
  else
    warn "${BIN_NAME} not found at ${target} or in PATH."
  fi

  local cfg_dir="${XDG_CONFIG_HOME:-${HOME}/.config}/coding-tools-mcp"
  info "Uninstall complete (config data is kept in ${cfg_dir}; remove manually if desired)."
}

apply_post_install_config() {
  local target="$1"

  if [[ -n "${PORT}" ]]; then
    info "Setting listening port: ${PORT}"
    "${target}" config set port "${PORT}"
  fi

  if [[ ${#AUTO_ROOTS[@]} -gt 0 ]]; then
    local root_dir
    for root_dir in "${AUTO_ROOTS[@]}"; do
      info "Registering parent directory for .git auto-discovery: ${root_dir}"
      "${target}" workspace auto-root add "${root_dir}"
    done
  fi
}

print_next_steps() {
  local target="$1"
  local in_path="0"
  case ":${PATH}:" in
    *":${INSTALL_DIR}:"*) in_path="1" ;;
  esac

  echo ""
  info "Installation complete!"
  if [[ "${in_path}" == "0" ]]; then
    warn "${INSTALL_DIR} is not currently in PATH; add it with:"
    printf '  export PATH="%s:$PATH"\n' "${INSTALL_DIR}"
    printf '  echo '\''export PATH="%s:$PATH"'\'' >> ~/.bashrc\n' "${INSTALL_DIR}"
  fi

  local cmd="${BIN_NAME}"
  [[ "${in_path}" == "1" ]] || cmd="${target}"

  if [[ "${ENABLE_SERVICE}" == "1" ]]; then
    cat <<EOF

Common commands:
  ${cmd} status                              # Check running status and listening address
  ${cmd} workspace auto-root add ~/code      # Auto-manage child .git repos under a parent directory
  ${cmd} workspace list                      # List managed workspaces
EOF
  else
    cat <<EOF

Quick start:
  1. Add a project or auto-discovery directory:
     ${cmd} workspace add /path/to/repo
     # Or auto-manage all Git repos under a parent directory:
     ${cmd} workspace auto-root add ~/code

  2. Start the daemon in the foreground:
     ${cmd} serve

  3. Install as a systemd background service (recommended):
     ${cmd} service install
     # For non-root users to keep running after SSH logout, also run: sudo loginctl enable-linger \$USER
EOF
  fi
}

main() {
  parse_args "$@"

  if [[ "${UNINSTALL}" == "1" ]]; then
    do_uninstall
    exit 0
  fi

  detect_platform
  resolve_install_dir
  TMP_DIR="$(mktemp -d)"

  local was_active="0"
  if systemd_is_active; then
    was_active="1"
  fi

  acquire_binary
  install_binary_atomically "${STAGED_BIN}"
  local target="${INSTALLED_BIN}"

  local installed_ver
  installed_ver="$("${target}" --version 2>/dev/null || echo "${BIN_NAME}")"
  info "Installed ${installed_ver} -> ${target}"

  apply_post_install_config "${target}"

  if [[ "${ENABLE_SERVICE}" == "1" ]]; then
    info "Installing and starting systemd service..."
    "${target}" service install
  elif [[ "${was_active}" == "1" && "${NO_RESTART}" == "0" ]]; then
    info "Detected ${SERVICE_NAME} running; restarting smoothly to load the new version..."
    systemd_restart
  fi

  print_next_steps "${target}"
}

main "$@"
