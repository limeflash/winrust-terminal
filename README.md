<h1 align="center">WinRust Terminal</h1>

<p align="center">
  <img alt="Windows 10 and 11, x64" src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-14b8a6?style=flat-square&logo=windows&logoColor=white&labelColor=0f172a">
  <img alt="Written in Rust" src="https://img.shields.io/badge/Rust-1.94-14b8a6?style=flat-square&logo=rust&logoColor=white&labelColor=0f172a">
  <img alt="License: AGPL-3.0" src="https://img.shields.io/badge/license-AGPL--3.0-14b8a6?style=flat-square&labelColor=0f172a">
  <a href="https://github.com/warpdotdev/warp"><img alt="Fork of warpdotdev/warp" src="https://img.shields.io/badge/fork%20of-warpdotdev%2Fwarp-14b8a6?style=flat-square&logo=github&logoColor=white&labelColor=0f172a"></a>
</p>

<p align="center">
  <sub>English · <a href="README.ru.md">Русский</a></sub>
</p>

<h2 align="center">Warp's terminal, without the account and the cloud.</h2>

<p align="center">
  The terminal of <a href="https://github.com/limeflash/winrust-re">WinRust RE</a>, built on the open client of <a href="https://github.com/warpdotdev/warp">Warp</a>. Everything that makes Warp good to work in stays: blocks, a real input editor, completions, the command palette, workflows, split panes. Everything that needs Warp's servers goes: no sign-in, no telemetry, no credits, no plans. It runs on your machine and talks to nobody.
</p>

<p align="center">
  <img src="docs/design/01-main.png" width="960" alt="Design of the main window: a rail with running agents, the library and the project tree; blocks of commands with their exit codes; a completion popup over the input editor; a Claude Code session in a split pane with a bar to approve its edit">
</p>

<p align="center"><sub>Pictures on this page are design mockups in the WinRust style, not screenshots yet.</sub></p>

> [!WARNING]
> Work in progress. The first release (v0.1.0) is Warp's open-source client with the account replaced by a local identity and every warp.dev address switched off; the cloud parts are being cut out and the WinRust look comes after that. See [the plan](WINRUST-TERMINAL.md).

## What stays from Warp

- **Blocks.** Every command and its output are one block: exit code, time, copy, rerun, find inside it, select across it.
- **The input editor.** Multi-line editing like in a code editor, syntax highlighting, completions for hundreds of commands from Warp's command specs, suggestions from your history as ghost text, Ctrl+R search.
- **Command palette** for everything the window can do, and for files, workflows and history.
- **Tabs and split panes**, launch layouts that open several panes with their commands at once, undo for a closed pane.
- **Workflows, notebooks and environment variables**, kept in a local database instead of Warp Drive.
- **Warpify** for ssh and subshells: blocks and completions on the remote side too.
- **Themes**, custom keybindings, Vim keys in the editor.
- **Local command-line agents.** Claude Code, Codex, Mistral Vibe and OpenCode run in their own panes; the terminal shows their state through their hooks and OSC 777 notifications.
- **MCP servers** from the usual config files (`.claude.json`, Codex config, `.agents/.mcp.json`).
- **Code view and review**: open a file from the output, see and revert the diff an agent made.

## What is gone

| Removed | Why |
|---|---|
| Account, sign-in, sign-out, teams, referrals | Nothing to sign in to; a local identity takes the account's place and nothing is ever wiped on "log out" |
| Warp's built-in AI: Agent Mode, cloud agents, credits, billing, plans | It runs only on Warp's servers. Your own agents in the terminal stay |
| Warp Drive sync, sharing, shared sessions | Your workflows and notebooks stay, locally |
| Telemetry, crash reports, Warp's auto-update | WinRust updates the terminal from this repository's releases |

## Coming from WinRust

<table>
<tr>
<td width="50%"><img src="docs/design/02-palette.png" alt="Command palette design: workflows, actions, history and files in one list; the chosen workflow's parameters are filled in the preview"></td>
<td width="50%"><img src="docs/design/03-agents.png" alt="Agents screen design: each local agent's state, the steps it took, and the changes it made with revert and commit"></td>
</tr>
<tr>
<td><b>One palette</b> for actions, workflows, files, history and agents. A workflow fills its parameters right in the preview.</td>
<td><b>Agents in one place</b>: who waits for you, who works, what they changed. Approve an edit without hunting for the prompt.</td>
</tr>
<tr>
<td><img src="docs/design/04-settings.png" alt="Settings design: no account pages; agents found on this PC with their hooks, and a card saying nothing leaves this PC"></td>
<td valign="middle">

- The WinRust look: the same colours, type and controls as the rest of the desktop, light and dark.
- **Send to agent** on a failed block: its command and output go into your agent's prompt.
- An **approval bar** under an agent's pane.
- Notifications on the WinRust bar when an agent waits or finishes.
- Ctrl+Alt+T and "Open in Terminal" in the file manager open it.

</td>
</tr>
</table>

## Install

With [WinRust RE](https://github.com/limeflash/winrust-re/releases/latest): tick **Terminal** in the installer. It downloads the latest release of this repository (`WinRustTerminal-x64.zip`, 148 MB), checks it against the release's SHA-256 and unpacks it into `Program Files\winrust-terminal`. WinRust's daily update brings newer releases without closing open terminal windows. Without internet the installer puts in WinRust's old built-in terminal, and the next update replaces it.

Or by hand: unpack the zip from [Releases](https://github.com/limeflash/winrust-terminal/releases/latest) anywhere and run `warp-oss.exe`.

## Build

Needs Windows 10/11 x64, the Rust toolchain from `rust-toolchain.toml`, MSVC with the Windows SDK, CMake, protoc and LLVM (libclang).

```powershell
winget install Kitware.CMake Google.Protobuf LLVM.LLVM jqlang.jq
$env:LIBCLANG_PATH = 'C:\Program Files\LLVM\bin'
$env:CARGO_TARGET_DIR = 'D:\warp-target'   # optional: a disk with room, the debug build is large
cargo build -p warp --bin warp-oss
```

The first debug build takes one to two hours, then a few minutes.

## Branches

- `winrust-terminal` — this terminal; the default branch.
- `master` — follows [warpdotdev/warp](https://github.com/warpdotdev/warp) unchanged; upstream fixes are merged from it.

## License

AGPL-3.0, as Warp's client ([LICENSE-AGPL](LICENSE-AGPL)); `crates/warpui` and `crates/warpui_core` are MIT ([LICENSE-MIT](LICENSE-MIT)). The source of every build is this repository.

Built on the work of the [Warp](https://www.warp.dev) team. WinRust Terminal is not made, endorsed or supported by Warp; Warp is their trademark.
