"""Settings: one window for the whole desktop, laid out like macOS System Settings.

    loka-settings [PANE]     open (or raise) the window, on PANE: wifi network bluetooth sound
                             displays appearance notifications battery lock keyboard trackpad
                             shortcuts datetime storage about
    loka-settings --defaults write niri's input and display files if they are missing

GTK 4 and libadwaita from the system (/usr/bin/python3: the conda python has no gi). Colours
come from the world's ~/.config/gtk-4.0/gtk.css. Network state is read live from
NetworkManager (libnm); passwords go to it over D-Bus, never on a command line.

Where each setting lives:
  ~/.config/loka/shell.json    loka's own (clock, sounds, toasts, night light, terminal);
                               `loka msg config` makes loka take it in at once
  ~/.config/loka/input.json  -> ~/.config/niri/input.kdl     keyboard, trackpad, mouse
  ~/.config/loka/display.json -> ~/.config/niri/display.kdl  resolution, refresh, scale
  ~/.config/loka/idle.env      lock and screen-off times (loka-idle)
niri reloads its included files by itself. Every generated file is checked with
`niri validate` before it replaces the old one, so a bad value can never break the session.
"""
import gi

# before any module of the package imports from gi.repository
gi.require_version("Gtk", "4.0")
gi.require_version("Adw", "1")
gi.require_version("NM", "1.0")
