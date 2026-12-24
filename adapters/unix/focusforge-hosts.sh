#!/usr/bin/env bash
set -euo pipefail

# FOCUSFORGE reversible hosts-file domain filter adapter (macOS & Linux).
# Strictly modifies ONLY the block between # BEGIN FOCUSFORGE and # END FOCUSFORGE.
# Always creates a timestamped backup before applying changes.

HOSTS_FILE="${FOCUSFORGE_HOSTS_FILE:-/etc/hosts}"
BEGIN_MARK="# BEGIN FOCUSFORGE"
END_MARK="# END FOCUSFORGE"

usage() {
  echo "Usage: $0 <apply <snippet-file> | status | remove>"
  exit 2
}

strip_block() {
  local src="$1"
  awk -v b="$BEGIN_MARK" -v e="$END_MARK" '
    $0 == b { skip=1; next }
    $0 == e { skip=0; next }
    !skip { print }
  ' "$src"
}

flush_dns() {
  if [[ "$(uname -s)" == "Darwin" ]]; then
    dscacheutil -flushcache || true
    killall -HUP mDNSResponder 2>/dev/null || true
  fi
}

cmd="${1:-}"
case "$cmd" in
  status)
    if grep -qF "$BEGIN_MARK" "$HOSTS_FILE"; then
      echo "FOCUSFORGE block is ACTIVE in $HOSTS_FILE:"
      awk -v b="$BEGIN_MARK" -v e="$END_MARK" '$0==b{p=1} p{print} $0==e{p=0}' "$HOSTS_FILE"
    else
      echo "FOCUSFORGE block is NOT active in $HOSTS_FILE."
    fi
    ;;
  apply)
    snippet="${2:-}"
    [[ -n "$snippet" && -f "$snippet" ]] || usage
    backup="${HOSTS_FILE}.focusforge.bak.$(date +%Y%m%d%H%M%S)"
    cp "$HOSTS_FILE" "$backup"
    tmp="$(mktemp)"
    strip_block "$HOSTS_FILE" > "$tmp"
    {
      echo ""
      cat "$snippet"
    } >> "$tmp"
    cat "$tmp" > "$HOSTS_FILE"
    rm -f "$tmp"
    flush_dns
    echo "Applied FOCUSFORGE hosts block to $HOSTS_FILE (backup: $backup)."
    ;;
  remove)
    backup="${HOSTS_FILE}.focusforge.bak.$(date +%Y%m%d%H%M%S)"
    cp "$HOSTS_FILE" "$backup"
    tmp="$(mktemp)"
    strip_block "$HOSTS_FILE" > "$tmp"
    cat "$tmp" > "$HOSTS_FILE"
    rm -f "$tmp"
    flush_dns
    echo "Removed FOCUSFORGE hosts block from $HOSTS_FILE (backup: $backup)."
    ;;
  *)
    usage
    ;;
esac
