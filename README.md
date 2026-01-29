# smarthome-cli

A command-line interface for controlling Matter smart home devices.

## Features

- **Device Discovery** — Find Matter devices on your local network via mDNS
- **Multi-Admin Commissioning** — Add devices to your CLI's fabric alongside Apple Home
- **Device Control** — On/off, brightness, color temperature, RGB color
- **Room Grouping** — Organize devices by room for batch control
- **SQLite Cache** — Friendly device names and persistent configuration

## Installation

```bash
# From source
cargo install --path .

# Or with cargo install (once published)
cargo install smarthome-cli
```

## Quick Start

```bash
# Initialize the controller (one-time setup)
smarthome init

# Discover devices on your network
smarthome discover

# Commission a device (get pairing code from Apple Home → Device → Enable Pairing Mode)
smarthome commission 1577-384-0075 --name "Living Room Light"

# Control devices
smarthome on "Living Room Light"
smarthome off "Living Room Light"
smarthome set "Living Room Light" 50%
smarthome set "Living Room Light" warm

# Manage devices
smarthome devices list
smarthome devices rename "Living Room Light" "Main Light"
smarthome devices move "Main Light" "Living Room"

# Control by room
smarthome room-control "Living Room" on
smarthome room-control "Living Room" 75%
```

## Commands

| Command | Description |
|---------|-------------|
| `smarthome init` | Initialize controller (create fabric certificates) |
| `smarthome discover` | Find Matter devices on network |
| `smarthome commission <code>` | Add device to this controller's fabric |
| `smarthome devices list` | List all registered devices |
| `smarthome devices add <id> --name <name>` | Add device to database |
| `smarthome devices remove <name>` | Remove device from database |
| `smarthome devices rename <old> <new>` | Rename a device |
| `smarthome devices move <device> <room>` | Assign device to room |
| `smarthome on <device>` | Turn device on |
| `smarthome off <device>` | Turn device off |
| `smarthome toggle <device>` | Toggle device state |
| `smarthome set <device> <value>` | Set brightness/color |
| `smarthome status [device]` | Get device status |
| `smarthome room list` | List all rooms |
| `smarthome room show <name>` | Show devices in room |
| `smarthome room-control <room> <action>` | Control all devices in room |

## Set Values

The `set` command accepts various formats:

```bash
# Brightness (0-100)
smarthome set light 75
smarthome set light 75%

# Color temperature
smarthome set light warm        # 2700K
smarthome set light cool        # 6500K
smarthome set light daylight    # 5000K
smarthome set light 4000K

# RGB colors
smarthome set light red
smarthome set light "#FF5500"
```

## Multi-Admin (Using with Apple Home)

Matter devices support "Multi-Admin" — they can be controlled by multiple ecosystems simultaneously. To add a device that's already in Apple Home:

1. Open the **Home** app on your iPhone/iPad
2. Long-press the device → **Device Settings**
3. Scroll down → **Enable Pairing Mode**
4. Note the **Manual Pairing Code** (e.g., `1577-384-0075`)
5. Run: `smarthome commission 1577-384-0075 --name "Device Name"`

The device will now respond to both Apple Home AND this CLI.

## Configuration

Config and data are stored in:
- macOS: `~/Library/Application Support/dev.kvnw.smarthome/`
- Linux: `~/.config/smarthome/`

```
smarthome/
├── devices.db      # SQLite database (device names, rooms)
└── certs/          # Matter fabric certificates
    ├── ca.pem
    ├── ca.key
    ├── controller.pem
    └── controller.key
```

## Development Status

**Current:** MVP with stub Matter protocol implementation

**Working:**
- CLI structure and argument parsing
- SQLite device database
- mDNS device discovery
- Controller initialization

**TODO:**
- [ ] Full Matter protocol implementation (using rust-matc)
- [ ] PASE/CASE session establishment
- [ ] Device commissioning
- [ ] Cluster command execution (OnOff, LevelControl, ColorControl)
- [ ] Subscription-based status updates

## Credits

- [rust-matc](https://github.com/tom-code/rust-matc) — Rust Matter controller library
- [mdns-sd](https://github.com/keepsimple1/mdns-sd) — mDNS/DNS-SD in Rust
- [clap](https://github.com/clap-rs/clap) — CLI argument parsing

## License

MIT
