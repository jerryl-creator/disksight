# DiskSight

[![CI](https://github.com/jerryl-creator/disksight/actions/workflows/ci.yml/badge.svg)](https://github.com/jerryl-creator/disksight/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

Disk usage, drive health, partitions and data recovery for **Linux and
Windows**, written in Rust. *Formerly diskscope; updating keeps your
settings and history.*

![DiskSight: drives on the left, a treemap of a folder with cleanup suggestions in the middle, and its details on the right](docs/images/usage.png)

## Download

Get it from [Releases](https://github.com/jerryl-creator/disksight/releases).

| | Windows | Linux |
|---|---|---|
| **DiskSight** | `…-windows-x64-setup.exe` (installer) or `…-windows-x64.exe` (portable) | `…-linux-x86_64.AppImage` (`chmod +x`, then run) |
| **Terminal app** | `…-windows-x64.zip` (run `install.cmd`) | `…-linux-x64.tar.gz` (run `sh packaging/install-linux.sh`) |

No admin rights needed to install. Windows may say *Windows protected
your PC* because the files are not code-signed: click **More info → Run
anyway**. Checksums are in `SHA256SUMS.txt`.

> **Back up first.** DiskSight can rewrite partition tables and write test
> data. Every such step is a dry run first and guarded, but if a failing
> drive holds data you cannot lose, **image it first** (Recover → Image
> disk) and work on the image.

## What it does

- **Space**: a treemap of what fills a folder or drive, the largest files,
  and safe cleanup suggestions (caches, temp files, build output, old
  downloads).
- **Health**: SMART for NVMe, SATA and most USB enclosures, no smartctl
  needed. A history with charts warns when a counter starts rising, and an
  optional daily check notifies you.
- **Tests**: surface scan for bad sectors (and repair), speed test, and
  fill & verify to catch fake-capacity USB sticks and cards.
- **Partitions**: edit GPT and MBR tables on drives or image files, with a
  dry run, a backup before every write and a restore.
- **Recover**: an assistant, disk imaging (ddrescue-style), lost partition
  search, and file recovery for NTFS, FAT, exFAT and ext4, with previews
  and search by content for photos, videos and documents.
- **Clone**: copy a Windows or Linux drive onto a new one.
- 12 themes; English, 简体中文, 繁體中文 and Bahasa Melayu.

Everything that writes is a **dry run → confirm**, and checks first that
the drive is not the system disk or in use. The [guide](docs/GUIDE.md)
has every feature and safety check in detail.

## Screenshots

<table>
  <tr>
    <td><img src="docs/images/recover.png" alt="Recover files on a camera card: deleted photos found, checked and shown as thumbnails"></td>
    <td><img src="docs/images/history.png" alt="Health history: rising media errors flagged, with a chart"></td>
  </tr>
  <tr>
    <td align="center"><b>Recover files</b> on a camera card</td>
    <td align="center"><b>Health history</b> with warnings</td>
  </tr>
  <tr>
    <td><img src="docs/images/partitions.png" alt="Partition editor on a disk image: a new partition queued as a dry run"></td>
    <td><img src="docs/images/assistant.png" alt="Recovery assistant: pick what happened"></td>
  </tr>
  <tr>
    <td align="center"><b>Partitions</b>: nothing written until you confirm</td>
    <td align="center"><b>Recovery assistant</b></td>
  </tr>
</table>

The terminal app has the same tabs and works over SSH:

![DiskSight TUI: browsing folders, drives, tests, recovery and themes](docs/images/tui.gif)

## Two apps, one core

| binary | what |
|---|---|
| `disksight-app` | **DiskSight**, the desktop app (Tauri + Svelte) |
| `disksight` | the terminal app (ratatui) |

DiskSight Classic, the earlier desktop app, was dropped in 0.11.0. The
terminal app's installers remove it, and settings and health history
stay.

Build from source with `cargo build --release`; see the
[guide](docs/GUIDE.md#build--run) for the desktop app, Windows builds and
running as administrator.

## Contributing

Bug reports and ideas are welcome: [open an issue](https://github.com/jerryl-creator/disksight/issues/new/choose),
ideally with a `disksight --selftest` report. Security problems go through
[private reporting](SECURITY.md). Changes are in the [changelog](CHANGELOG.md).

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. The
bundled Phosphor icon font is MIT licensed. Contributions are dual
licensed the same way unless you say otherwise.
