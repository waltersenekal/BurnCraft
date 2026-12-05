# Privacy

BurnCraft does not collect telemetry, analytics or crash reports. It has no user accounts and does
not contact a BurnCraft server.

## Data stored on your computer

- Settings, window state and recovery files, in the app's data folder (`%APPDATA%\BurnCraft\data` on
  Windows, `~/Library/Application Support/BurnCraft` on macOS, `~/.local/share/burncraft` on Linux).
- `crash.log` and `startup.log` in the same folder, written only when the app needs to explain a
  failure.
- Project files and imported images, wherever you save them.

Nothing in those files is uploaded automatically.

## Network access

BurnCraft uses the network only for things you ask it to do:

- Talking to a laser controller you configure, such as a Ruida controller over Ethernet.
- The optional remote-monitoring page, which is served on your local network while it is enabled.
- Opening a link in your browser when you click one.

File import, image processing and the camera stay on your computer.

## Contact

Open an issue at <https://github.com/waltersenekal/BurnCraft/issues>.
