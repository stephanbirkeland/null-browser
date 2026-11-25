# Install

null is built from source. You need two tools first:

- [Rust](https://rustup.rs), which installs with one command from that page. On Windows its installer asks to add the Visual Studio C++ Build Tools; accept.
- Git. On macOS, run `xcode-select --install`. On Windows, get it from [git-scm.com](https://git-scm.com).

## macOS

```bash
git clone https://github.com/stephanbirkeland/null-browser.git
cd null-browser
cargo build --release
./scripts/bundle-macos.sh
open dist/null.app
```

Drag `dist/null.app` to your Applications folder to keep it.

macOS 14 or later is recommended. On older versions everything works except [separate logins per space](Spaces).

## Windows

```powershell
git clone https://github.com/stephanbirkeland/null-browser.git
cd null-browser
cargo build --release
.\target\release\null.exe
```

Windows 11 includes the WebView2 runtime that null uses. Windows 10 usually has it too; if null does not start, install the WebView2 Runtime from Microsoft.

## Linux

Install the WebKitGTK packages first. On Debian and Ubuntu:

```bash
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libxdo-dev
```

Then:

```bash
git clone https://github.com/stephanbirkeland/null-browser.git
cd null-browser
cargo build --release
./target/release/null
```

## Which systems are tested

| System | Status |
|---|---|
| macOS | Developed and tested here. |
| Windows | Builds and passes automated tests. Not yet used day to day. |
| Linux | Builds and passes automated tests. Not yet used day to day. |

If something does not work on Windows or Linux, see [Troubleshooting](Troubleshooting).

## Starting it

Run these from the `null-browser` folder. On Windows, write `.\target\release\null.exe` instead.

| Command | Result |
|---|---|
| `./target/release/null` | Opens with the tabs you had last time. |
| `./target/release/null https://example.com` | Also opens that address. |
| `./target/release/null notes.html` | Also opens a file on your computer. |
| `./target/release/null --incognito` | Private window. No tabs or history are saved. |

On macOS you can simply open `null.app` instead.

**Next:** [Quick start](Quick-start)
