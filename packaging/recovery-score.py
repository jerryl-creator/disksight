#!/usr/bin/env python3
"""Measures how much DiskSight really recovers.

Builds disk images whose right answer is known (NTFS, FAT32, exFAT, ext4),
by writing and deleting files through the real Linux filesystem drivers,
then runs the app's own recovery code on them and prints a score.

    python3 packaging/recovery-score.py            # build and score
    python3 packaging/recovery-score.py --keep     # score the images again
    … --missed                                     # and name every miss

Only image files in target/recovery-score are written, never a drive. The
filesystems are mounted inside a small virtual machine that runs this
computer's own kernel and sees nothing but those images, so no password is
needed. Linux only. Needs qemu, cpio, zstd, ffmpeg, ImageMagick, mkntfs,
mkfs.fat, mkfs.exfat and mkfs.ext4.

Each filesystem gets four situations:
  deleted     files deleted, nothing written since
  reused      files deleted on a full volume, then new files written there
  fragmented  files stored in pieces between others, then deleted
  formatted   the volume quick-formatted with the same filesystem

NTFS comes twice. Deleting a file, Windows only marks its MFT record as
free. The Linux drivers also take the name out of the record. "ntfs-linux"
is what they leave; for "ntfs" the record is put back the way Windows
leaves it, with only the in-use mark cleared.
"""

import io
import os
import random
import re
import shutil
import struct
import subprocess
import sys
import zipfile
import zlib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
INSIDE = sys.argv[1:2] == ["--inside"]
OUT = Path("/work") if INSIDE else ROOT / "target" / "recovery-score"
SIZE = 300 << 20
FILESYSTEMS = ["ntfs", "ntfs-linux", "fat32", "exfat", "ext4"]
SITUATIONS = ["deleted", "reused", "fragmented", "formatted"]
FILLER = "filler"


def run(*cmd):
    r = subprocess.run([str(c) for c in cmd], capture_output=True, text=True)
    if r.returncode:
        sys.exit(f"{cmd[0]} failed: {r.stderr.strip() or r.stdout.strip()}")
    return r.stdout


# ------------------------------------------------------------ the files


def png(rng, w, h):
    rows = b"".join(b"\0" + rng.randbytes(w * 3) for _ in range(h))
    chunk = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    head = struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", head) + chunk(b"IDAT", zlib.compress(rows, 1)) + chunk(b"IEND", b"")


def wav(rng, n):
    n &= ~3
    fmt = struct.pack("<IHHIIHH", 16, 1, 2, 44100, 176400, 4, 16)
    return b"RIFF" + struct.pack("<I", 36 + n) + b"WAVEfmt " + fmt + b"data" + struct.pack("<I", n) + rng.randbytes(n)


def pdf(rng, n):
    objs = [
        b"<</Type/Catalog/Pages 2 0 R>>",
        b"<</Type/Pages/Kids[3 0 R]/Count 1>>",
        b"<</Type/Page/Parent 2 0 R/MediaBox[0 0 612 792]/Contents 4 0 R>>",
    ]
    data = zlib.compress(rng.randbytes(n), 1)
    objs.append(b"<</Length %d/Filter/FlateDecode>>stream\n" % len(data) + data + b"\nendstream")
    out, at = b"%PDF-1.4\n", []
    for i, o in enumerate(objs, 1):
        at.append(len(out))
        out += b"%d 0 obj" % i + o + b"endobj\n"
    xref = len(out)
    out += b"xref\n0 5\n0000000000 65535 f \n" + b"".join(b"%010d 00000 n \n" % a for a in at)
    return out + b"trailer<</Size 5/Root 1 0 R>>\nstartxref\n%d\n%%%%EOF\n" % xref


def docx(rng, n):
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as z:
        add = lambda name, data: z.writestr(zipfile.ZipInfo(name, (2026, 1, 2, 3, 4, 6)), data)
        add("[Content_Types].xml", "<Types/>")
        add("word/document.xml", "<w:document>%d</w:document>" % rng.getrandbits(60))
        add("word/media/image1.bin", rng.randbytes(n))
    return buf.getvalue()


def text(rng, n):
    words = "the drive holds photos letters and notes from last year about a trip".split()
    out = "note %d\n" % rng.getrandbits(60)
    while len(out) < n:
        out += rng.choice(words) + rng.choice([" ", " ", " ", ".\n"]) + str(rng.randrange(999)) + " "
    return out[:n].encode()


def make_files(folder):
    """The files a person would miss, the same ones on every run."""
    rng = random.Random(2026)
    shutil.rmtree(folder, ignore_errors=True)

    def put(path, data):
        p = folder / path
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_bytes(data)

    jobs = []
    for i in range(24):
        side = rng.randrange(500, 2200)
        p = folder / f"Photos/2025/IMG_{4100 + i}.jpg"
        p.parent.mkdir(parents=True, exist_ok=True)
        jobs.append(("magick", "-seed", 100 + i, "-size", f"{side}x{side * 3 // 4}", "plasma:", "-attenuate", "0.4",
            "+noise", "Gaussian", "-strip", "-quality", "88", p))
    for i in range(6):
        p = folder / f"Videos/clip {i + 1}.mp4"
        p.parent.mkdir(parents=True, exist_ok=True)
        jobs.append(("ffmpeg", "-v", "error", "-f", "lavfi", "-i", f"testsrc2=s=640x360:r=25:d={4 + i}",
            "-vf", f"noise=alls=30:all_seed={i + 1}", "-c:v", "mpeg4", "-b:v", "3M", "-threads", "1",
            "-fflags", "+bitexact", "-flags:v", "+bitexact", p))
    with ThreadPoolExecutor(4) as pool:
        list(pool.map(lambda c: run(*c), jobs))
    for i in range(8):
        put(f"Pictures/screenshot-{i + 1}.png", png(rng, rng.randrange(200, 700), rng.randrange(150, 500)))
        put(f"Documents/report {i + 1}.pdf", pdf(rng, rng.randrange(30_000, 1_500_000)))
        put(f"Documents/Letters/letter {i + 1}.docx", docx(rng, rng.randrange(8_000, 900_000)))
    for i in range(4):
        put(f"Music/recording {i + 1}.wav", wav(rng, rng.randrange(300_000, 2_500_000)))
    for i in range(8):
        put(f"Notes/note {i + 1}.txt", text(rng, rng.randrange(150, 500)))
        put(f"Notes/long note {i + 1}.txt", text(rng, rng.randrange(5_000, 90_000)))
        put(f"Projects/data {i + 1}.dat", rng.randbytes(rng.randrange(20_000, 1_200_000)))


# ----------------------------------------------------------- the images


def make_fs(fs, dev):
    if fs.startswith("ntfs"):
        run("mkntfs", "-F", "-Q", "-q", "-L", "score", dev)
    elif fs == "fat32":
        run("mkfs.fat", "-F", "32", "-s", "8", "-n", "SCORE", dev)
    elif fs == "exfat":
        run("mkfs.exfat", "-L", "score", dev)
    else:
        # nodiscard: a discard erases the old data, which a format of a hard
        # disk or a memory card without TRIM does not.
        run("mkfs.ext4", "-q", "-F", "-L", "score", "-E", "nodiscard", dev)


class Mounted:
    """One of the virtual machine's disks, mounted."""

    def __init__(self, fs, dev):
        self.fs, self.dev = fs, dev

    def __enter__(self):
        d = Path("/mnt")
        kind = {"ntfs": "ntfs3", "ntfs-linux": "ntfs3", "fat32": "vfat"}.get(self.fs, self.fs)
        run("mount", "-t", kind, *(["-o", "iocharset=utf8"] if kind == "vfat" else []), self.dev, d)
        return d

    def __exit__(self, *_):
        os.sync()
        run("umount", "/mnt")


def mft_record_at(f, number):
    """Where an NTFS record is on the disk, from the MFT's own data runs."""
    f.seek(0)
    boot = f.read(512)
    cluster = 512 * boot[13]
    start = struct.unpack_from("<Q", boot, 0x30)[0] * cluster
    f.seek(start)
    rec = f.read(1024)
    at = struct.unpack_from("<H", rec, 0x14)[0]
    while struct.unpack_from("<I", rec, at)[0] != 0x80:
        at += struct.unpack_from("<I", rec, at + 4)[0]
    at += struct.unpack_from("<H", rec, at + 0x20)[0]
    want, lcn = number * 1024, 0
    while rec[at]:
        n, o = rec[at] & 15, rec[at] >> 4
        length = int.from_bytes(rec[at + 1 : at + 1 + n], "little") * cluster
        lcn += int.from_bytes(rec[at + 1 + n : at + 1 + n + o], "little", signed=True)
        if want < length:
            return lcn * cluster + want
        want -= length
        at += 1 + n + o
    sys.exit(f"record {number} is not in the MFT")


def free(mnt):
    s = os.statvfs(mnt)
    return s.f_bavail * s.f_frsize


class Image:
    def __init__(self, fs, situation):
        self.fs, self.situation = fs, situation
        self.name = f"{fs}-{situation}"
        self.dev = next(Path("/dev") / d.name for d in Path("/sys/block").glob("vd*") if (d / "serial").read_text().strip() == situation)
        self.rng = random.Random(self.name)
        self.rows = {}

    def write(self, mnt, rel, data):
        p = mnt / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        with open(p, "wb") as f:
            f.write(data)
            f.flush()
            os.fsync(f.fileno())
        self.rows[rel] = ["kept", len(data), zlib.crc32(data)]

    def delete(self, names):
        """Deletes files, in a mount of its own so that nothing about them
        is only in memory."""
        records = {}
        if self.fs == "ntfs":
            with Mounted(self.fs, self.dev) as mnt:
                numbers = [(mnt / rel).stat().st_ino for rel in names]
            with open(self.dev, "rb") as f:
                for n in numbers:
                    at = mft_record_at(f, n)
                    f.seek(at)
                    records[at] = bytearray(f.read(1024))
        with Mounted(self.fs, self.dev) as mnt:
            for rel in names:
                (mnt / rel).unlink()
                self.rows[rel][0] = "deleted"
        if records:
            with open(self.dev, "r+b") as f:
                for at, rec in records.items():
                    f.seek(at)
                    now = f.read(1024)
                    if rec[:4] != b"FILE" or not rec[0x16] & 1 or now[0x16] & 1:
                        sys.exit(f"unexpected NTFS record at {at}")
                    rec[0x10:0x12] = now[0x10:0x12]  # the raised sequence number
                    rec[0x16] &= ~1
                    f.seek(at)
                    f.write(rec)
                f.flush()
                os.fsync(f.fileno())

    def filler(self, mnt, prefix, piece, leave):
        """Fills the volume with other files until `leave` bytes are free."""
        names = []
        while free(mnt) > leave + piece:
            rel = f"{FILLER}/{prefix}{len(names)}.bin"
            self.write(mnt, rel, self.rng.randbytes(piece))
            names.append(rel)
        return names

    def build(self, files):
        make_fs(self.fs, self.dev)
        names = sorted(str(p.relative_to(files)) for p in files.rglob("*") if p.is_file())
        self.rng.shuffle(names)
        if self.situation == "fragmented":
            with Mounted(self.fs, self.dev) as mnt:
                pieces = self.filler(mnt, "a", 512 << 10, 2 << 20)
            self.delete(pieces[::2])
        with Mounted(self.fs, self.dev) as mnt:
            for rel in names:
                self.write(mnt, rel, (files / rel).read_bytes())
            if self.situation == "reused":
                self.filler(mnt, "old", 2 << 20, 2 << 20)
        if self.situation == "formatted":
            for r in self.rows.values():
                r[0] = "deleted"
            make_fs(self.fs, self.dev)
        else:
            self.delete([rel for i, rel in enumerate(names) if i % 3])
        if self.situation == "reused":
            with Mounted(self.fs, self.dev) as mnt:
                self.filler(mnt, "new", 700_000, free(mnt) // 2)
        with open(OUT / f"{self.name}.tsv", "w") as f:
            for rel, (state, size, crc) in self.rows.items():
                f.write(f"{state}\t{size}\t{crc}\t{rel}\n")


# -------------------------------------------------- the virtual machine

INIT = """#!/usr/bin/bash
mount -t proc proc /proc; mount -t sysfs sys /sys; mount -t devtmpfs dev /dev
for m in /m/*.ko; do insmod $m; done
mount -t 9p -o trans=virtio,version=9p2000.L,ro usr /new/usr
mount -t 9p -o trans=virtio,version=9p2000.L,msize=262144 work /new/work
mount -t 9p -o trans=virtio,version=9p2000.L,ro script /new/script
for d in dev proc sys; do mount --bind /$d /new/$d; done
mount -t tmpfs tmp /new/tmp
chroot /new /usr/bin/python3 /script/recovery-score.py --inside $FS
sync; echo o > /proc/sysrq-trigger; sleep 5
"""


def make_initramfs():
    """The few programs and modules needed to reach the shared folders."""
    root = OUT / "initramfs"
    shutil.rmtree(root, ignore_errors=True)
    for d in ["usr/bin", "usr/lib", "proc", "sys", "dev", "m"] + [f"new/{d}" for d in "usr work script dev proc sys tmp mnt".split()]:
        (root / d).mkdir(parents=True)
    for base in [root, root / "new"]:
        for link, to in [("bin", "usr/bin"), ("sbin", "usr/bin"), ("lib", "usr/lib"), ("lib64", "usr/lib")]:
            (base / link).symlink_to(to)
    for tool in ["bash", "mount", "insmod", "chroot", "sync", "sleep"]:
        exe = shutil.which(tool)
        shutil.copy(exe, root / "usr/bin" / tool)
        (root / "usr/bin" / tool).chmod(0o755)  # not setuid: the owner changes
        for lib in re.findall(r"(/\S+\.so\S*)", run("ldd", exe)):
            shutil.copy(lib, root / "usr/lib")
    n = 0
    for line in dict.fromkeys((run("modprobe", "--show-depends", "9p") + run("modprobe", "--show-depends", "9pnet_virtio")).splitlines()):
        if line.startswith("insmod"):
            src = Path(line.split()[1])
            to = root / "m" / f"{n:02}-{src.name.split('.')[0]}.ko"
            n += 1
            run("zstd", "-dqf", src, "-o", to) if src.suffix == ".zst" else shutil.copy(src, to)
    (root / "init").write_text(INIT)
    (root / "init").chmod(0o755)
    with open(OUT / "initramfs.cpio", "wb") as f:
        subprocess.run("find . | cpio -o -H newc -R 0:0 --quiet", shell=True, cwd=root, stdout=f, check=True)
    shutil.rmtree(root)


def build(fs):
    """Boots the virtual machine that makes one filesystem's four images."""
    cmd = ["qemu-system-x86_64", "-m", "640", "-smp", "2", "-nodefaults", "-no-reboot", "-display", "none", "-nic", "none",
           "-accel", "kvm", "-accel", "tcg", "-cpu", "max", "-serial", f"file:{OUT / fs}.log",
           "-kernel", f"/usr/lib/modules/{os.uname().release}/vmlinuz", "-initrd", str(OUT / "initramfs.cpio"),
           "-append", f"console=ttyS0 quiet panic=-1 FS={fs}"]
    for tag, path, ro in [("usr", "/usr", True), ("work", OUT, False), ("script", ROOT / "packaging", True)]:
        cmd += ["-virtfs", f"local,path={path},mount_tag={tag},security_model=none,multidevs=remap" + (",readonly=on" if ro else "")]
    for s in SITUATIONS:
        img = OUT / f"{fs}-{s}.img"
        img.unlink(missing_ok=True)
        (OUT / f"{fs}-{s}.tsv").unlink(missing_ok=True)
        with open(img, "wb") as f:
            f.truncate(SIZE)
        cmd += ["-drive", f"file={img},format=raw,if=none,id={s},cache=unsafe", "-device", f"virtio-blk-pci,drive={s},serial={s}"]
    subprocess.run(cmd, timeout=600)
    if not all((OUT / f"{fs}-{s}.tsv").exists() for s in SITUATIONS):
        sys.exit(f"{fs}: the images were not made; see {OUT / fs}.log")
    print(f"built the {fs} images", flush=True)


def inside(fs):
    if os.getpid() == 1 or not Path("/script").is_dir():
        sys.exit("--inside only runs in the virtual machine")
    for m in ["ntfs3", "vfat", "exfat", "nls_utf8"]:
        subprocess.run(["modprobe", "-q", m])
    for s in SITUATIONS:
        Image(fs, s).build(OUT / "files")


def main():
    if INSIDE:
        return inside(sys.argv[2])
    if not sys.platform.startswith("linux"):
        sys.exit("Linux only")
    if "--keep" not in sys.argv[1:]:
        tools = "qemu-system-x86_64 cpio zstd ffmpeg magick mkntfs mkfs.fat mkfs.exfat mkfs.ext4".split()
        if missing := [t for t in tools if not shutil.which(t)]:
            sys.exit("not installed: " + ", ".join(missing))
        OUT.mkdir(parents=True, exist_ok=True)
        print("making the files", flush=True)
        make_files(OUT / "files")
        make_initramfs()
        with ThreadPoolExecutor(2) as pool:
            list(pool.map(build, FILESYSTEMS))
    env = dict(os.environ, PATH=os.environ["PATH"] + os.pathsep + str(Path.home() / ".cargo/bin"))
    cmd = ["cargo", "run", "-q", "--release", "-p", "disksight-core", "--example", "recoveryscore", "--", str(OUT)]
    sys.exit(subprocess.run(cmd + [a for a in sys.argv[1:] if a == "--missed"], cwd=ROOT, env=env).returncode)


if __name__ == "__main__":
    main()
