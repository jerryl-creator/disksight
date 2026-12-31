//! Scores file recovery on images whose right answer is known. Made for
//! packaging/recovery-score.py, which builds the images:
//!     cargo run --release -p disksight-core --example recoveryscore -- FOLDER [--missed]
//!
//! For each image it says how many deleted files still have every byte on
//! the disk (the most any tool could bring back), and how many of all the
//! deleted files DiskSight returns byte for byte. It also counts the
//! broken promises: files rated Good that come back wrong.
use disksight_core::preview;
use disksight_core::recover::{self, Condition, carve};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

const SECTOR: usize = 512;

struct Row {
    path: String,
    deleted: bool,
    size: usize,
    crc: u32,
    /// Filler files have no copy to compare with, only size and checksum.
    data: Option<Vec<u8>>,
}

fn crc32(b: &[u8]) -> u32 {
    static TABLE: std::sync::OnceLock<[u32; 256]> = std::sync::OnceLock::new();
    let t = TABLE.get_or_init(|| {
        std::array::from_fn(|i| (0..8).fold(i as u32, |c, _| if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 }))
    });
    !b.iter().fold(!0u32, |c, &x| t[((c ^ x as u32) & 0xFF) as usize] ^ (c >> 8))
}

fn rows(dir: &Path, name: &str) -> Vec<Row> {
    let text = std::fs::read_to_string(dir.join(format!("{name}.tsv"))).expect("read the answers");
    text.lines()
        .map(|l| {
            let f: Vec<&str> = l.splitn(4, '\t').collect();
            Row {
                deleted: f[0] == "deleted",
                size: f[1].parse().expect("size"),
                crc: f[2].parse().expect("checksum"),
                data: std::fs::read(dir.join("files").join(f[3])).ok(),
                path: f[3].to_string(),
            }
        })
        .collect()
}

/// Which files still have every byte somewhere in the image.
fn on_disk(img: &[u8], rows: &[Row]) -> Vec<bool> {
    let mut want: HashMap<[u8; 8], Vec<(usize, usize)>> = HashMap::new();
    let mut left: Vec<HashSet<usize>> = vec![HashSet::new(); rows.len()];
    for (i, r) in rows.iter().enumerate() {
        for (k, c) in r.data.as_deref().unwrap_or(&[]).chunks(SECTOR).enumerate() {
            let mut key = [0u8; 8];
            key[..c.len().min(8)].copy_from_slice(&c[..c.len().min(8)]);
            want.entry(key).or_default().push((i, k));
            left[i].insert(k);
        }
    }
    // Small NTFS files live inside their MFT record, at any multiple of 8,
    // where the last two bytes of each sector are swapped out.
    for off in (0..img.len() - 8).step_by(8) {
        let Some(hits) = want.get(&img[off..off + 8]) else { continue };
        for &(i, k) in hits {
            let c = rows[i].data.as_deref().unwrap().chunks(SECTOR).nth(k).unwrap();
            let small = rows[i].size < 1024;
            if (off % SECTOR != 0 && !small) || !left[i].contains(&k) || off + c.len() > img.len() {
                continue;
            }
            let same = c.iter().enumerate().all(|(n, b)| img[off + n] == *b || (small && off % SECTOR != 0 && (off + n) % SECTOR >= SECTOR - 2));
            if same {
                left[i].remove(&k);
            }
        }
    }
    rows.iter().zip(left).map(|(r, l)| r.data.is_some() && l.is_empty()).collect()
}

#[derive(Default, Clone, Copy)]
struct Score {
    files: usize,
    possible: usize,
    named: usize,
    content: usize,
    either: usize,
    good: usize,
    broken: usize,
    junk: usize,
}

fn line(name: &str, s: &Score) {
    let pct = if s.possible == 0 { "-".into() } else { format!("{:.0}%", 100.0 * s.either as f64 / s.possible as f64) };
    println!("{name:<22}{:>8}{:>10}{:>10}{:>12}{:>10}{:>8}{:>9}/{:<6}{:>6}", s.files, s.possible, s.named, s.content, s.either, pct, s.broken, s.good, s.junk);
}

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = std::path::PathBuf::from(args.next().expect("usage: recoveryscore FOLDER [--missed]"));
    let missed = args.next().is_some();
    let mut sum = Score::default();
    let mut kinds: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    println!("{:<22}{:>8}{:>10}{:>10}{:>12}{:>10}{:>8}{:>16}{:>6}", "image", "deleted", "possible", "by name", "by content", "either", "score", "wrong/good", "junk");
    for fs in ["ntfs", "ntfs-linux", "fat32", "exfat", "ext4"] {
        for situation in ["deleted", "reused", "fragmented", "formatted"] {
            let name = format!("{fs}-{situation}");
            let img = std::fs::read(dir.join(format!("{name}.img"))).expect("read the image");
            let rows = rows(&dir, &name);
            let possible = on_disk(&img, &rows);
            let known: HashSet<(usize, u32)> = rows.iter().map(|r| (r.size, r.crc)).collect();
            let by_path: HashMap<&str, &Row> = rows.iter().map(|r| (r.path.as_str(), r)).collect();
            let mut s = Score::default();

            // As the app does it: the filesystem's own records first …
            let mut named = HashSet::new();
            let mut anywhere = HashSet::new();
            let mut wrong = Vec::new();
            match recover::list(&img, |_, _| true) {
                Ok(l) => {
                    for (i, it) in l.items.iter().enumerate().filter(|(_, it)| it.deleted) {
                        let data = recover::read_item(&img, &l, i, u64::MAX).map(|d| d.0).unwrap_or_default();
                        let key = (data.len(), crc32(&data));
                        let path = it.path();
                        let right = by_path.get(path.as_str());
                        if known.contains(&key) {
                            anywhere.insert(key);
                            if right.is_some_and(|r| (r.size, r.crc) == key) {
                                named.insert(path.clone());
                            }
                        }
                        let ok = it.condition == Condition::Good && preview::verdict(&it.name, &data[..data.len().min(4096)]).good() != Some(false);
                        if ok && it.size > 0 {
                            s.good += 1;
                            if !known.contains(&key) {
                                s.broken += 1;
                                wrong.push(path);
                            }
                        }
                    }
                }
                Err(e) => println!("  {name}: no file list ({e})"),
            }
            // … then the search by content.
            let l = carve::search_volume(&img, img.len() as u64, true, |_, _| true).expect("search by content");
            let mut carved = HashSet::new();
            for i in 0..l.items.len() {
                let data = recover::read_item(&img, &l, i, u64::MAX).map(|d| d.0).unwrap_or_default();
                let key = (data.len(), crc32(&data));
                if known.contains(&key) {
                    carved.insert(key);
                } else {
                    s.junk += 1;
                }
            }

            let mut lost = Vec::new();
            for (r, &p) in rows.iter().zip(&possible).filter(|(r, _)| r.deleted && r.data.is_some()) {
                let key = (r.size, r.crc);
                let (n, c) = (named.contains(&r.path), carved.contains(&key));
                let e = n || c || anywhere.contains(&key);
                s.files += 1;
                s.possible += p as usize;
                s.named += n as usize;
                s.content += c as usize;
                s.either += e as usize;
                let kind = kinds.entry(r.path.rsplit('.').next().unwrap_or("").to_string()).or_default();
                kind.0 += p as usize;
                kind.1 += e as usize;
                if e && !p {
                    println!("  {name}: {} came back but was not thought possible: the score is wrong", r.path);
                }
                if p && !e {
                    lost.push(r.path.as_str());
                }
            }
            line(&name, &s);
            if missed {
                lost.iter().for_each(|p| println!("    missed {p}"));
                wrong.iter().for_each(|p| println!("    rated good but wrong: {p}"));
            }
            for (a, b) in [
                (&mut sum.files, s.files),
                (&mut sum.possible, s.possible),
                (&mut sum.named, s.named),
                (&mut sum.content, s.content),
                (&mut sum.either, s.either),
                (&mut sum.good, s.good),
                (&mut sum.broken, s.broken),
                (&mut sum.junk, s.junk),
            ] {
                *a += b;
            }
        }
    }
    line("all", &sum);
    println!("\nby kind (recovered / possible):");
    for (k, (p, e)) in kinds {
        println!("  {k:<5} {e:>4} / {p:<4}");
    }
}
