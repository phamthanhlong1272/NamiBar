# NamiBar

**A floating toolbar for Windows 10 and 11.** Turn down music during a call, find a line you copied earlier, or send a note to the right AI session without leaving your work.

[**Download for Windows x64**](https://github.com/phamthanhlong1272/NamiBar/releases/download/v0.6.0/NamiBar-0.6.0-x64.zip) · [Watch the 15-second tour](https://github.com/phamthanhlong1272/NamiBar/releases/download/v0.6.0/NamiBar-tour-en.mp4) · [Quick start](GUIDE.en.md) · [MIT license](LICENSE)

[![NamiBar for Windows, showing the English home panel](docs/promo/introduction.png)](https://github.com/phamthanhlong1272/NamiBar/releases/latest)

## Try it in a minute

1. Extract the ZIP to a folder you plan to keep, then open **NamiBar.exe**. Windows may warn you because the executable is unsigned.
2. Hover over the floating bar. Pin the panel to keep it open, or drag the grip beside the logo to move it.
3. Choose English or Vietnamese in Settings. Open **Quick Settings** to change the size or move the bar to the side of your screen.

## Take a closer look

[![Watch NamiBar control app volume, filter clipboard history and preview an AI note](docs/promo/tour.gif)](docs/promo/NamiBar-introduction-en.mp4)

| Find a previous copy | Review a note before sending |
| --- | --- |
| ![English clipboard history with example text](docs/promo/clipboard.png) | ![English session picker with example projects](docs/promo/sessions.png) |
| Filter clipboard history, pin frequent snippets and edit text before pasting. | Pick a Codex or Claude Code session and check the destination before you send. |

The screenshots and tour use the app’s English interface with sample data. [Download the MP4](docs/promo/NamiBar-introduction-en.mp4) or [view the full gallery](docs/promo/).

## Keyboard shortcuts

| Default shortcut | Action |
| --- | --- |
| **Ctrl + Alt + A** | Capture a region and mark it up with arrows, text or blur. |
| **Ctrl + Alt + F** | Find a window, calculate a result or open the developer tools. |
| **Ctrl + Alt + I** | Open the AI panel. |

## What stays on your PC

Local file indexing and saving clipboard history are off by default. Recent screenshots stay in memory until you clear them or quit. AI questions use your installed CLI and may count against your provider’s allowance. [Read the setup and privacy guide](GUIDE.en.md).

## Build and contribute

NamiBar uses Rust, Direct2D and DirectComposition. Install stable Rust for `x86_64-pc-windows-msvc`, the Visual C++ build tools and the Windows SDK. Run `cargo build --release --locked --bin namibar` from the repository root. The executable is in `target/release`. Run `./tools/package_namibar.ps1` to include the license and notices.

[Report a problem](https://github.com/phamthanhlong1272/NamiBar/issues) with your Windows version, display scaling and steps to reproduce it. Remove sensitive information from screenshots.

NamiBar is an independent project based on [NotchNeik 2.2.3](https://github.com/toolbykien/NotchNeik). See the [MIT license](LICENSE) and [third-party notices](THIRD-PARTY-NOTICES.txt).

[User guide in Vietnamese](NAMIBAR.md) · [Release notes](https://github.com/phamthanhlong1272/NamiBar/releases/latest)
