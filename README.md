# MonsterBrowser

A native Windows 11 browser compiled to a single `.exe`. Built in Rust with WebView2 for rendering and Win32 API for the native chrome — no Electron, no bundled runtime, no installer.

## Architecture

| Component | Technology |
|-----------|-----------|
| Web rendering | WebView2 (Chromium, pre-installed on Windows 11) |
| Native UI (toolbar, tabs, windows) | Win32 API + GDI |
| Bookmarks storage | SQLite |
| Enterprise policy | Windows Registry (`HKLM\SOFTWARE\Policies\Google\Chrome\`) |

**Design principle:** Single-binary distribution. The compiled `MonsterBrowser.exe` (~10 MB) is the whole product — no installer, no bundled runtime, and no dependencies beyond what Windows 11 already provides.

## Features

### Browsing
- Multi-tab browsing with custom GDI-drawn tab bar
- Tab bar position: top or side (toggle in Settings)
- Tab drag-out to new window (reparents WebView2 controller)
- Tab drag-reorder within a window
- Incognito windows (`Ctrl+Shift+N`) with isolated sessions
- Download handling to `~/Downloads`
- DPI-aware, high-DPI scaling
- Windows 11 Mica backdrop effect

### Profiles
- Multiple browser profiles with isolated WebView2 environments (separate cookies, cache, login sessions)
- Profile switching from the toolbar
- Create, rename, and delete profiles
- Profile avatars auto-fetched from connected Google accounts

### Bookmarks
- SQLite-backed storage per profile
- Bookmark bar (`Ctrl+Shift+B`)
- Quick bookmark with `Ctrl+D`
- Import from Chrome, Edge, and Brave

### Extensions
- Install from the Chrome Web Store (CRX format)
- Load unpacked extensions from local directories
- Full Chrome extension API support via WebView2

### Enterprise
- Reads Google/Chrome enterprise policies from the Windows Registry
- Compatible with Google Admin Console and Group Policy (GPO)

## Keyboard Shortcuts

| Shortcut | Action |
|----------|--------|
| `Ctrl+T` | New tab |
| `Ctrl+W` | Close tab |
| `Ctrl+Shift+T` | Reopen closed tab |
| `Ctrl+Tab` | Next tab |
| `Ctrl+Shift+Tab` | Previous tab |
| `Ctrl+1` – `Ctrl+9` | Switch to tab N |
| `Ctrl+L` | Focus address bar |
| `Ctrl+D` | Bookmark current page |
| `Ctrl+Shift+B` | Toggle bookmark bar |
| `Ctrl+R` / `F5` | Reload |
| `Ctrl+Shift+R` | Hard reload (bypass cache) |
| `Ctrl+N` | New window |
| `Ctrl+Shift+N` | New incognito window |
| `Ctrl+=` / `Ctrl+-` | Zoom in / out |
| `Ctrl+0` | Reset zoom |
| `Alt+Left` / `Alt+Right` | Back / Forward |
| `F12` | Open DevTools |
| `Esc` | Stop loading |

## Data Storage

All user data is stored under `%APPDATA%\MonsterBrowser\`:

```
%APPDATA%\MonsterBrowser\
  profiles.json          — list of profiles and metadata
  settings.json          — application settings
  profiles\
    {uuid}\
      data\              — WebView2 user data (cookies, cache, login sessions)
      bookmarks.db       — SQLite bookmarks database
      extensions\        — installed Chrome extensions
      avatar.jpg         — profile picture
```

Each profile's `data\` directory is a fully isolated WebView2 user data folder. Deleting a profile deletes its directory entirely.

## Enterprise Policy Support

MonsterBrowser reads Chrome-compatible enterprise policies from:

```
HKLM\SOFTWARE\Policies\Google\Chrome\
```

Policies are applied at startup. Supported keys:

| Registry Value | Effect |
|---------------|--------|
| `NewTabPageLocation` | Override new tab page URL |
| `HomepageLocation` | Set homepage URL |
| `RestoreOnStartup` | Startup behavior (0 = new tab, 4 = specific pages, 5 = last session) |
| `RestoreOnStartupURLs` | URLs to open on startup (used with `RestoreOnStartup=4`) |
| `ExtensionInstallForcelist` | Force-install extensions by CRX ID |
| `BookmarkBarEnabled` | Show or hide the bookmark bar |
| `BrowserSignin` | Control Google sign-in behavior |

This allows MonsterBrowser to function as a Chrome replacement in managed enterprise environments without changes to existing Admin Console policy configurations.

## Building

**Requirements:**
- Rust stable toolchain with the `x86_64-pc-windows-msvc` target
- Windows 11 (WebView2 is pre-installed; no separate SDK download needed)
- MSVC build tools (via Visual Studio Build Tools or Visual Studio)

**Build:**
```powershell
cargo build --release
```

Output: `target\release\MonsterBrowser.exe`

## Running

```powershell
.\MonsterBrowser.exe
```

Or double-click the `.exe`. No installation step. No PATH setup required. The binary is fully self-contained — WebView2 ships with Windows 11.

## Distribution

Ship `MonsterBrowser.exe` alone. Target machines must be running Windows 11 (WebView2 guaranteed present). No installer, no manifest, no side-by-side assemblies beyond what MSVC links statically.

## Testing

A Python-driven smoke suite lives in [`test-mcp/`](test-mcp/) and drives the real
binary through the Win32 API (launch, send keystrokes, screenshot, assert). See
[`test-mcp/README.md`](test-mcp/README.md) for setup.

```powershell
& ".\test-mcp\.venv\Scripts\python.exe" ".\test-mcp\smoke_test.py"
```

## Planned Features

- [ ] URL history with address bar autocomplete
- [ ] Download manager UI with per-file progress
- [ ] Session restore (reopen tabs from last session)
- [ ] Find in page (`Ctrl+F`)
- [ ] Right-click context menu
- [ ] Security indicator (HTTPS lock icon in address bar)

## Google Account Compatibility

Because rendering is handled by WebView2 (Chromium), Google login works identically to Chrome. Each profile maps to an independent WebView2 user data directory, so multiple Google accounts can be signed in simultaneously across profiles without session bleed.

## License

MIT — see [LICENSE](LICENSE). Third-party crate licenses are collected in [NOTICES.txt](NOTICES.txt).
