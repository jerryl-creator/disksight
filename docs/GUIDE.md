# DiskSight guide

The full reference: every feature, the safety checks, building, the
terminal keys and the tests. The [README](../README.md) has the short
version and the downloads.

- [Features](#features)
- [Safety](#safety)
- [Verifying a download](#verifying-a-download)
- [Build & run](#build--run)
- [TUI keys](#tui-keys)
- [Tests](#tests)
- [Layout](#layout)

## Features

- **Usage** – parallel folder-size scan shown as a treemap (tiles sized by
  space, coloured by file type, click to zoom), a sorted list, or **Files**:
  the largest files below a folder with name search and type / age filters.
  On Windows, as Administrator, NTFS drives are scanned by reading the
  master file table directly (much faster), falling back to a normal scan;
  drill down,
  move to trash. Counts on-disk blocks, never follows symlinks, counts
  hard links once, stays on one filesystem.
- **Cleanup** – a banner in Usage shows what can safely go: temp folders,
  browser and app caches, crash dumps, build output (`target/` next to
  `Cargo.toml`, `node_modules/` next to `package.json`), and installers or
  archives in Downloads untouched for 30 days. Review with checkboxes; items
  go to the trash after a dry-run summary.
- **Selection** – Ctrl+click tiles or rows to select several, then trash
  them together; "Show in Explorer / file manager"; drop a folder on the
  window to scan it. A details panel beside the treemap shows the selection's
  size, file types and largest files.
- **Drives** – disks, partitions, filesystem, mount, free space,
  logical/physical sector size, bus (NVMe/SATA/USB), system-disk tag.
- **Health** – native SMART: NVMe health log and ATA attributes and thresholds.
  No smartctl needed.
  - **USB enclosures** – SMART and drive details of the drive inside, through
    the bridge chip: standard ATA pass-through (SAT-16 / SAT-12) for SATA
    drives, and the JMicron, ASMedia and Realtek commands for NVMe drives.
    The first route that answers is remembered; drive info shows which one.
    Flash drives and enclosures that pass nothing are reported as such.
  - **History** – every SMART read is saved (at most hourly unless something
    changed), per drive by model and serial, in `~/.local/share/disksight/history`
    or `%LOCALAPPDATA%\disksight\history`. Charts of temperature, wear,
    spare and each error counter, and warnings when a counter starts rising
    (reallocated / pending sectors, media errors: back up; CRC errors: check
    the cable), when spare drops, or when wear will run out within two years.
  - **Automatic checks** – `disksight --install-health-check` (or the
    History page, as admin) runs `--check-health` daily: a systemd timer
    on Linux, a Task Scheduler task on Windows. It saves a reading for
    every drive and shows a desktop notification when a new problem
    appears. `--remove-health-check` turns it off.
- **Tests** tab:
  - **Surface scan** – read-only scan of a whole disk. Each 1 MiB block is
    read uncached and timed, and failed blocks are re-read per sector to
    list bad LBAs.
  - **Repair bad sectors** (desktop app, under a finished surface scan) –
    writes the unreadable sectors so the drive swaps them for spares.
    A sector that reads on a retry is written back with its own data; the
    rest become zeros (only the unreadable 512-byte sectors, not their
    readable neighbours in the same 4K sector). Every write is read back,
    and SMART's reallocated / pending counts are shown before and after.
    Optionally refreshes very slow blocks (read and written back unchanged).
  - **Speed** – sequential 1 MiB and random 4 KiB read/write (1 and 8
    threads) on a temporary test file, bypassing the OS cache, with a
    write-speed curve that shows when an SSD's fast cache runs out.
  - **Fill & verify** – fills free space with position-dependent test data,
    reads it all back and checks every byte. Catches fake-capacity USB
    sticks and SD cards, bad areas and data that changes after writing.
    Existing files are never touched; the test files are deleted afterwards.
- **Preallocate** – reserve blocks for a new file (`fallocate` /
  `FileAllocationInfo`).
- **Partitions** (v2) – edit GPT and MBR tables on a disk or a disk-image
  file: new table, create, delete, grow, change type, rename, boot flag.
  You can restore any earlier table from its backup.
- **Drive info** (Health tab) – firmware, TRIM, write cache, link speed
  (PCIe / SATA / USB, with a warning when the link runs slower than the
  drive supports), NVMe namespaces, block formats and power states, ATA
  rotation rate, NCQ and security state, and endurance: life used, data
  written and a projection of the life left.
- **Storage map** (Health tab) – the partition table, every partition's
  filesystem (found from its first bytes), label, ID and alignment, the
  layers above it (LUKS, LVM, RAID, BitLocker), unallocated gaps, and
  warnings such as a filesystem larger than its partition.

### Recovery tab

- **Assistant** – pick what happened (deleted files, a partition
  disappeared, a failing drive, a drive that does not show up, checking a
  drive) and follow safe steps in the right order. The steps adapt to the
  disk, for example an SSD with TRIM or a drive with SMART warnings.
- **Image disk** – ddrescue-style copy of a disk or partition to an image
  file: readable areas first, then failed blocks sector by sector, then
  retries. Stop and resume at any time; the `.map` file uses GNU ddrescue's
  format. Refuses to save onto the disk being copied.
- **Lost partitions** – reads the backup GPT and looks for filesystem
  headers (NTFS, FAT, exFAT, ext2/3/4, XFS, Btrfs, F2FS, swap, LUKS, LVM,
  BitLocker, ReFS, HFS+, APFS) at every 1 MiB and at old cylinder
  boundaries. It also finds an NTFS partition whose first sector is gone
  from its backup boot sector. Restoring is queued in the Partitions view,
  with the usual dry run and table backup. The original disk ID is kept so
  Windows boot entries stay valid.
- **Recover files** – NTFS, FAT12/16/32, exFAT (USB sticks, SD and
  camera cards) and ext2/3/4 (Linux drives, NAS disks, Raspberry Pi cards): lists every file the filesystem still describes, deleted
  or not, and rates each deleted one by checking its clusters against the
  volume bitmap or FAT (good, partly or fully overwritten). When two deleted
  files used the same space, only the one written last stays good; the
  other is "possibly overwritten". NTFS files deleted on Linux have lost
  their name and are listed by number. On FAT a deleted
  file is read as one piece from its first cluster (true for most files);
  the lost first letter comes back from the long name. On exFAT most
  deleted files are exact. ext4 wipes a deleted file's block list, so it
  comes back from older copies in the filesystem journal (recent deletions;
  older ones may turn up by content), with its name from the folder's
  leftover entries. On Windows, unlocked BitLocker drives are read
  through their drive letter. **Preview** any file before recovering it:
  a thumbnail for photos, text or a hex dump otherwise, and a verdict on
  whether the data still looks like the file its name says (a `.jpg` that
  no longer starts like a JPEG, or reads as all zeros, was overwritten or
  erased by TRIM). The GUI checks every deleted file this way in the
  background (✓ / ⚠), shows photos as a **thumbnail grid**, filters by
  kind and sorts by condition, size, date or name. **Search by content** finds photos, videos and
  documents (JPEG, PNG, GIF, BMP, MP4/MOV/HEIC, AVI, WAV, WebP, MKV, PDF,
  ZIP/DOCX/XLSX/PPTX, TIFF and camera RAW: CR2, CR3, NEF, ARW, DNG, ORF,
  RW2, RAF, PEF, SRW) by their data when the filesystem is gone: a
  formatted card, a "RAW" drive, a whole disk or image. Copies the chosen
  files to a folder on another drive, keeping folders and dates. Works on
  disks and on images made with Image disk (Recover files → "or an
  image file").
- **Report** – one self-contained HTML file with every drive's health,
  SMART attributes, details and storage map, plus this session's scans.

## Safety

Every operation that writes is a two-step **dry run → confirm**:

- *Trash* shows path, size and file count. It refuses filesystem roots and
  your home folder, and items can be restored from the trash.
- *Preallocate* shows the free space before and after. It never overwrites
  an existing file and always leaves max(1 %, 256 MiB) free.
- *Speed* and *Fill & verify* only create their own files in a new folder
  and delete them at the end, also when stopped. Boot / EFI partitions and
  drives SMART reports as failing are refused; a safety margin of free
  space is always kept.
- *Surface scan*, *SMART*, *drive info*, *storage map*, *imaging*, the
  *lost-partition scan* and *file recovery* only read the source disk.
  Images and recovered files must go to a different drive; this is checked
  before starting. On an SSD with TRIM, deleted files are usually gone for
  good, and DiskSight says so.
- *Repair bad sectors* writes only the sectors the scan listed, in whole
  physical sectors, uncached, each read back. It refuses the running
  system's drive, mounted partitions (Windows: takes them offline) and
  drives in use by LVM / RAID, checks it is still the same drive, and
  needs a tick box plus the drive's name typed. A failing drive gets a
  plain warning to copy the data off first.
- *Partitions*: edits are queued and shown as a list. Nothing is written
  until you review the plan and confirm it. Before writing, DiskSight checks:
  - **Blocked:** the system disk, any mounted partition (swap and drive
    letters included), and partitions used by LVM, LUKS or RAID. On Linux
    the device is also opened with `O_EXCL`, so the kernel refuses if
    anything holds it.
  - **Refused:** writing if the table on disk changed since you read it,
    shrinking (it would cut off data), and overwriting sector 0 when it
    holds unknown data.
  - **Backup:** the first and last MiB of the disk (MBR plus both GPT
    copies) are saved to a `.ptbak` file before every write and every
    restore. Backups are kept in `~/.local/share/disksight/backups` or
    `%LOCALAPPDATA%\disksight\backups`.
  - **Verify:** the new table is checked in memory, written, re-read by
    the OS, then read back from disk and compared.
  - **Scope:** partitions are never moved or shrunk, and filesystems are
    never created.
  - **Growing a filesystem:** when a partition grows, the filesystem
    inside grows with it after the table is written: ext2/3/4 with
    `e2fsck -f -p` then `resize2fs`, NTFS with an `ntfsresize` test run
    then the real one (on Windows: diskpart `extend filesystem`). Its
    size is read before and after, and the write dialog lists what will
    happen first. XFS, Btrfs, FAT and containers (LUKS, LVM, BitLocker)
    are left as they are, with what to do instead.

## Verifying a download

From 0.4.0 on, every release file carries a
signed build-provenance attestation: proof that this repository's release
workflow built it, and from which commit. With the GitHub CLI:

```bash
gh attestation verify DiskSight-<ver>-windows-x64-setup.exe -R jerryl-creator/disksight
```

## Build & run

The terminal app:

```bash
cargo build --release -p disksight
./target/release/disksight [PATH] [--theme light|dark|…]
```

The desktop app (needs Node.js; on Linux also WebKitGTK 4.1):

```bash
(cd crates/app/ui && npm install && npm run build)
cargo build --release -p disksight-app
./target/release/disksight-app [PATH] [--tab space|health/history|recover/clone|…]
```

`--tab` also takes the names of the classic app from 0.10 and earlier
(`drive-info`, `speed`, `lost`, …). The installer, portable .exe and
AppImage are built with the Tauri CLI; see
[crates/app/README.md](../crates/app/README.md).

Install the terminal app for your user on Linux (binary in
`~/.local/bin`, icon and menu entry for KDE/GNOME; no sudo):

```bash
sh packaging/install-linux.sh              # or --uninstall
```

Windows package of the terminal app (zip with a per-user installer: a
Start menu shortcut and an entry in Installed apps, no admin needed),
built from Linux:

```bash
sh packaging/make-windows-zip.sh           # -> target/dist/disksight-<ver>-windows-x64.zip
```

NTFS reader check against a real NTFS image (needs `ntfs-3g` for `mkntfs`):

```bash
sh packaging/test-ntfs-real.sh
```

In the desktop app, **Ctrl+K** opens a search: type part of a name to go to
a drive, a page or Settings.

Settings (bottom left in the desktop app): 12 themes (Instrument, the
default, Aurora, Midnight,
Graphite, Frost, Ocean, Forest, Ember, Paper, Sand, Mint, High contrast)
and the language: English, Simplified Chinese (简体中文), Traditional
Chinese (繁體中文) or Malay (Bahasa Melayu). It follows the system
language at first. The terminal app is English only for now.

**Tell me about new versions** (also in Settings, on by default): at start
the desktop app asks GitHub for the latest version number, at most once a
day, and shows a notice that opens the download page. It sends nothing
about you or your drives (GitHub sees your IP address, as any website does)
and never downloads or installs anything. The terminal app never goes
online.

TUI themes: Terminal (your terminal's colours), Dark, Light, High contrast
and No colour. **Ctrl+T** cycles and saves them (`~/.config/disksight/tui`);
`disksight --theme light` picks one for a single run. With `NO_COLOR` set
and nothing saved, the TUI starts without colour.

Settings are saved as soon as they change in
`~/.config/disksight/settings` or `%APPDATA%\disksight\settings`.

SMART, drive info, the storage map, the surface scan and the recovery
tools need raw disk access. **Restart as admin** (bottom left, or the
button where admin is needed) reopens the app on the same page with administrator
rights: the UAC prompt on Windows, the desktop password dialog (`pkexec`)
on Linux. In the TUI, press `!` (sudo in the same terminal, or UAC).
Settings, history and reports still go to your own folders.

To have that at every start, turn on **Always start as administrator** in
the desktop app's Settings. The system still asks each time; if you
decline, DiskSight opens as a normal user.

By hand: *Run as administrator* on Windows; on Linux,
`sudo ~/.local/bin/disksight` for the TUI and, for the desktop app, keep
the display variables so it can open a window:

```bash
sudo --preserve-env=WAYLAND_DISPLAY,XDG_RUNTIME_DIR,DISPLAY,XAUTHORITY ./DiskSight-<ver>-linux-x86_64.AppImage
```

Windows cross-build from Linux: `rustup target add x86_64-pc-windows-gnu`
and then `cargo build --release --target x86_64-pc-windows-gnu`. This needs
the mingw-w64 toolchain.

## TUI keys

`1-6`/`Tab` switch view · `?` help · `q` quit · `Ctrl+T` colour theme ·
`!` restart as administrator ·
Usage: `↑↓ → ←`, `d` trash, `n` sort, `r` rescan ·
Drives: `⏎` health, `s` surface · Tests: `s` surface, `b` speed,
`v` fill & verify, `⏎` dry run then `⏎` start, `x` stop ·
`p` preallocate (anywhere) ·
Partitions: `n` new (on free space), `d` delete, `g` grow, `t` type,
`e` name, `b` boot flag, `T` new table, `u` undo, `c` clear, `w` write…,
`o` open image, `O` back to disks, `R` restore backup ·
Recovery: `a` assistant, `i` drive info, `m` storage map, `d` image disk,
`l` lost partitions, `f` recover files, `r` report.

GUI shortcuts: `--tab speed|verify|drive-info|storage-map|recovery|image|lost|files|report|appearance`.

### Self-test

```bash
sudo ./target/release/disksight --selftest
```

Tries every feature on this machine (SMART, drive info, storage map, raw
reads, imaging of the first 32 MiB, lost-partition scan, NTFS file
listing, a real NTFS delete-and-recover round trip, speed test, fill &
verify, report) and saves a pass/fail list to Documents. Disks are only
read; temporary files are removed. On Windows run `disksight.exe
--selftest` from a Command Prompt opened as Administrator.

### Practise on an image first

```bash
truncate -s 2G practice.img          # sparse, uses no space
```

Then open it in Partitions ("Disk image file") in the desktop app, or
with `o` on the Partitions tab of the terminal app.

## Tests

```bash
cargo test --workspace                        # unit and integration tests
cargo clippy --workspace --all-targets -- -D warnings
```

The tests build small disk images in `target/ptest` and never touch real
disks. `crates/core/src/fuzz.rs` feeds random and corrupted bytes to every
parser that reads from a disk (NTFS, partition tables, filesystem headers,
drive identify data, imaging maps, backups) and fails on any panic; set
`DISKSIGHT_FUZZ_SEED=<n>` to try other inputs. CI runs everything on Linux
and Windows; pushing a `v*` tag builds and publishes a release.

How many deleted files really come back is measured separately, on images
with a known answer: see [Recovery score](RECOVERY-SCORE.md).

## Layout

```
crates/core   scan, drives, smart, surface, prealloc, trash, units (+ win.rs FFI)
              identity, fsprobe, layout, imaging, lost, recover, report,
              assistant, bench, verify, selftest, rawio (shared raw I/O),
              remap (bad-sector repair), fault (debug-only simulated drive),
              task, fuzz.rs (robustness tests)
              partition/  mod.rs (model, ops, editor), io.rs (read/write,
                          backup, restore), safety.rs (blockers), tests.rs
crates/tui    app.rs (state/keys), parts.rs (partitions tab), rescue.rs
              (recovery tab), checks.rs (speed, verify), ui.rs (drawing)
crates/app    the desktop app: src/ (Tauri commands in Rust), ui/ (Svelte 5,
              Phosphor icon font in ui/public/fonts, MIT)
```
