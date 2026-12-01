<div align="center">

# dogit

**A deliberate, responsive Git workbench for the terminal.**

Stage the lines you mean. Read the diff that matters. Understand the history you inherited.

[![Rust 1.97+](https://img.shields.io/badge/rust-1.97%2B-dea584?logo=rust&logoColor=white)](rust-toolchain.toml)
[![License: MIT](https://img.shields.io/badge/license-MIT-82d7e9)](Cargo.toml)
[![Platforms](https://img.shields.io/badge/platform-macOS%20%7C%20Linux-53667e)](Cargo.toml)
[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-83dca2)](src/lib.rs)

<sub><a href="#install">Install</a> · <a href="#usage">Usage</a> · <a href="#keybindings">Keybindings</a> · <a href="#configuration">Configuration</a></sub>

<img src="docs/screenshots/history.png" alt="dogit's history view: a commit graph, a conventional-commit badge, the selected commit's preview and its syntax-highlighted diff" width="100%">

<sub>History: the commit graph, an inline commit preview, and the full diff — without leaving the list.</sub>

</div>

dogit is a Git workbench for people who already like the terminal. It makes the slow parts of Git fast and the fiddly parts calm: reading a diff closely, staging exactly the lines you meant, and working out where a branch came from — all without leaving the keyboard.

It is a single Rust binary that drives the `git` you already have. Your config, hooks, credential helpers and signed commits keep working. There is no repository database to build, no daemon to run, no telemetry to opt out of, and no config file to keep in sync.

```console
$ dogit                # review and stage changes
$ dogit log            # read history
$ dogit compare main feature/csv-export
```

## Highlights

- **Diff first.** Syntax-highlighted unified or split diffs, wrapped by default, with hunk-aware navigation (`[` / `]`), a focus border that tells additions from deletions at a glance, and optional [delta](https://github.com/dandavison/delta) or [difftastic](https://github.com/Wilfred/difftastic) rendering.
- **Exact staging.** Stage whole files, a single hunk, or the changed lines you marked. dogit builds a minimal patch, applies it to a temporary index under Git's own index lock, and verifies that neither the index nor the working tree moved underneath it. Discards are guarded the same way.
- **The whole loop, not a viewer.** Commit or amend, fetch / pull / push, create / switch / rename / delete branches, set upstreams, stash and pop, browse worktrees, cherry-pick, revert, merge, rebase, continue or abort. Commit messages can be written in dogit's own editor or in `$GIT_EDITOR`.
- **History that reads like history.** A lane-colored commit graph, four-line commit cards, conventional-commit badges, an inline preview with author, date, stats and message, plus full-message inspection and signature status.
- **Compare anything.** `dogit compare main HEAD~3`, or pin a commit in the history and compare the selection against it. The same machinery powers branch overviews and commit inspection.
- **Images and GitHub.** Preview PNG, JPEG, GIF, WebP, BMP, ICO and TIFF files right in the pane. On GitHub remotes, dogit adds author avatars, commit links and verified badges.
- **Feels native.** Truecolor with graceful 256/16-color fallback, mouse support, Nerd Font file icons, sub-cell scrollbars, reduced-motion support, and shell completions for bash, zsh, fish, elvish and PowerShell.
- **Safe by construction.** `#![forbid(unsafe_code)]`, no libgit2, no telemetry, and no network requests beyond optional GitHub metadata for avatars and verification.

## A closer look

### Stage what you mean

Whole files, one hunk, or just the two lines that belong in this commit. Marked lines stay visibly marked, and the file tree tells you what is staged and what is not.

![dogit changes view with a file tree on the left and a multi-hunk diff on the right](docs/screenshots/changes.png)

### Compare revisions

Point dogit at any two commit-ish things — branches, tags, `HEAD~3`, short SHAs — or pin a commit in the history and compare the selection against it. The compare view is read-only, so you can wander without consequences.

![dogit comparing main with a feature branch](docs/screenshots/compare.png)

### Look at images, not blob sizes

Changed images render in place, with their format and dimensions, including the previous revision of a deleted image.

![dogit previewing a changed PNG image](docs/screenshots/image.png)

### Keep an eye on the branches

Branch cards show HEAD, merged state, ahead/behind counts and upstream health; opening one lists its recent commits.

![dogit branches view with a branch card list and its recent commits](docs/screenshots/branches.png)

## See it in motion

A quick pass through the core loop: move through the changes, preview a changed image, jump between hunks, mark lines and stage them, then review a commit in history.

![animated tour of dogit](docs/screenshots/demo.gif)

## Install

### Requirements

- **Rust 1.97 or newer** (edition 2024) to build.
- **Git 2.41 or newer** on `PATH`. dogit does not link against libgit2.
- **macOS or Linux.** dogit uses Unix PTYs, signals and process groups; Windows is not supported.
- A truecolor terminal is recommended, but 256- and 16-color terminals work. A **Nerd Font** makes the file and folder icons render properly.

### With Cargo

dogit is not published to crates.io (`publish = false`), so install it straight from the repository:

```sh
cargo install --git https://github.com/fredrir/dogit.git --locked
```

Or clone it and install from the checkout:

```sh
git clone https://github.com/fredrir/dogit.git
cd dogit
cargo install --path . --locked
```

Either way the binary lands in `~/.cargo/bin/dogit`. The release profile enables LTO and a single codegen unit, so the first build takes a few minutes.

### Shell completions

```sh
# zsh (add ~/.zfunc to fpath before compinit)
mkdir -p ~/.zfunc && dogit --completions zsh > ~/.zfunc/_dogit

# bash
mkdir -p ~/.local/share/bash-completion/completions
dogit --completions bash > ~/.local/share/bash-completion/completions/dogit

# fish
mkdir -p ~/.config/fish/completions
dogit --completions fish > ~/.config/fish/completions/dogit.fish
```

`elvish` and `powershell` are supported too.

## Usage

```text
Usage: dogit [OPTIONS] [COMMAND]

Commands:
  log
  compare <LEFT> <RIGHT>

Options:
  -C, --directory <DIRECTORY>  Repository to open [default: .]
      --no-mouse               Disable mouse capture
      --completions <SHELL>    Print completions: bash, elvish, fish, powershell, zsh
  -h, --help
  -V, --version
```

| Command | What it opens |
| --- | --- |
| `dogit` | **Changes** — staged, unstaged and untracked work in the current repository |
| `dogit log` | **History** — the commit graph and previews |
| `dogit compare <left> <right>` | **Compare** — the diff between two commit-ish revisions |

Both compare endpoints are verified as commits, so branches, tags, short SHAs and expressions such as `HEAD~3` all work.

`-C/--directory` accepts a repository root or any directory inside one:

```sh
dogit -C ~/src/pixels
dogit log -C ~/src/pixels
dogit compare v1.2.0 v1.3.0 -C ~/src/pixels
```

`--no-mouse` turns off mouse capture when you would rather leave clicks to your terminal.

## The loop

1. Open the repository and walk the file tree with `j` / `k`. `Space` stages or unstages a file; `Shift+Space` stages everything (or unstages everything if nothing is left to stage).
2. Focus the diff with `l` or `Tab`. Use `j` / `k` to move between hunks, `[` / `]` to jump to hunk headers, and `v` to switch between unified and split.
3. To stage only part of a hunk, put the cursor on the first line and press `Shift+Down` to mark changed lines (or `Space` for a single line). Then run **Stage selected file, hunk, or lines** from the palette: `:` then `stage`.
4. Press `c` to compose the commit in dogit, or `C` to hand it to Git's editor. `Shift+Enter` adds a body in the composer; `Enter` commits.
5. Switch to **History** with `2`, open the new commit with `Enter`, and press `i` to read the whole message. Pin any commit with `Space`, select another and press `=` to compare them.
6. Move to **Branches** with `3`, switch with `s`, and push with `P`.

There is no configuration step: dogit reads Git's own settings, including a configured `delta` pager, and writes no project config of its own.

## Keybindings

Keys are case-sensitive. `S` and `s` are different keys, as are `P` and `p`.

### Main view

| Key | Action |
| --- | --- |
| `1` … `6` | Changes, History, Branches, Stashes, Worktrees, Compare |
| `Tab` / `Shift+Tab` | Cycle pane focus |
| `:` / `?` / `Ctrl+P` | Open the command palette (also the searchable key reference) |
| `/` | Search the current list |
| `y` | Copy the selected path, branch, stash ref or short commit hash |
| `Ctrl+R` | Refresh the repository and re-read diff settings |
| `Ctrl+←` / `Ctrl+→` | Shrink or grow the navigator |
| `Ctrl+G` / `Ctrl+Enter` | Continue an in-progress merge, rebase, cherry-pick or revert |
| `Esc` | Dismiss toast, clear marks, clear search, leave commit/branch, then quit |
| `q` / `Ctrl+C` | Quit when no Git operation is running |

### Changes

| Key | Action |
| --- | --- |
| `Space` | Stage/unstage the selected file or directory |
| `Shift+Space` | Stage all changes, or unstage all if nothing is unstaged |
| `S` / `U` | Stage or unstage the whole file or directory |
| `s` / `u` | Filter to staged / unstaged files |
| `d` | Unstage a staged file, or discard unstaged changes after confirmation |
| `b` | Switch between the unstaged and staged diff |
| `t` | Toggle changed files / full file explorer |
| `[` / `]` | Previous / next hunk |
| `Space` (in diff) | Mark the changed line under the cursor |
| `Shift+↓` / `Shift+↑` | Walk the diff and mark changed lines |
| `: stage` / `: unstage` | Stage/unstage the current hunk, or the marked lines |
| `v` / `D` | Unified or split diff / structural diff with difftastic |
| `e` | Open the selected path in `$GIT_EDITOR` |
| `c` / `C` / `a` | Compose commit / commit in Git's editor / amend |
| `f` / `p` / `P` | Fetch / pull / push |
| `z` | Stash tracked and untracked changes |
| `n` | Create a branch |

### History

| Key | Action |
| --- | --- |
| `Enter` | Open the selected commit |
| `i` | Inspect the full commit message |
| `Space` | Pin/unpin the commit as the comparison base |
| `=` | Compare the selection with the pinned base (or `HEAD`) |
| `[` / `]` | Follow the selected commit's first parent / child |
| `+` | Load more history |
| `x` / `r` | Cherry-pick / revert the selected commit |
| `m` / `R` | Merge the selection / rebase onto it |

### Branches

| Key | Action |
| --- | --- |
| `Enter` | Open the branch: file tree, per-file line stats and commits |
| `s` | Switch to the selected branch |
| `n` | Create a branch, optionally from the selected one |
| `r` / `u` | Rename the branch / set or clear its upstream |
| `d` | Delete the branch, with confirmation |
| `P` / `p` | Push / pull the selected branch |
| `m` / `R` | Merge the selection / rebase onto it |

### Stashes and worktrees

| Key | Action |
| --- | --- |
| `Enter` | Focus the selected stash diff, or open a worktree |
| `s` | Apply the stash, or switch to a worktree |
| `p` | Pop the selected stash |
| `d` | Drop the selected stash, with confirmation |
| `y` | Copy the stash ref or worktree path |

### In dialogs

| Key | Action |
| --- | --- |
| `Enter` | Confirm, submit, copy a field, or open the GitHub link |
| `Esc` | Cancel or close |
| `Shift+Enter` | New line in the commit composer |
| `Ctrl+Z` / `Ctrl+Shift+Z` | Undo / redo in the commit composer |
| `PageUp` / `PageDown` | Page through long messages, errors and confirmations |

The full, context-aware list is always one `?` away, with keys shown wherever an action has one.

## Configuration

dogit deliberately has no config file. It honors Git's configuration (including `core.pager` / `pager.diff` when `delta` is installed) and these environment variables:

| Variable | Effect |
| --- | --- |
| `DOGIT_CLIPBOARD` | Clipboard command, e.g. `pbcopy`, `wl-copy` or `xclip -selection clipboard`. Text is passed on stdin. If unset or failing, dogit falls back to OSC 52. |
| `DOGIT_REDUCED_MOTION` | Disable folder/toast animations and panning glide. Any non-empty value except `0`, `false`, `no` or `off` enables it. Aliases: `PREFERS_REDUCED_MOTION`, `REDUCE_MOTION`, `REDUCED_MOTION`. |
| `COLORTERM`, `TERM` | Color-depth detection: truecolor, ANSI-256 or ANSI-16. Set `COLORTERM=truecolor` if your terminal supports it but is not detected. |
| `NO_COLOR`, `CLICOLOR=0`, `TERM=dumb` | Use reverse video instead of colored backgrounds for selection. Diff and syntax colors are unaffected. |
| `GIT_EDITOR`, `VISUAL`, `EDITOR` | Resolved through `git var GIT_EDITOR` (so `core.editor` applies too) and used by `C` and `e`. |
| `XDG_STATE_HOME` | Base for saved pane widths, in `dogit/<repo-hash>.json`. Defaults to `~/.local/state`. |
| `XDG_CACHE_HOME` | Base for the GitHub metadata and avatar cache (`dogit/github-v2`). Defaults to `~/.cache`. |

Git operations run without interactive prompts (`GIT_TERMINAL_PROMPT=0`), so authenticated pushes and pulls should use SSH or a credential helper. Read-only commands run with `--no-optional-locks`, which keeps dogit from fighting your other Git tools.

### Optional integrations

| Tool | What it adds |
| --- | --- |
| [`delta`](https://github.com/dandavison/delta) | If Git is configured to page diffs through delta, dogit renders with `delta --color-only` and respects its themes, line numbers, wrap policy and side-by-side settings. |
| [`difft`](https://github.com/Wilfred/difftastic) | Structural, syntax-aware diffs via `D`. |
| `gh` or `curl` | GitHub commit metadata, avatars and verified badges. Public repositories work without authentication. |
| `open` / `xdg-open` | Opening a commit's GitHub URL from the UI. |
| Your editor | Full-screen editing of the selected file or directory. |

Images are rendered with the iTerm2 inline-image protocol in iTerm2 and WezTerm, the Kitty protocol in kitty and Ghostty, and Unicode half-blocks everywhere else. There is no Sixel path.

## Under the hood

- **Git, not a reimplementation.** Every Git operation is a `git` invocation, with its output parsed strictly. The repository state you see is the state Git reports.
- **Staging you can trust.** Hunk and line staging patches a copy of the index, checks the index and file fingerprints, then publishes it under the index lock. A moved `HEAD`, a changed file or a stale diff is reported instead of silently overwritten.
- **A responsive UI.** Snapshot, diff, preview and mutation work runs on a worker with generation-based cancellation; history streams page by page; diff layouts are cached and reflowed on resize; worker wakeups go through a pipe rather than a UI-thread polling loop.
- **Small surface area.** `#![forbid(unsafe_code)]`, no scripting runtime, no plugins, no configuration language. The only state dogit writes is your pane widths, plus an optional GitHub metadata/avatar cache.
- **A terminal citizen.** Alternate screen, bracketed paste, focus events, mouse capture, signal handling and synchronized updates. Below 80 columns the layout collapses to a single pane instead of clipping.

## Development

```sh
cargo fmt
cargo clippy --all-targets
cargo test
cargo run --release
```

`rust-toolchain.toml` pins the stable channel with `rustfmt` and `clippy`; `rustfmt.toml` sets `max_width = 100`, and TOML is formatted with `taplo`.

## License

MIT. See the `license` field in [Cargo.toml](Cargo.toml).

<div align="center"><sub>Built with Rust, ratatui, crossterm and syntect.</sub></div>
