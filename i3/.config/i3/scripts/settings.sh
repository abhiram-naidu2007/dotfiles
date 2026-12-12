#!/bin/bash
# Settings (Super+I): loka's Settings window, in both sessions. An argument opens a pane:
# settings.sh wifi | network | bluetooth | sound | displays | appearance | keyboard ...
exec "$HOME/.local/bin/loka-settings" "$@"
