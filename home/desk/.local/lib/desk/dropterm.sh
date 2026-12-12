#!/bin/sh
# Drop-down terminal: Super+` shows it over whatever is open, the same key hides it again.
# It is one terminal that keeps running, so its shell and history stay.
exec "$HOME/.local/bin/desk" toggle 'dev\.rice\.dropterm' ghostty --class=dev.rice.dropterm --gtk-single-instance=false
