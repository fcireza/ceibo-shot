#!/bin/bash
# Builds latest.json (the Tauri updater manifest) in <assets-dir> from the .sig files the signed build jobs produced:
#   ceibo-shot-<v>-macos-universal.app.tar.gz(.sig)   -> darwin-aarch64 and darwin-x86_64 (same universal archive)
#   ceibo-shot-<v>-windows-x86_64-setup.exe(.sig)     -> windows-x86_64
#   ceibo-shot-<v>-linux-x86_64.deb(.sig), .rpm(.sig) -> linux-x86_64-deb and linux-x86_64-rpm (both or neither)
# No .sig file at all (an unsigned release): prints nothing, writes nothing, exits 0.
# A half-signed or malformed set (one pair missing, a .sig without its asset, an empty .sig): error on stderr, exit 1.
# pub_date comes from $PUB_DATE (RFC 3339, UTC) or, when unset, the current time.
# Usage: make-latest-json.sh <version> <notes-file> <assets-dir> <repo-url>   (repo-url like https://github.com/owner/repo)
set -euo pipefail
usage="usage: make-latest-json.sh <version> <notes-file> <assets-dir> <repo-url>"
version="${1:?$usage}"
notes="${2:?$usage}"
dir="${3:?$usage}"
repo_url="${4:?$usage}"
[ -f "$notes" ] || { echo "Missing notes file: $notes" >&2; exit 1; }
[ -d "$dir" ] || { echo "Missing assets dir: $dir" >&2; exit 1; }
pub_date="${PUB_DATE:-$(date -u +%Y-%m-%dT%H:%M:%SZ)}"

python3 -I - "$version" "$notes" "$dir" "$repo_url" "$pub_date" <<'PY'
import json, os, sys

version, notes_path, directory, repo_url, pub_date = sys.argv[1:6]
mac = f"ceibo-shot-{version}-macos-universal.app.tar.gz"
win = f"ceibo-shot-{version}-windows-x86_64-setup.exe"
linux = {kind: f"ceibo-shot-{version}-linux-x86_64.{kind}" for kind in ("deb", "rpm")}
pairs = {"mac": mac, "win": win}
if any(os.path.isfile(os.path.join(directory, a + ".sig")) for a in linux.values()):
    pairs.update(linux)

if not any(name.endswith(".sig") for name in os.listdir(directory)):
    sys.exit(0)  # unsigned release: no manifest

errors = []
sigs = {}
for key, asset in pairs.items():
    asset_path = os.path.join(directory, asset)
    sig_path = asset_path + ".sig"
    has_asset = os.path.isfile(asset_path) and os.path.getsize(asset_path) > 0
    has_sig = os.path.isfile(sig_path)
    if not has_asset:
        errors.append(f"Missing or empty asset: {asset}")
    if not has_sig:
        errors.append(f"Missing signature: {asset}.sig")
        continue
    with open(sig_path, encoding="utf-8") as f:
        sig = f.read().strip()
    if not sig or any(c.isspace() for c in sig):
        errors.append(f"Empty or malformed signature: {asset}.sig")
    sigs[key] = sig

# Any other .sig in the directory is unexpected (a stray or misnamed one).
expected = {asset + ".sig" for asset in pairs.values()}
for name in sorted(os.listdir(directory)):
    if name.endswith(".sig") and name not in expected:
        errors.append(f"Unexpected signature: {name}")

if errors:
    print("\n".join(errors), file=sys.stderr)
    sys.exit(1)

base = f"{repo_url.rstrip('/')}/releases/download/v{version}"
with open(notes_path, encoding="utf-8") as f:
    notes = f.read()
mac_entry = {"signature": sigs["mac"], "url": f"{base}/{mac}"}
manifest = {
    "version": version,
    "notes": notes,
    "pub_date": pub_date,
    "platforms": {
        "darwin-aarch64": dict(mac_entry),
        "darwin-x86_64": dict(mac_entry),
        "windows-x86_64": {"signature": sigs["win"], "url": f"{base}/{win}"},
    },
}
# No bare linux-x86_64: the updater would fall back to it for a copy that is neither package.
for kind, asset in linux.items():
    if kind in sigs:
        manifest["platforms"][f"linux-x86_64-{kind}"] = {"signature": sigs[kind], "url": f"{base}/{asset}"}
out = os.path.join(directory, "latest.json")
with open(out, "w", encoding="utf-8") as f:
    json.dump(manifest, f, ensure_ascii=False, indent=2)
    f.write("\n")
PY
