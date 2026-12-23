# Installing apps

The launcher only lists apps that have a `.desktop` file (name, icon, command). Whether you get one depends on how the app comes.

| It comes as | Do this | In the launcher |
|---|---|---|
| an apt package | `sudo apt install NAME` | by itself |
| a snap | `sudo snap install NAME` | by itself |
| a `.deb` file | `sudo apt install ./FILE.deb` | by itself |
| an AppImage | `appimg add FILE` | `appimg` does it |
| a `.tar.gz` or a single program | by hand: file in `~/Applications`, link in `~/.local/bin`, entry in `~/.local/share/applications` | only after the last step |

Look in apt first (`apt policy NAME`): those apps get updates with the system. An AppImage never updates by itself.

## appimg
```
appimg add FILE                  install, or replace the older version
appimg add FILE --sha256 HASH    the same, but stop if the download is not the file you expect
appimg add FILE --name NAME      choose the command yourself
appimg list                      what it installed
appimg remove NAME               undo it
```
`add` moves the file to `~/Applications`, makes the command in `~/.local/bin`, and copies the icon and launcher entry out of the AppImage. The app's name in a terminal comes from that entry (`darktable`).

New version: download it and run `appimg add` on it. The old AppImage goes to the trash.

## Safety
- Copy the SHA-256 from the project's download page and pass it with `--sha256`. On GitHub it is next to each file of a release.
- Unpacking runs without network and cannot see your home folder. The app itself is not sandboxed once you start it.
- It never overwrites a command, entry or icon it did not make, and your default apps stay as they were.
- `remove` puts the AppImage in the trash and leaves the app's own settings alone.
