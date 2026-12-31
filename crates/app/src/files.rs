//! Recover files: read a volume's file list (or search it by content),
//! check what the found files contain, preview them, and copy the picked
//! ones to a folder on a different drive. The source is only read.

use std::sync::PoisonError;
use crate::jobs::Jobs;
use disksight_core::category::Category;
use disksight_core::drives::{self, Disk};
use disksight_core::preview::{self, Verdict};
use disksight_core::recover::{self, Condition, Listing, Outcome, Source};
use disksight_core::task::Task;
use disksight_core::units::human;
use disksight_core::{i18n, tf};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// At most this many files are checked (the best-rated deleted ones).
const CHECK_MAX: usize = 20_000;
/// Bytes read for a picture (whole file) and for text or hex.
const PICTURE_MAX: u64 = 48 << 20;
const PEEK_MAX: u64 = 64 << 10;

#[derive(Default)]
pub struct Files {
    inner: Mutex<Inner>,
}

#[derive(Default)]
struct Inner {
    sources: Vec<Source>,
    /// Reading the list or searching: the source, the task, carving.
    list: Option<(Source, Arc<Task<Listing>>, bool)>,
    listing: Option<(Source, Arc<Listing>)>,
    /// Bumped when a new listing arrives.
    generation: u64,
    error: Option<String>,
    check: Option<Check>,
    checked: BTreeSet<usize>,
    /// Copying: the task, the bytes in all, the files picked.
    job: Option<(Arc<Task<Outcome>>, u64, Vec<usize>)>,
    result: Option<Result<Outcome, String>>,
}

struct Check {
    verdicts: Arc<Mutex<Vec<Option<Verdict>>>>,
    good: Arc<AtomicUsize>,
    gone: Arc<AtomicUsize>,
    task: Arc<Task<()>>,
    planned: usize,
}

impl Check {
    fn start(src: Source, l: Arc<Listing>) -> Check {
        let mut order: Vec<usize> = (0..l.items.len()).filter(|&i| l.items[i].deleted && l.items[i].condition.recoverable() && l.items[i].size > 0).collect();
        order.sort_by_key(|&i| (l.items[i].condition.rank(), std::cmp::Reverse(l.items[i].size)));
        order.truncate(CHECK_MAX);
        let verdicts = Arc::new(Mutex::new(vec![None; l.items.len()]));
        let (v2, planned) = (verdicts.clone(), order.len());
        let (good, gone) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
        let (g2, x2) = (good.clone(), gone.clone());
        let task = Task::spawn(move |t| {
            t.total.store(order.len() as u64, Relaxed);
            recover::with_volume(&src, |vol| {
                let mut n = 0;
                recover::check_items(vol, &l, &order, |i, v| {
                    v2.lock().unwrap_or_else(PoisonError::into_inner)[i] = Some(v);
                    match v.good() {
                        Some(true) => g2.fetch_add(1, Relaxed),
                        Some(false) => x2.fetch_add(1, Relaxed),
                        None => 0,
                    };
                    n += 1;
                    t.done.store(n, Relaxed);
                    !t.cancelled()
                });
                Ok(())
            })
            .map_err(|e| e.to_string())
        });
        Check { verdicts, good, gone, task, planned }
    }

    fn bad(&self, i: usize) -> bool {
        self.verdicts.lock().unwrap_or_else(PoisonError::into_inner).get(i).copied().flatten().and_then(Verdict::good) == Some(false)
    }
}

/// Volumes with a filesystem first, then whole disks for a content search.
fn all_sources(disks: &[Disk]) -> Vec<Source> {
    let mut v = recover::sources(disks);
    v.extend(recover::disk_sources(disks));
    v
}

// ------------------------------------------------------------ views

#[derive(Serialize)]
pub struct SrcView {
    label: String,
    raw: bool,
    ssd: bool,
}

fn src_view(s: &Source) -> SrcView {
    SrcView { label: s.label.clone(), raw: s.raw, ssd: s.ssd }
}

#[derive(Serialize)]
pub struct Status {
    /// The file list or content search running.
    reading: Option<Reading>,
    error: Option<String>,
    /// The source the results (or the running read) are from.
    current: Option<SrcView>,
    generation: u64,
    has_listing: bool,
    total: usize,
    deleted: usize,
    note: Option<String>,
    check: Option<CheckView>,
    selected: usize,
    selected_bytes: u64,
    copying: Option<Copying>,
    result: Option<ResultView>,
}

#[derive(Serialize)]
pub struct Reading {
    line: String,
    fraction: Option<f64>,
}

#[derive(Serialize)]
pub struct CheckView {
    running: bool,
    done: usize,
    planned: usize,
    good: usize,
    gone: usize,
}

#[derive(Serialize)]
pub struct Copying {
    line: String,
    fraction: f64,
}

#[derive(Serialize)]
pub struct ResultView {
    ok: bool,
    title: String,
    body: String,
    dest: Option<String>,
}

#[derive(Deserialize)]
pub struct Query {
    filter: String,
    all: bool,
    hide_bad: bool,
    kind: Option<usize>,
    /// "best", "size", "date" or "name".
    sort: String,
    desc: bool,
    offset: usize,
    limit: usize,
}

#[derive(Serialize)]
pub struct Row {
    i: usize,
    name: String,
    folder: String,
    size: u64,
    modified: u32,
    deleted: bool,
    /// good, damaged, empty, overwritten, incomplete, unsupported, erased.
    cond: &'static str,
    cond_label: String,
    verdict: Option<String>,
    recoverable: bool,
    picture: bool,
    checked: bool,
}

#[derive(Serialize)]
pub struct Page {
    shown: usize,
    rows: Vec<Row>,
    /// Per kind: (index, label, count), kinds with files only.
    kinds: Vec<(usize, &'static str, usize)>,
    damaged: usize,
}

#[derive(Serialize)]
pub struct Preview {
    i: usize,
    name: String,
    path: String,
    size: u64,
    cond_label: String,
    verdict: String,
    good: Option<bool>,
    /// "picture", "text" or "hex".
    kind: &'static str,
    text: String,
    truncated: bool,
    recoverable: bool,
}

fn cond(it: &recover::Item, bad: bool) -> &'static str {
    if bad {
        return "erased";
    }
    match it.condition {
        Condition::Good => "good",
        Condition::Partial(_) => "damaged",
        Condition::Shared(_) => "doubtful",
        Condition::Empty => "empty",
        Condition::Overwritten => "overwritten",
        Condition::Incomplete => "incomplete",
        Condition::Unsupported(_) => "unsupported",
    }
}

impl Files {
    pub fn sources(&self, refresh: bool) -> Vec<SrcView> {
        let mut g = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if refresh || g.sources.is_empty() {
            g.sources = all_sources(&drives::list().unwrap_or_default());
        }
        g.sources.iter().map(src_view).collect()
    }

    /// The source index to pick for `disk`: its first volume with a filesystem.
    pub fn source_for(&self, disk: &str) -> Option<usize> {
        let g = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        g.sources.iter().position(|s| s.disk.as_deref() == Some(disk) && !s.raw).or_else(|| g.sources.iter().position(|s| s.disk.as_deref() == Some(disk)))
    }

    /// Adds the volumes of a disk or partition image; returns the one to pick.
    pub fn add_image(&self, path: &str) -> Result<usize, String> {
        let path = PathBuf::from(path.trim());
        let v = recover::sources_in_image(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if v.is_empty() {
            return Err(tf!("No NTFS, FAT, exFAT or ext4 volume found in {}", path.display()));
        }
        let mut g = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if g.sources.is_empty() {
            g.sources = all_sources(&drives::list().unwrap_or_default());
        }
        let pick = v.iter().find(|s| !s.raw).or(v.first()).cloned();
        for s in v {
            if !g.sources.contains(&s) {
                g.sources.push(s);
            }
        }
        Ok(pick.and_then(|p| g.sources.iter().position(|s| *s == p)).unwrap_or(g.sources.len() - 1))
    }

    fn busy(g: &Inner) -> bool {
        g.list.is_some() || g.job.as_ref().is_some_and(|(t, ..)| !t.is_finished())
    }

    /// Reads the file list of source `idx`, or with `deep` searches it by content.
    pub fn start(&self, jobs: &Jobs, idx: usize, deep: bool, free_only: bool) -> Result<(), String> {
        let mut g = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if Self::busy(&g) {
            return Err(i18n::tr("Stop the running task first").into());
        }
        let src = g.sources.get(idx).cloned().ok_or_else(|| i18n::tr("That drive is no longer connected.").to_string())?;
        let deep = deep || src.raw;
        let s2 = src.clone();
        let task = if deep {
            let free_only = free_only && !src.raw;
            Task::spawn(move |t| {
                recover::with_volume(&s2, |vol| {
                    t.total.store(s2.len, Relaxed);
                    recover::carve::search_volume(vol, s2.len, free_only, |d, n| {
                        t.done.store(d, Relaxed);
                        t.set_note(n.to_string());
                        !t.cancelled()
                    })
                })
                .map(|mut l| {
                    // What was found is still worth showing, but not as complete.
                    if !disksight_core::rawio::present(&s2.path) {
                        let n = l.note.get_or_insert_with(String::new);
                        *n = format!("{} {n}", i18n::tr("The drive was disconnected during the search: it is not complete."));
                    }
                    l
                })
                .map_err(|e| disksight_core::rawio::denied(e).to_string())
            })
        } else {
            Task::spawn(move |t| {
                recover::with_volume(&s2, |vol| {
                    recover::list(vol, |d, total| {
                        t.done.store(d, Relaxed);
                        t.total.store(total, Relaxed);
                        !t.cancelled()
                    })
                })
                .map_err(|e| disksight_core::rawio::denied(e).to_string())
            })
        };
        let (a, b) = (task.clone(), task.clone());
        let label = if deep { i18n::tr("Searching by content") } else { i18n::tr("Reading the file list") };
        let h = jobs.add("MAGNIFYING_GLASS", label, "recover/files", Some(Box::new(move || (a.total.load(Relaxed) > 0).then(|| a.fraction() as f64))));
        end_when(h, move || b.is_finished());
        g.list = Some((src, task, deep));
        g.error = None;
        g.result = None;
        Ok(())
    }

    pub fn stop(&self) {
        let g = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((_, t, _)) = &g.list {
            t.stop();
        }
        if let Some((t, ..)) = &g.job {
            t.stop();
        }
        if let Some(c) = &g.check {
            c.task.stop();
        }
    }

    /// Takes finished work (a listing, a copy) into the state.
    fn poll(&self, jobs: &Jobs, g: &mut Inner) {
        if let Some((src, t, _)) = &g.list
            && let Some(r) = t.take()
        {
            let src = src.clone();
            g.list = None;
            match r {
                Ok(l) => {
                    let l = Arc::new(l);
                    if let Some(c) = &g.check {
                        c.task.stop();
                    }
                    let check = Check::start(src.clone(), l.clone());
                    let (a, b) = (check.task.clone(), check.task.clone());
                    let h = jobs.add("SHIELD_CHECK", i18n::tr("Checking found files"), "recover/files", Some(Box::new(move || Some(a.fraction() as f64))));
                    end_when(h, move || b.is_finished());
                    g.check = Some(check);
                    g.listing = Some((src, l));
                    g.generation += 1;
                    g.checked.clear();
                }
                Err(e) => g.error = Some(e),
            }
        }
        if let Some((t, _, picks)) = &g.job
            && let Some(r) = t.take()
        {
            // Other ticks stay, and all of them when stopped halfway.
            if r.is_ok() && !t.cancelled() {
                for i in picks {
                    g.checked.remove(i);
                }
            }
            g.job = None;
            g.result = Some(r);
        }
    }

    pub fn status(&self, jobs: &Jobs) -> Status {
        let mut g = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        self.poll(jobs, &mut g);
        let reading = g.list.as_ref().map(|(_, t, carving)| {
            let (d, n) = (t.done.load(Relaxed), t.total.load(Relaxed));
            if *carving {
                let eta = disksight_core::units::time_left(d, n, t.elapsed_secs()).map(|e| format!(" · {e}")).unwrap_or_default();
                Reading { line: tf!("Searching by content… {} of {} · {} found{eta}", human(d), human(n), t.note()), fraction: Some(t.fraction() as f64) }
            } else {
                Reading { line: tf!("Reading the file table… {} records", d), fraction: (n > 0).then(|| t.fraction() as f64) }
            }
        });
        let current = g.list.as_ref().map(|(s, _, _)| s).or(g.listing.as_ref().map(|(s, _)| s)).map(src_view);
        let listing = g.listing.as_ref().map(|(_, l)| l.clone());
        let selected_bytes = listing.as_ref().map_or(0, |l| g.checked.iter().map(|&i| l.items[i].size).sum());
        Status {
            reading,
            error: g.error.clone(),
            current,
            generation: g.generation,
            has_listing: listing.is_some(),
            total: listing.as_ref().map_or(0, |l| l.items.len()),
            deleted: listing.as_ref().map_or(0, |l| l.deleted),
            note: listing.as_ref().and_then(|l| l.note.clone()),
            check: g.check.as_ref().map(|c| CheckView {
                running: !c.task.is_finished(),
                done: c.task.done.load(Relaxed) as usize,
                planned: c.planned,
                good: c.good.load(Ordering::Relaxed),
                gone: c.gone.load(Ordering::Relaxed),
            }),
            selected: g.checked.len(),
            selected_bytes,
            copying: g.job.as_ref().map(|(t, bytes, _)| Copying { line: tf!("Copying… {} of {}", human(t.done.load(Relaxed)), human(*bytes)), fraction: t.fraction() as f64 }),
            result: g.result.as_ref().map(|r| match r {
                Ok(o) => {
                    let mut body = tf!("{} in all.", human(o.bytes));
                    if !o.partial.is_empty() {
                        body += &tf!(" Damaged parts were filled with zeros in: {}.", o.partial.iter().take(3).cloned().collect::<Vec<_>>().join(", "));
                    }
                    if !o.failed.is_empty() {
                        body += &tf!(" Not saved: {}.", o.failed.iter().take(3).cloned().collect::<Vec<_>>().join(", "));
                    }
                    ResultView {
                        ok: o.failed.is_empty(),
                        title: if o.failed.is_empty() { tf!("{} file(s) saved to {}", o.saved, o.dest.display()) } else { tf!("{} saved, {} could not be read", o.saved, o.failed.len()) },
                        body,
                        dest: Some(o.dest.display().to_string()),
                    }
                }
                Err(e) => ResultView { ok: false, title: i18n::tr("Recovery failed").into(), body: e.clone(), dest: None },
            }),
        }
    }

    /// Indices of the files `q` shows, in list order, plus the kind counts.
    fn filtered(g: &Inner, q: &Query) -> (Vec<usize>, [usize; Category::COUNT], usize) {
        let mut counts = [0usize; Category::COUNT];
        let mut damaged = 0;
        let mut v = Vec::new();
        let Some((_, l)) = &g.listing else { return (v, counts, 0) };
        let needle = q.filter.trim().to_lowercase();
        let verdicts = g.check.as_ref().map(|c| c.verdicts.lock().unwrap_or_else(PoisonError::into_inner));
        let bad = |i: usize| verdicts.as_ref().and_then(|v| v.get(i).copied().flatten()).and_then(Verdict::good) == Some(false);
        for (i, it) in l.items.iter().enumerate() {
            if !(q.all || it.deleted) || (q.hide_bad && (!it.condition.recoverable() || bad(i))) {
                continue;
            }
            if !needle.is_empty() && !it.name.to_lowercase().contains(&needle) && !it.folder.to_lowercase().contains(&needle) {
                continue;
            }
            let cat = Category::of(&it.name);
            counts[cat.index()] += 1;
            damaged += matches!(it.condition, Condition::Partial(_)) as usize;
            if q.kind.is_none_or(|k| k == cat.index()) {
                v.push(i);
            }
        }
        (v, counts, damaged)
    }

    /// The first `n` of `v` in the order `q` asks for.
    fn first(items: &[recover::Item], v: Vec<usize>, q: &Query, n: usize) -> Vec<usize> {
        fn pick<K: Ord>(v: Vec<usize>, n: usize, desc: bool, key: impl Fn(usize) -> K) -> Vec<usize> {
            // The index keeps equal ones in list order.
            let mut v: Vec<(K, usize)> = v.into_iter().map(|i| (key(i), i)).collect();
            let order = |a: &(K, usize), b: &(K, usize)| if desc { b.cmp(a) } else { a.cmp(b) };
            // Sorting a million files to show 300 is most of the wait.
            if n < v.len() {
                v.select_nth_unstable_by(n, order);
                v.truncate(n);
            }
            v.sort_unstable_by(order);
            v.into_iter().map(|(_, i)| i).collect()
        }
        match q.sort.as_str() {
            "size" => pick(v, n, q.desc, |i| items[i].size),
            "date" => pick(v, n, q.desc, |i| items[i].modified),
            "name" => pick(v, n, q.desc, |i| items[i].name.to_lowercase()),
            _ => pick(v, n, q.desc, |i| (items[i].condition.rank(), std::cmp::Reverse(items[i].size))),
        }
    }

    pub fn view(&self, q: &Query) -> Page {
        let g = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        let (v, counts, damaged) = Self::filtered(&g, q);
        let Some((_, l)) = &g.listing else { return Page { shown: 0, rows: Vec::new(), kinds: Vec::new(), damaged: 0 } };
        let shown = v.len();
        let rows = Self::first(&l.items, v, q, q.offset.saturating_add(q.limit))
            .into_iter()
            .skip(q.offset)
            .map(|i| {
                let it = &l.items[i];
                let verdict = g.check.as_ref().and_then(|c| c.verdicts.lock().unwrap_or_else(PoisonError::into_inner).get(i).copied().flatten());
                let bad = verdict.and_then(Verdict::good) == Some(false);
                Row {
                    i,
                    name: it.name.clone(),
                    folder: it.folder.replace('/', std::path::MAIN_SEPARATOR_STR),
                    size: it.size,
                    modified: it.modified,
                    deleted: it.deleted,
                    cond: cond(it, bad),
                    cond_label: it.condition.label(),
                    verdict: verdict.map(Verdict::message),
                    recoverable: it.condition.recoverable(),
                    picture: preview::shows_picture(&it.name),
                    checked: g.checked.contains(&i),
                }
            })
            .collect();
        Page {
            shown,
            rows,
            kinds: Category::ALL.iter().filter(|c| counts[c.index()] > 0).map(|c| (c.index(), c.label(), counts[c.index()])).collect(),
            damaged,
        }
    }

    pub fn tick(&self, i: usize, on: bool) {
        let mut g = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        let ok = g.listing.as_ref().is_some_and(|(_, l)| l.items.get(i).is_some_and(|it| it.condition.recoverable()));
        if on && ok {
            g.checked.insert(i);
        } else {
            g.checked.remove(&i);
        }
    }

    /// Ticks every recoverable file `q` shows, leaving out ones the content
    /// check found erased or overwritten; or with `none`, clears the ticks.
    pub fn select(&self, q: &Query, none: bool) {
        let mut g = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if none {
            g.checked.clear();
            return;
        }
        let (v, _, _) = Self::filtered(&g, q);
        let Some((_, l)) = g.listing.clone() else { return };
        let keep: Vec<usize> = v.into_iter().filter(|&i| l.items[i].condition.recoverable() && !g.check.as_ref().is_some_and(|c| c.bad(i))).collect();
        g.checked.extend(keep);
    }

    fn item(&self, i: usize) -> Result<(Source, Arc<Listing>), String> {
        let g = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        let (s, l) = g.listing.clone().ok_or("no listing")?;
        if i >= l.items.len() {
            return Err("no such file".into());
        }
        Ok((s, l))
    }

    /// A look at file `i`: its verdict, and text or hex of its start.
    pub fn preview(&self, i: usize) -> Result<Preview, String> {
        let (src, l) = self.item(i)?;
        let it = &l.items[i];
        let pic = preview::shows_picture(&it.name);
        let (b, truncated) = recover::with_volume(&src, |v| recover::read_item(v, &l, i, PEEK_MAX)).map_err(|e| e.to_string())?;
        let verdict = preview::verdict(&it.name, &b);
        let text = preview::text(&b, 400);
        let (kind, text) = if pic {
            ("picture", String::new())
        } else if verdict == Verdict::Text || (!text.is_empty() && !b.is_empty() && b.iter().take(4096).all(|&c| c >= 9 && c != 0x7f)) {
            ("text", text)
        } else {
            ("hex", preview::hex(&b, 4096))
        };
        Ok(Preview {
            i,
            name: it.name.clone(),
            path: it.path(),
            size: it.size,
            cond_label: it.condition.label(),
            verdict: verdict.message(),
            good: verdict.good(),
            kind,
            text,
            truncated,
            recoverable: it.condition.recoverable(),
        })
    }

    /// The picture bytes of file `i` (for a RAW file, its embedded JPEG).
    pub fn picture(&self, i: usize) -> Result<Vec<u8>, String> {
        let (src, l) = self.item(i)?;
        let it = &l.items[i];
        if !preview::shows_picture(&it.name) {
            return Err("not a picture".into());
        }
        let max = if preview::is_raw(&it.name) { preview::RAW_READ } else { PICTURE_MAX };
        let (b, _) = recover::with_volume(&src, |v| recover::read_item(v, &l, i, max)).map_err(|e| e.to_string())?;
        preview::picture(&it.name, &b).map(<[u8]>::to_vec).ok_or_else(|| i18n::tr("No preview picture in this file").to_string())
    }

    /// A folder on another drive than the source, to save to.
    pub fn suggest_dest(&self) -> Option<String> {
        let g = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        let src = g.listing.as_ref().map(|(s, _)| s.clone())?;
        drop(g);
        let disks = drives::list().unwrap_or_default();
        let (dir, _) = crate::recovery::suggest_dir(&disks, src.disk.as_deref())?;
        Some(dir.join("Recovered files").display().to_string())
    }

    /// Why `dest` can't take the ticked files (or `only`), if it can't.
    pub fn dest_problems(&self, dest: &str, only: Option<usize>) -> Vec<String> {
        let g = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        let Some((src, l)) = g.listing.clone() else { return Vec::new() };
        let bytes: u64 = match only {
            Some(i) => l.items.get(i).map_or(0, |it| it.size),
            None => g.checked.iter().map(|&i| l.items[i].size).sum(),
        };
        drop(g);
        if dest.trim().is_empty() {
            return vec![i18n::tr("Choose a folder on a different drive.").into()];
        }
        recover::dest_problems(Path::new(dest.trim()), &src, bytes, &drives::list().unwrap_or_default())
    }

    /// Copies the ticked files (or only `only`) to `dest`, after checking
    /// it again: not on the source drive, with room for them.
    pub fn recover(&self, jobs: &Jobs, dest: &str, only: Option<usize>) -> Result<(), String> {
        let problems = self.dest_problems(dest, only);
        if !problems.is_empty() {
            return Err(problems.join("\n"));
        }
        let mut g = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if Self::busy(&g) {
            return Err(i18n::tr("Stop the running task first").into());
        }
        let (src, l) = g.listing.clone().ok_or("no listing")?;
        let picks: Vec<usize> = match only {
            Some(i) => vec![i],
            None => g.checked.iter().copied().collect(),
        };
        if picks.is_empty() {
            return Err(i18n::tr("Tick the files to recover first.").into());
        }
        let bytes: u64 = picks.iter().map(|&i| l.items[i].size).sum();
        let dest = PathBuf::from(dest.trim());
        let picked = picks.clone();
        let task = Task::spawn(move |t| {
            t.total.store(bytes, Relaxed);
            recover::with_volume(&src, |vol| {
                recover::recover(vol, &l, &picks, &dest, |b| {
                    t.done.store(b, Relaxed);
                    !t.cancelled()
                })
            })
            .map_err(|e| e.to_string())
        });
        let (a, b) = (task.clone(), task.clone());
        let h = jobs.add("LIFEBUOY", i18n::tr("Recovering files"), "recover/files", Some(Box::new(move || Some(a.fraction() as f64))));
        end_when(h, move || b.is_finished());
        g.job = Some((task, bytes, picked));
        g.result = None;
        Ok(())
    }

    pub fn clear_result(&self) {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner).result = None;
    }

    /// For the report: the last copy, if any.
    pub fn outcome(&self) -> Option<Outcome> {
        match &self.inner.lock().unwrap_or_else(PoisonError::into_inner).result {
            Some(Ok(o)) => Some(o.clone()),
            _ => None,
        }
    }
}

fn end_when(job: crate::jobs::Handle, done: impl Fn() -> bool + Send + 'static) {
    crate::recovery::end_when(job, done)
}

#[cfg(test)]
mod unit {
    use super::*;

    /// A FAT32 image with a deleted file: the list finds it, the check
    /// and preview read it, and recovering it gives back the same bytes.
    /// The image itself is never written.
    #[test]
    fn finds_and_recovers_a_deleted_file_from_an_image() {
        let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
        let img = target.join(format!("files-{}.img", std::process::id()));
        let out = target.join(format!("files-out-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        let run = |cmd: &str, args: &[&str]| std::process::Command::new(cmd).args(args).output().map(|o| o.status.success()).unwrap_or(false);
        let _ = std::fs::remove_file(&img);
        std::fs::File::create(&img).unwrap().set_len(64 << 20).unwrap();
        let data: Vec<u8> = (0..200_000u32).flat_map(|i| (i.wrapping_mul(2_654_435_761)).to_le_bytes()).collect();
        let file = target.join(format!("files-src-{}.bin", std::process::id()));
        std::fs::write(&file, &data).unwrap();
        let s = img.display().to_string();
        if !run("mkfs.fat", &["-F", "32", &s]) || !run("mcopy", &["-i", &s, &file.display().to_string(), "::/lost.bin"]) || !run("mdel", &["-i", &s, "::/lost.bin"]) {
            eprintln!("mkfs.fat or mtools missing: skipped");
            let _ = std::fs::remove_file(&img);
            let _ = std::fs::remove_file(&file);
            return;
        }
        std::fs::remove_file(&file).unwrap();
        let before = std::fs::read(&img).unwrap();

        let f = Files::default();
        let jobs = Jobs::default();
        let idx = f.add_image(&s).unwrap();
        f.start(&jobs, idx, false, false).unwrap();
        let st = loop {
            let st = f.status(&jobs);
            if st.has_listing || st.error.is_some() {
                break st;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        };
        assert!(st.error.is_none(), "{:?}", st.error);
        assert_eq!(st.deleted, 1);
        let q = Query { filter: String::new(), all: false, hide_bad: false, kind: None, sort: "best".into(), desc: false, offset: 0, limit: 100 };
        let page = f.view(&q);
        assert_eq!(page.rows.len(), 1);
        let row = &page.rows[0];
        assert!(row.name.ends_with("lost.bin") || row.name.to_lowercase().contains("ost.bin"), "{}", row.name);
        assert_eq!(row.cond, "good");
        assert!(f.preview(row.i).unwrap().kind == "hex");
        // Not onto the source: an image's folder is on the same drive as
        // target/ only by coincidence, so use a folder and check the copy.
        f.select(&q, false);
        assert_eq!(f.status(&jobs).selected, 1);
        f.recover(&jobs, &out.display().to_string(), None).unwrap();
        let st = loop {
            let st = f.status(&jobs);
            if st.result.is_some() {
                break st;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        };
        let r = st.result.unwrap();
        assert!(r.ok, "{} {}", r.title, r.body);
        let got = std::fs::read_dir(&out).unwrap().flatten().find(|e| e.path().is_file()).unwrap().path();
        assert_eq!(std::fs::read(got).unwrap(), data);
        assert_eq!(std::fs::read(&img).unwrap(), before, "the image was only read");
        std::fs::remove_dir_all(&out).unwrap();
        std::fs::remove_file(&img).unwrap();
    }

    /// `f` with the list of an image that had `names` on it, all deleted;
    /// None without mkfs.fat and mtools.
    fn listed(tag: &str, names: &[&str]) -> Option<(Files, Jobs, PathBuf)> {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target").join(format!("files-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let img = dir.join("card.img").display().to_string();
        std::fs::File::create(&img).unwrap().set_len(64 << 20).unwrap();
        let run = |cmd: &str, args: &[&str]| std::process::Command::new(cmd).args(args).output().is_ok_and(|o| o.status.success());
        let mut ok = run("mkfs.fat", &["-F", "32", &img]);
        for n in names {
            let file = dir.join(n).display().to_string();
            std::fs::write(&file, n.repeat(3000)).unwrap();
            ok = ok && run("mcopy", &["-i", &img, &file, "::/"]);
        }
        ok = ok && names.iter().all(|n| run("mdel", &["-i", &img, &format!("::/{n}")]));
        if !ok {
            eprintln!("mkfs.fat or mtools missing: skipped");
            let _ = std::fs::remove_dir_all(&dir);
            return None;
        }
        let (f, jobs) = (Files::default(), Jobs::default());
        f.start(&jobs, f.add_image(&img).unwrap(), false, false).unwrap();
        while !f.status(&jobs).has_listing {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        Some((f, jobs, dir))
    }

    fn query(sort: &str, desc: bool, limit: usize) -> Query {
        Query { filter: String::new(), all: true, hide_bad: false, kind: None, sort: sort.into(), desc, offset: 0, limit }
    }

    /// Saving one file from its preview leaves the ticked ones ticked;
    /// stopping a copy does too; saving the ticked ones unticks them.
    #[test]
    fn saving_one_file_keeps_the_other_ticks() {
        let Some((f, jobs, dir)) = listed("ticks", &["first.txt", "second.txt", "third.txt"]) else { return };
        let ids: Vec<usize> = f.view(&query("best", false, 100)).rows.iter().map(|r| r.i).collect();
        let save = |only, stop: bool| {
            f.recover(&jobs, &dir.join("out").display().to_string(), only).unwrap();
            if stop {
                f.stop();
            }
            while f.status(&jobs).result.is_none() {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            let mut on: Vec<usize> = f.view(&query("best", false, 100)).rows.iter().filter(|r| r.checked).map(|r| r.i).collect();
            on.sort();
            on
        };
        f.tick(ids[0], true);
        f.tick(ids[1], true);
        let mut two = vec![ids[0], ids[1]];
        two.sort();
        assert_eq!(save(Some(ids[2]), false), two);
        assert_eq!(save(None, true), two);
        std::fs::remove_dir_all(dir.join("out")).unwrap();
        assert_eq!(save(None, false), Vec::<usize>::new());
        assert_eq!(std::fs::read_dir(dir.join("out")).unwrap().count(), 2);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A page is the start of the whole sorted list, however far it goes.
    #[test]
    fn a_page_is_the_start_of_the_sorted_list() {
        let Some((f, _jobs, dir)) = listed("order", &["one.txt"]) else { return };
        {
            let mut g = f.inner.lock().unwrap();
            let (src, l) = g.listing.clone().unwrap();
            let items = (0..5000usize)
                .map(|n| {
                    let mut it = l.items[0].clone();
                    it.name = format!("{}{}.txt", if n % 2 == 0 { "A" } else { "a" }, n * 7 % 900);
                    it.size = (n * 31 % 700) as u64;
                    it.modified = (n * 17 % 800) as u32;
                    it.condition = if n % 3 == 0 { Condition::Partial(9) } else { Condition::Good };
                    it
                })
                .collect();
            g.listing = Some((src, Arc::new(Listing { items, ..Default::default() })));
        }
        for sort in ["best", "size", "date", "name"] {
            for desc in [false, true] {
                let all = f.view(&query(sort, desc, 5000)).rows;
                assert_eq!(all.len(), 5000, "{sort}: every row can be shown");
                for w in all.windows(2) {
                    let (a, b) = if desc { (&w[1], &w[0]) } else { (&w[0], &w[1]) };
                    let right = match sort {
                        "size" => (a.size, a.i) < (b.size, b.i),
                        "date" => (a.modified, a.i) < (b.modified, b.i),
                        "name" => (a.name.to_lowercase(), a.i) < (b.name.to_lowercase(), b.i),
                        _ => (a.cond != "good", b.size, a.i) < (b.cond != "good", a.size, b.i),
                    };
                    assert!(right, "{sort} desc={desc}: {} then {}", w[0].name, w[1].name);
                }
                for n in [1, 300, 2300] {
                    let page: Vec<usize> = f.view(&query(sort, desc, n)).rows.iter().map(|r| r.i).collect();
                    assert_eq!(page, all[..n].iter().map(|r| r.i).collect::<Vec<_>>(), "{sort} desc={desc} {n}");
                }
            }
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
