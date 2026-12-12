#!/bin/bash
# desk net: does a connection reach the internet, or does it stop at a sign-in page?
#   desk net probe [IFACE]   one line: online | portal [URL] | offline
#                            IFACE: ask through that interface only (curl binds to it with
#                            SO_BINDTODEVICE, no root needed), so Wi-Fi cannot answer for a cable
#   desk net signin [NAME]   after joining NAME: wait for an answer, and if a sign-in page stands
#                            in the way, offer to open it (loka runs this on every new Wi-Fi)
# The one place this is decided: loka's Network page, Settings and the sign-in prompt use it.
CHECK=http://connectivitycheck.gstatic.com/generate_204

# The address comes from the network itself: only ever a web page, never file:// or an app's scheme.
web() { case $1 in http://*|https://*) printf '%s' "$1" ;; esac; }

probe() {
  local iface=$1 bind=() out code url gw
  if [ -n "$iface" ]; then
    [[ $iface =~ ^[A-Za-z0-9._-]{1,15}$ ]] || { echo offline; return; }
    bind=(--interface "if!$iface")                       # if!: that interface or nothing, never a host name
  fi
  ask() { curl -s -m "$1" "${bind[@]}" -o /dev/null -w '%{http_code} %{redirect_url}' "$2" 2>/dev/null; }
  # 1. the usual check: 204 means the internet; a redirect or a page of its own means a portal
  out=$(ask 3 "$CHECK"); code=${out%% *}; url=${out#* }
  case $code in
    204) echo online; return ;;
    30?) echo "portal $(web "$url")"; return ;;
    ''|000) ;;
    *) echo portal; return ;;
  esac
  # 2. no answer: names may not resolve before sign-in. An address needs no DNS; 1.1.1.1 sends
  #    plain http to its own https page, anything else that redirects it is a portal.
  out=$(ask 2 http://1.1.1.1/); code=${out%% *}; url=${out#* }
  case $code in
    ''|000) ;;
    30?) case $url in https://1.1.1.1*|https://one.one.one.one*) echo online ;; *) echo "portal $(web "$url")" ;; esac; return ;;
    *) echo online; return ;;
  esac
  # 3. nothing gets out: the router may still point at its login page
  gw=$(ip -4 route show default ${iface:+dev "$iface"} 2>/dev/null | awk '{for (i = 1; i < NF; i++) if ($i == "via") {print $(i + 1); exit}}')
  if [ -n "$gw" ]; then
    url=$(web "$(curl -s -m 2 "${bind[@]}" -o /dev/null -w '%{redirect_url}' "http://$gw/" 2>/dev/null)")
    [ -n "$url" ] && { echo "portal $url"; return; }
  fi
  echo offline
}

signin() {
  local r i
  for i in 1 2 3 4; do                                   # a fresh connection may need a moment
    r=$(probe)
    case $r in online) return 0 ;; portal*) break ;; esac
    [ "$i" -lt 4 ] && sleep 3
  done
  [[ $r == portal* ]] || return 0                         # no internet at all: nothing to sign in to
  local url=${r#portal}; url=${url# }
  local act
  act=$(notify-send -a Wi-Fi -i network-wireless -u critical -h string:sound-name:dialog-question -A "open=Sign in" \
        "Network sign-in required" "${1:+$1 — }Open the sign-in page to get internet access")
  [ "$act" = open ] && setsid xdg-open "${url:-$CHECK}" </dev/null >/dev/null 2>&1
  return 0
}

case "${1:-}" in
  probe)  probe "${2:-}" ;;
  signin) signin "${2:-}" ;;
  *)      sed -n '2,8p' "$0" | sed 's/^# \{0,1\}//'; exit 1 ;;
esac
