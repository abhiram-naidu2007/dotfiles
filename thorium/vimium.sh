#!/bin/bash
set -euo pipefail
dest="$HOME/.local/share/thorium-ext/vimium-c"
url="https://clients2.google.com/service/update2/crx?response=redirect&prodversion=140.0&acceptformat=crx2,crx3&x=id%3Dhfjbmagddngcpeloejdejnfgbamkjaeg%26uc"
if [ ! -f "$dest/manifest.json" ]; then
    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' EXIT
    curl -fsSL -o "$tmp/v.crx" "$url"
    unzip -q -o "$tmp/v.crx" -d "$tmp/out" 2>/dev/null || true
    [ -f "$tmp/out/manifest.json" ] || { echo "vimium-c: download failed" >&2; exit 1; }
    mkdir -p "$(dirname "$dest")"
    rm -rf "$dest"
    mv "$tmp/out" "$dest"
fi
python3 -I - "$dest/background/settings.js" <<'PY'
import sys
path = sys.argv[1]
src = open(path).read()
youtube = '{passKeys:"j k l f m c t i , . < > N P 0 1 2 3 4 5 6 7 8 9",pattern:":https://www.youtube.com/watch"}'
if youtube in src:
    sys.exit(0)
anchor = 'exclusionRules:[{passKeys:"",pattern:":https://mail.google.com/"}]'
if src.count(anchor) != 1:
    sys.exit("vimium-c: default exclusion rules not found; settings.js changed upstream")
open(path, "w").write(src.replace(anchor, 'exclusionRules:[' + youtube + ',{passKeys:"",pattern:":https://mail.google.com/"}]'))
print("vimium-c: YouTube keys pass through (restart Thorium)")
PY
