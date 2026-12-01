# Install

The current version is 0.9.0, the first public version.

## Download

Ready-made downloads are on the **[Releases page](https://github.com/stephanbirkeland/null-browser/releases)**. Pick the file for your system:

| System | File | Notes |
|---|---|---|
| macOS | `null-0.9.0-macos.dmg` (or the `.zip`) | One app for Apple silicon and Intel Macs. |
| Windows | `null-0.9.0-windows-x86_64.zip` | 64-bit Windows 10 and 11. |
| Linux | `null-0.9.0-linux-amd64.deb` | Debian, Ubuntu and relatives. |
| Linux | `null-0.9.0-linux-x86_64.tar.gz` | Other distributions. |

`SHA256SUMS` on the same page lists a checksum for each file.

If the Releases page has no download for your system, [build from source](Install#build-from-source).

### macOS

1. Open the `.dmg` and drag `null.app` to your Applications folder.
2. **The first time**, right-click (or <kbd>Ctrl</kbd>-click) `null.app`, choose **Open**, then **Open** again. A plain double-click is refused with a message that the developer cannot be verified.
3. If the right-click gives no **Open** button, which is the case on recent macOS versions: open **System Settings > Privacy & Security**, scroll down to the message about null, and choose **Open Anyway**.

This is needed once. The reason: the app is not notarised by Apple. It is the same program you get by building from source.

macOS 11 or later is required. macOS 14 or later is recommended: on older versions everything works except [separate logins per space](Spaces).

### Windows

1. Unzip the file anywhere, for example into your user folder.
2. Run `null.exe`.
3. **The first time**, Windows SmartScreen may show "Windows protected your PC". Choose **More info**, then **Run anyway**.

The reason: the program is not code-signed.

Windows 11 includes the WebView2 runtime that null uses. Windows 10 usually has it too; if null does not start, install the WebView2 Runtime from Microsoft.

### Linux

On Debian and Ubuntu, install the `.deb`. It pulls in the libraries it needs and adds null to the application menu:

```bash
sudo apt install ./null-0.9.0-linux-amd64.deb
null
```

On other distributions, unpack the `.tar.gz` and run the program inside it:

```bash
tar -xzf null-0.9.0-linux-x86_64.tar.gz
./null-0.9.0-linux-x86_64/null
```

The `.tar.gz` needs WebKitGTK 4.1, GTK 3 and libxdo from your distribution's packages.

## Which systems are tested

| System | Status |
|---|---|
| macOS | Developed and used day to day here. |
| Windows | Builds, and the app is started by an automated check in CI. Not used day to day. The download has not been installed by hand. |
| Linux | Builds, and the app is started by an automated check in CI. Not used day to day. The downloads have not been installed by hand. |

If something does not work, see [Troubleshooting](Troubleshooting) and [Known limits](Known-limits).

## Make null your default browser

| System | How |
|---|---|
| macOS | Open `null.app` once from the Applications folder. Then choose null under **System Settings > Desktop & Dock > Default web browser**. |
| Linux | With the `.deb` installed, choose null in your desktop's default applications settings, or run `xdg-settings set default-web-browser null-browser.desktop`. For the `.tar.gz`, see below. Not yet tested by hand. |
| Windows | Not possible yet. null does not register itself as a browser on Windows. |

With null as the default browser, a link clicked in another app opens as a new tab in the null window that is already running.

**Linux with the `.tar.gz`:** the folder contains `null-browser.desktop` and `null-browser.png`. Put `null` somewhere on your `PATH`, copy the `.desktop` file to `~/.local/share/applications/` and the picture to `~/.local/share/icons/hicolor/256x256/apps/`, then run the `xdg-settings` command above.

## Starting it

On macOS and Windows, open the app. From a terminal, the program is called `null`. If it is not on your `PATH`, write the full path to it, for example `/Applications/null.app/Contents/MacOS/null` on macOS.

| Command | Result |
|---|---|
| `null` | Opens with the tabs you had last time. |
| `null https://example.com` | Also opens that address. |
| `null notes.html` | Also opens a file on your computer. |
| `null --incognito` | Private window. No tabs, history or logins are kept. |
| `null --version` | Prints the version, for example `null 0.9.0`. |
| `null --help` | Prints these options. |

There is one window per profile. If null is already running, starting it again opens the address as a new tab in that window and brings it forward. A private window is always separate.

On Windows the text appears after the prompt has come back, because the program is built as a window app. Press <kbd>Enter</kbd> to get a clean prompt.

## Build from source

You need two tools first:

- [Rust](https://rustup.rs), which installs with one command from that page. On Windows its installer asks to add the Visual Studio C++ Build Tools; accept.
- Git. On macOS, run `xcode-select --install`. On Windows, get it from [git-scm.com](https://git-scm.com).

### macOS

```bash
git clone https://github.com/stephanbirkeland/null-browser.git
cd null-browser
cargo build --release
./scripts/bundle-macos.sh
open dist/null.app
```

Drag `dist/null.app` to your Applications folder to keep it. An app you built yourself opens without the first-launch step.

### Windows

```powershell
git clone https://github.com/stephanbirkeland/null-browser.git
cd null-browser
cargo build --release
.\target\release\null.exe
```

### Linux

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

**Next:** [Quick start](Quick-start)
