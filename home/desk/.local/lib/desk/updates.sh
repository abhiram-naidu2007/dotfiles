#!/bin/bash
n=$(LC_ALL=C apt list --upgradable 2>/dev/null | grep -c -- '-security')
[ "$n" -gt 0 ] || exit 0
s=updates; [ "$n" -eq 1 ] && s=update
notify-send -a Updates -u low -i software-update-available "$n security $s waiting" "Open Settings > Software Update when you have time."
