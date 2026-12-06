# WinRust Terminal

The terminal of WinRust, built on the open client of [Warp](https://github.com/warpdotdev/warp): blocks, the input editor with completions, the command palette, split panes, workflows and notebooks, local CLI agents (Claude Code, Codex, Vibe, OpenCode) — with no account, no cloud, no telemetry and no billing.

It is its own cargo workspace (left out of the WinRust workspace) with its own toolchain. The plan of the cut and the phases: [WINRUST-TERMINAL.md](WINRUST-TERMINAL.md) (Russian).

License: this folder is AGPL-3.0 (`LICENSE-AGPL`), except `crates/warpui` and `crates/warpui_core`, which are MIT (`LICENSE-MIT`), as upstream. The rest of WinRust stays MIT OR Apache-2.0.

Build (needs MSVC, CMake, protoc, LLVM/libclang):

```sh
cd plugins/winrust-terminal
CARGO_TARGET_DIR=D:/warp-target cargo build -p warp
```
