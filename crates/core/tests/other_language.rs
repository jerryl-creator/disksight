//! The app must behave the same in every language. The language is global,
//! so these checks have a test program (and so a process) of their own.

use disksight_core::drives::{Bus, Disk};
use disksight_core::i18n::{self, Lang};
use disksight_core::partition::{Editor, KINDS, Op, Style, Target, io as ptio};
use disksight_core::{cloning, layout, lost, verify};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64};

const MIB: u64 = 1 << 20;

fn image(name: &str, size: u64) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/langtest");
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join(format!("{name}-{}.img", std::process::id()));
    std::fs::File::create(&p).unwrap().set_len(size).unwrap();
    p
}

fn write_at(p: &PathBuf, at: u64, data: &[u8]) {
    use std::io::{Seek, SeekFrom, Write};
    let mut f = std::fs::OpenOptions::new().write(true).open(p).unwrap();
    f.seek(SeekFrom::Start(at)).unwrap();
    f.write_all(data).unwrap();
}

/// The start of an ext4 filesystem of `size` bytes.
fn ext4(size: u64) -> Vec<u8> {
    let mut b = vec![0u8; 4096];
    b[1028..1032].copy_from_slice(&((size / 4096) as u32).to_le_bytes());
    b[1024 + 0x18] = 2;
    b[1024 + 0x38..1024 + 0x3A].copy_from_slice(&0xEF53u16.to_le_bytes());
    b[1024 + 0x60] = 0x40;
    b
}

#[test]
fn works_the_same_in_every_language() {
    let backups = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/langtest/backups");
    // SAFETY: the only test of this program, before it starts any thread.
    unsafe { std::env::set_var("DISKSIGHT_BACKUP_DIR", backups) };
    for lang in Lang::ALL {
        i18n::set(lang);
        lost_partition_comes_back(lang);
        matching_type_is_not_flagged(lang);
        whole_drive_filesystem_can_be_cloned(lang);
        a_passed_test_is_passed(lang);
    }
}

fn lost_partition_comes_back(lang: Lang) {
    let p = image("lost", 64 * MIB);
    write_at(&p, MIB, &ext4(40 * MIB));
    let t = Target::image(&p).unwrap();
    let table = ptio::read_table(&t).unwrap();
    let f = std::fs::File::open(&p).unwrap();
    let found = lost::search(&f, t.size, &table, true, &AtomicU64::new(0), &AtomicBool::new(false), |_| {});
    assert_eq!(found.len(), 1, "{lang:?}");
    let ops = lost::restore_ops(&t.path, &table, &found, &[0], Style::Gpt).unwrap();
    let mut ed = Editor::open(t).unwrap();
    for op in ops {
        ed.push(op).unwrap();
    }
    assert_eq!(ed.current.entries[0].ptype.kind().unwrap().label, "Linux filesystem", "{lang:?}");
    std::fs::remove_file(p).unwrap();
}

fn matching_type_is_not_flagged(lang: Lang) {
    let p = image("layout", 64 * MIB);
    let mut ed = Editor::open(Target::image(&p).unwrap()).unwrap();
    ed.push(Op::NewTable(Style::Gpt)).unwrap();
    let free = ed.current.free()[0];
    let kind = *KINDS.iter().find(|k| k.label == "Linux filesystem").unwrap();
    ed.push(ed.current.create_op(free, "40M", kind, "").unwrap()).unwrap();
    ptio::apply(&ed.plan()).unwrap();
    write_at(&p, free.start * 512, &ext4(40 * MIB));
    let t = Target::image(&p).unwrap();
    let disk = Disk {
        name: "sdz".into(),
        path: t.path.clone(),
        model: "Test".into(),
        serial: None,
        bus: Bus::Sata,
        size: t.size,
        logical_sector: 512,
        physical_sector: 512,
        rotational: None,
        removable: false,
        is_system: false,
        partitions: Vec::new(),
    };
    let m = layout::build(&disk, Some(&ptio::read_table(&t).unwrap()), Some(&std::fs::File::open(&p).unwrap()));
    let row = m.rows.iter().find(|r| r.number == Some(1)).unwrap();
    assert!(row.notes.is_empty(), "{lang:?}: {:?}", row.notes);
    std::fs::remove_file(p).unwrap();
}

fn whole_drive_filesystem_can_be_cloned(lang: Lang) {
    let (a, b) = (image("clone-a", 32 * MIB), image("clone-b", 32 * MIB));
    write_at(&a, 0, &ext4(32 * MIB));
    write_at(&a, 0, &[0xEB]); // data in sector 0 that is no partition table
    let (sa, sb) = (cloning::Side::image(&a).unwrap(), cloning::Side::image(&b).unwrap());
    let plan = cloning::plan(&sa, &sb, false, Default::default());
    assert!(plan.ok(), "{lang:?}: {:?}", plan.problems);
    let same = cloning::plan(&sa, &sa, false, Default::default());
    assert_eq!(same.problems.len(), 1, "{lang:?}: {:?}", same.problems);
    std::fs::remove_file(a).unwrap();
    std::fs::remove_file(b).unwrap();
}

fn a_passed_test_is_passed(lang: Lang) {
    let dir = image("verify", 0).parent().unwrap().to_path_buf();
    let plan = verify::plan(&dir, Some(4 * MIB), &[], None);
    if !plan.ok() {
        return; // no room here
    }
    let v = verify::start(plan, false);
    while !v.is_finished() {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert_eq!(v.verdict().level, verify::Level::Passed, "{lang:?}: {}", v.verdict().text);
    let _ = std::fs::remove_file(dir.join(format!("verify-{}.img", std::process::id())));
}
