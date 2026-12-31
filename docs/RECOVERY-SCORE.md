# Recovery score

How many deleted files DiskSight brings back, measured on disk images
whose right answer is known. Run it with:

```bash
python3 packaging/recovery-score.py
```

It takes about a minute and a half, needs Linux with QEMU, and writes only
image files in `target/recovery-score`. A small virtual machine writes and
deletes 82 files (photos, videos, documents, music, notes and plain data)
through the real filesystem drivers. The script's first lines explain each
situation. Add `--missed` to name every miss, `--keep` to score the same
images again after a code change.

## Reading the table

- **possible**: deleted files with every byte still on the disk. No tool
  can do better.
- **by name**: came back byte for byte, with the right name and folder.
- **by content**: found byte for byte by Search by content.
- **score**: recovered either way, out of what was possible.
- **wrong/good**: files rated Good that were not, out of all rated Good.
- **junk**: found by content, but matching no file that ever existed.

## Result for 0.13.0 (2026-12-31)

```
image                  deleted  possible   by name  by content    either   score      wrong/good  junk
ntfs-deleted                54        54        54          39        54    100%        0/54         0
ntfs-reused                 54        36        36          23        36    100%        0/36         0
ntfs-fragmented             54        54        54           9        54    100%       38/288       13
ntfs-formatted              82        82         0          58        58     71%        0/0          0
ntfs-linux-deleted          54        54         0          43        43     80%        0/0          0
ntfs-linux-reused           54        33         0          20        20     61%        0/0          0
ntfs-linux-fragmented       54        54         0           8         8     15%        0/0         13
ntfs-linux-formatted        82        82         0          58        58     71%        0/0          0
fat32-deleted               54        54        54          41        54    100%        0/54         0
fat32-reused                54        34        34          23        34    100%        0/34         0
fat32-fragmented            54        54        20          11        20     37%       39/261       12
fat32-formatted             82        82         0          58        58     71%        0/0          0
exfat-deleted               54        54        54          39        54    100%        0/54         0
exfat-reused                54        23        23          16        23    100%        0/23         0
exfat-fragmented            54        54        54           8        54    100%       51/298       14
exfat-formatted             82        82         0          58        58     71%        0/0          0
ext4-deleted                54        54        53          33        54    100%        0/53         1
ext4-reused                 54        31        30          17        31    100%        0/30         0
ext4-fragmented             54        54        50          25        51     94%       51/269        4
ext4-formatted              82        82         0          53        53     65%        0/0          2
all                       1220      1107       516         640       875     79%      179/1454      59
```

Counts can move by a file or two between runs.

## What it shows

1. **After a quick format**, every file of a kind Search by content knows
   came back on NTFS, FAT32 and exFAT. The rest are plain text and data
   files, which have no recognisable start. ext4 is a little lower.
2. **NTFS files deleted on Linux are not listed.** The Linux drivers take
   the name out of the record but leave the size and location, so these
   files could be listed without a name.
3. **Files in pieces on FAT32** mostly fail: deleting wipes the list of
   pieces, and DiskSight reads the file as one piece.
4. **"Good" can be wrong** when a deleted file's space was reused by a file
   that was itself deleted later. The space is free again, so the rating
   does not notice.

## Limits

- The files are written by Linux drivers. "ntfs" copies what Windows leaves
  after a delete, but it is not made by Windows itself.
- There is no TRIM, so this is a hard disk, USB stick or memory card, not
  an internal SSD.
- "fragmented" is a worst case: nearly every larger file is in pieces.
- The images are 300 MB and the files are generated, not real photos.
