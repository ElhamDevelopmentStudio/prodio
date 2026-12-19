#!/usr/bin/env bash
set -euo pipefail

# Stages the host's ffmpeg binary into src-tauri/binaries/ffmpeg-<target-triple>
# so Tauri release builds (`npm run tauri build`) bundle a standalone sidecar.

TRIPLE="$(rustc -vV | awk '/host:/ {print $2}')"
if [[ -z "$TRIPLE" ]]; then
  echo "Could not determine Rust host target triple." >&2
  exit 1
fi

FFMPEG_SRC="${1:-$(command -v ffmpeg || true)}"
if [[ -z "$FFMPEG_SRC" || ! -f "$FFMPEG_SRC" ]]; then
  echo "ffmpeg binary not found. Pass a path as \$1 or install ffmpeg." >&2
  exit 1
fi

OUT_DIR="src-tauri/binaries"
mkdir -p "$OUT_DIR"
DEST="$OUT_DIR/ffmpeg-$TRIPLE"
cp "$FFMPEG_SRC" "$DEST"
chmod +x "$DEST"
echo "Staged FFmpeg sidecar: $DEST"
