#!/bin/bash
# Test loka's Wi-Fi connect and brightness against bus-mock.py. Run inside a private bus, never
# the real one:   dbus-run-session -- loka/dev/bus-test.sh
set -euo pipefail
[ -n "${DBUS_SESSION_BUS_ADDRESS:-}" ] && [ "${DBUS_SESSION_BUS_ADDRESS}" != "unix:path=/run/user/$UID/bus" ] \
  || { echo "run me with: dbus-run-session -- $0" >&2; exit 2; }
here=$(cd "$(dirname "$0")" && pwd)
log=$(mktemp)
trap 'kill "$mock" 2>/dev/null; rm -f "$log"' EXIT
NM_MOCK_LOG=$log /usr/bin/python3 -I "$here/bus-mock.py" &
mock=$!
sleep 0.8
# zbus's Connection::system() follows DBUS_SYSTEM_BUS_ADDRESS: point it at the private bus
DBUS_SYSTEM_BUS_ADDRESS=$DBUS_SESSION_BUS_ADDRESS cargo test --quiet --release --offline \
  --manifest-path "$here/../shell/Cargo.toml" over_mock -- --ignored --test-threads 1
max=$(cat /sys/class/backlight/*/max_brightness 2>/dev/null | head -1)
/usr/bin/python3 -I - "$log" "${max:-0}" <<'EOF'
import json, sys
calls = [json.loads(l) for l in open(sys.argv[1])]
top = int(sys.argv[2])
levels = [c["level"] for c in calls if c["call"] == "SetBrightness"]
if top:
    assert levels and levels[-1] == top, f"brightness ends on the last value: {levels}"
    assert levels == sorted(levels), f"applied in order: {levels}"
    assert len(levels) < 40, f"a drag is coalesced: {len(levels)} calls for 40 values"
    print(f"bus-test: brightness ok ({len(levels)} calls for 40 values, ends at {levels[-1]}/{top})")
adds = [c for c in calls if c["call"] == "AddAndActivateConnection"]
dels = [c for c in calls if c["call"] == "Delete"]
cafe, fails = adds
assert cafe["settings"]["802-11-wireless-security"] == {"key-mgmt": "wpa-psk", "psk": "hunter2-secret"}, cafe
assert cafe["ap"].endswith("/AccessPoint/2"), "picks the strongest access point"
assert cafe["settings"]["connection"] == {"id": "Mock Cafe", "type": "802-11-wireless"}
assert fails["settings"]["802-11-wireless-security"]["key-mgmt"] == "sae"
assert [d["path"] for d in dels] == ["/org/freedesktop/NetworkManager/Settings/2"], "only the failed profile is removed"
assert len(adds) == 2, "an unknown network is not added"
print("bus-test: Wi-Fi ok (WPA2 connects, WPA3 failure cleans up, unknown network refused)")
EOF
