# Security

## Reporting a vulnerability

Please report security problems privately, not in a public issue.

1. Open the repository's **Security** tab on GitHub.
2. Choose **Report a vulnerability**.
3. Describe what you found, the system and null version (`null --version`), and steps to reproduce it.

Only the latest released version is supported. There is no bug bounty.

## In scope

- A web page running a null command, or sending input the host treats as coming from the user (see the key-capture script below).
- A web page reading or changing another space's cookies or site data.
- A web page making the bar show a different address than the one loaded.
- A web page starting another app, opening a local file, or starting downloads in ways null is meant to prevent.
- Another local user or program driving a running null through its hand-off channel.
- Anything in null's own files (settings, session, history, bookmarks) being readable or writable where it should not be.

## Out of scope

- Bugs in the web engine itself (WebKit, WebKitGTK, WebView2). Report those to Apple, the WebKitGTK project or Microsoft.
- Attacks that need a program already running as your user with full access to your files.
- The downloads not being notarised (macOS) or code-signed (Windows). That is known and documented.

## Security model

**Pages are rendered by the system web engine.** null does not bundle one. It uses WebKit on macOS, WebKitGTK on Linux and Edge WebView2 on Windows. Security fixes for the engine arrive with your operating system's updates (on Windows, with the WebView2 runtime's own updates), not with null. Keep the system up to date.

**The key-capture script and its secret.** The host cannot see keys typed into a web view, so a script (`assets/page.js`) is injected into the main frame of every page to capture them. It runs in the same JavaScript world as the page, so a page could try to forge its messages. The defences, described in full in [PROTOCOL.md](PROTOCOL.md):

- Every message to the host starts with a secret generated at start-up. It is held in a closure and sent through a function captured before any page script runs.
- Only real key presses (`isTrusted`) are reported.
- The host accepts key messages only from the tab on screen.
- The script never runs in subframes, where a page could prepare the environment to leak the secret. This is why shortcuts do not work while focus is inside an embedded frame.
- The host never trusts an address reported by a page; it asks the web view.

This is a defence inside a shared JavaScript world, not a process boundary. A flaw in it would let a page run browser commands such as opening or closing tabs; it would not by itself give a page access to other sites' data.

**Spaces isolate site data.** Each space has its own cookie and site-data store: a named WebKit data store on macOS (macOS 14 or later), a separate data directory on Windows and Linux. On macOS older than 14, spaces share one store and do not isolate logins.

**Navigation is limited.** Pages can navigate to `http`, `https`, `about`, `blob` and `data` addresses. Local files open only in tabs you opened a file in yourself. Of links to other apps, only `mailto:`, `tel:`, `sms:` and `facetime:` are passed to the system, only from the tab on screen, and at most once every two seconds.

**One window per profile.** A running null listens on a loopback port so a later launch can hand over its addresses. The port and a random secret are written to a file named `instance` in the data folder, readable only by your user on macOS and Linux; on Windows it relies on the permissions of your profile folder. A connection without the secret is ignored, and the channel can only open addresses.

**No telemetry.** null sends nothing to its author and does not check for updates. See [PRIVACY.md](PRIVACY.md).

**Unsigned downloads.** The macOS download is not notarised by Apple and the Windows download is not code-signed. The Releases page carries a `SHA256SUMS` file, and you can build from source instead.

## Not provided

No browser extensions, no password manager integration, no content or tracker blocking, and no built-in list of malicious sites beyond what the system web engine provides.
