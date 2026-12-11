# MahdiOS

An operating system for arm64, written from scratch in Rust — a fork of [vibeOS](https://github.com/DimitriFourny/vibeOS)
with a new tiling desktop.

![The MahdiOS desktop: terminal, system monitor and calculator](docs/screenshots/desktop.png)

MahdiOS is a fork of **vibeOS**, an experiment that asked whether today's LLMs could build a
complete operating system with a graphical desktop (written by Claude Opus 5.5 agents,
coordinated by Claude Fable 5.2, over four days — 30 November to 3 December 2026). This fork
keeps everything that made it good and replaces the desktop shell with **Mahdi**, a minimal
tiling desktop in the spirit of dwm and i3: windows join an automatic master/stack layout, a
thin bar carries the clock and power, and the keyboard does the work.

It boots in QEMU (`virt` machine) and uses no third-party code at all: the kernel, the
libraries, the programs and the build tool depend only on Rust's `core`, `alloc` and, on the
host, `std`.

## How light it is

Measured on the release build, QEMU with HVF on Apple Silicon, 1 CPU, 512 MiB of RAM:

| | |
|---|---|
| Kernel image | 739 KiB |
| Whole system image (42 programs, fonts, CA roots) | 10.8 MiB |
| Kernel entry to the first desktop frame on screen | 10 ms |
| RAM in use, idle desktop | 11 MiB |
| RAM in use with terminal, system monitor and calculator open | 30 MiB |
| Third-party crates | 0 |
| Lines of Rust | about 259,000 (kernel 34k, libraries 141k, programs 68k, build tool 14k) |

Nothing polls and nothing spins: idle CPUs sleep in `wfi`, the scheduler is tickless, and
I/O is driven by interrupts and events. The compositor redraws only damaged rectangles.

## What is inside

**Kernel** — a small monolithic kernel with a handle-based object model (processes, threads,
memory objects, channels, files, sockets; rights on every handle).
- Preemptive SMP scheduler with per-CPU run queues, fair-share virtual runtime and work
  stealing.
- Virtual memory with W^X everywhere, a buddy allocator and a slab heap with per-CPU caches.
- Hardware found through the device tree: PL011, GICv2/v3, ARM generic timer, PSCI, PL031,
  virtio (gpu, input, blk, net, rng) over MMIO or PCI with MSI-X.
- Two boot paths: QEMU `-kernel`, or UEFI with its own loader on a GPT disk image.

**Storage and network**
- A persistent copy-on-write filesystem, tested with power cuts at random moments.
- An IPv4 stack: Ethernet, ARP, ICMP, UDP, TCP, DHCP, loopback; DNS resolver in userspace.
- Cryptography from scratch, constant time where it matters: SHA-2, HMAC, HKDF, ChaCha20-Poly1305,
  AES-GCM, X25519, Ed25519, ECDSA and RSA verification. Tested against published vectors
  (Wycheproof, NIST CAVP, RFCs).
- A TLS 1.3 client with X.509 path validation, and an SSH-2 server (`ssh` into the guest with
  a stock OpenSSH client).

**Desktop**
- **The Mahdi tiling shell** (default): windows join an automatic master/stack layout — the
  newest window takes the left master column, the rest stack on the right. A thin top bar
  holds the launcher, the CPU/memory gauges, the keyboard layout, the clock and the power
  menu. Everything is driven with the keyboard:

  | Keys | Action |
  |---|---|
  | `Super+Enter` | launch a terminal |
  | `Super+J` / `Super+K` | focus the next / previous window |
  | `Super+Shift+J` / `Super+Shift+K` | swap it with the next / previous slot |
  | `Super+H` / `Super+L` | shrink / grow the master column |
  | `Super+T` | float / re-tile the focused window |
  | `Super+F` | fullscreen |
  | `Super+Q` | close the focused window |
  | Logo tapped alone, or `Alt+F1` | the app launcher |
  | `Alt+Tab` | the window switcher |
  | `Super+Up` / `Super+Down` | maximise / float, then minimise |

- A classic floating shell (panel with taskbar, snap-to-half tiling) is still there: boot it
  with the `float` kernel argument (`cargo xtask run --append float`).
- A userspace compositor with shared-memory surfaces and damage tracking; light and dark
  themes; UI scaling from 100 % to 200 %.
- A 2D graphics library with a TrueType rasteriser, and a widget toolkit on top of it.
- Apps: Terminal, Files, Editor, Calculator, System Monitor, Settings, About, a widget gallery.

**Command line**
- A bash-like shell: `if`/`while`/`for`/`case`, functions, `$(...)`, `$((...))`, `[[ ]]`,
  here-documents, pipelines, redirections with a separate error stream, `set -euo pipefail`.
- Tools: `grep`, `sed`, `sort`, `uniq`, `cut`, `tr`, `head`, `tail`, `wc`, `find`, `diff`,
  `patch`, `tar`, `gzip`, `unzip`, `curl`, `wget`, `nc`, `ping`, `host`, `ifconfig` and more.
  Regular expressions run in linear time.
- `web` reads a web page as plain text (no browser).

**An agent inside the OS** — `/bin/agent` is a coding and operations agent that runs in the
guest: it talks to a model over HTTPS (Anthropic or DeepSeek API), reads and edits files,
runs shell commands and fetches web pages, asking before each action. The API key lives in a
protected secret store that no path-taking system call can reach.

## Screenshots

| | |
|---|---|
| ![Launcher](docs/screenshots/launcher.png) | ![Files and the editor, tiled](docs/screenshots/files-editor.png) |
| The launcher | Files and the editor, tiled side by side |
| ![Settings and About](docs/screenshots/settings.png) | ![Desktop](docs/screenshots/desktop.png) |
| Settings and About | Terminal, System Monitor, Calculator |

## Build and run

You need the Rust toolchain (the version is pinned in `rust-toolchain.toml`; `rustup` installs
it on first use) and `qemu-system-aarch64`. Development and testing happened on macOS on Apple
Silicon, where QEMU uses HVF; elsewhere add `--tcg` for software emulation.

```sh
cargo xtask run                   # boot to the Mahdi tiling desktop in a QEMU window
cargo xtask run --theme dark      # ... with the dark theme
cargo xtask run --headless        # serial console only: a shell in your terminal
cargo xtask run --ssh --ssh-key KEY.pub    # an ed25519 public key; then: ssh -p 2222 mahdi@127.0.0.1
cargo xtask screenshot out.png    # boot headless and save the screen
```

Options worth knowing: `--release`, `--smp N`, `--mem MB`, `--res 1920x1200`, `--scale 150`,
`--kbd fr`, `--uefi`, `--bus pci`, `--append float` (the classic floating desktop instead of
the tiling one). `cargo xtask` without arguments lists everything.

## Tests

```sh
cargo xtask test      # boot headless: kernel self-tests, then the userspace suite
cargo xtask e2e       # boot headless: check screen pixels and injected input end to end
cargo xtask fstest    # persistence across reboots and power cuts
cargo test -p mahdios-gfx    # host unit tests of a pure library (same for the others)
```

There are about 1,000 host unit tests, 150 kernel self-tests, a userspace suite that runs in
the guest and end-to-end tests that drive the desktop with injected mouse and keyboard input
and compare pixels. All of it is hermetic: the network tests talk to small servers that the
build tool starts on the host's loopback address, and nothing reaches the Internet.

## How it was made

vibeOS was built by the coordinator model: for each piece of work it wrote a brief, started
one or more Opus agents in their own git worktree, read their diff, and ran the full matrix
in QEMU before merging. Security-sensitive and core changes went to a second, independent
agent whose job was to break them with tests. This fork's tiling shell was written the same
way, against the same contract.

[`CLAUDE.md`](CLAUDE.md) is the contract every agent worked from: the hard rules (no
third-party crates, stable Rust, no busy-waiting, `unsafe` confined and justified), the
architecture, and what each part guarantees and does not guarantee. It is the best place to
start reading.

## Limits

This is a demonstration, not a product.

- It runs on QEMU's `virt` machine only. No real hardware has been tried.
- IPv4 only; TLS 1.3 client only; no sound; no web browser; one user and no file permissions.
- The cryptography follows the constructions of audited libraries and is heavily tested, but
  it has not been audited itself. Do not trust it with real secrets.
- The shell is bash-like, not bash: no arrays, and variables are never split into words.

## Licence

The code is under the [MIT licence](LICENSE). The fonts baked into the image, Lato and Source
Code Pro, are under the SIL Open Font License 1.1 (see `assets/fonts`).
