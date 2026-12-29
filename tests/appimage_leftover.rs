#![cfg(all(target_os = "linux", feature = "appimage"))]
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use updater_6529::{appimage::AppImage, measure, Artifact};

const FULL: &str = "Three older copies remain. Keep a working backup and use the manual download.";

fn image(tag: &[u8]) -> Vec<u8> {
    [
        b"\x7fELF\x02\x01\x01\0AI\x02\0\0\0\0\0\x02\0\x3e\0".as_slice(),
        tag,
    ]
    .concat()
}

struct Release {
    bytes: Vec<u8>,
    sha256: String,
}

impl Release {
    fn new(tag: &[u8]) -> Self {
        let bytes = image(tag);
        let sha256 = measure(bytes.as_slice()).unwrap().1;
        Self { bytes, sha256 }
    }
    fn record(&self) -> Artifact<'_> {
        Artifact {
            size: self.bytes.len() as u64,
            sha256: &self.sha256,
        }
    }
}

struct Case {
    dir: PathBuf,
    app: PathBuf,
    download: PathBuf,
}

impl Case {
    fn new(installed: &Release) -> Self {
        static SEQ: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().canonicalize().unwrap().join(format!(
            "appimage-leftover-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        fs::set_permissions(&dir, Permissions::from_mode(0o700)).unwrap();
        let app = dir.join("My renamed AppImage");
        let download = dir.join("next");
        fs::write(&app, &installed.bytes).unwrap();
        fs::set_permissions(&app, Permissions::from_mode(0o755)).unwrap();
        fs::write(&download, &installed.bytes).unwrap();
        fs::set_permissions(&download, Permissions::from_mode(0o600)).unwrap();
        Self { dir, app, download }
    }
    fn slot(&self) -> PathBuf {
        fs::read_dir(&self.dir)
            .unwrap()
            .flatten()
            .find(|e| e.file_type().unwrap().is_dir())
            .unwrap()
            .path()
    }
    fn stage(&self, release: &Release) {
        fs::write(&self.download, &release.bytes).unwrap();
        fs::set_permissions(&self.download, Permissions::from_mode(0o600)).unwrap();
    }
    fn names(&self) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(self.slot())
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }
}

impl Drop for Case {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.dir).unwrap();
    }
}

/// Steps 1 to 3 of the report. B replaces A, then B to C fails its
/// post-exchange check. The exchange file is then given a complete copy of C.
fn abandoned_replacement(c: &Case, a: &Release, b: &Release, third: &Release) -> PathBuf {
    c.stage(b);
    AppImage::open(&c.app)
        .unwrap()
        .install(&c.download, a.record(), b.record())
        .unwrap();
    let slot = c.slot();
    let pending = slot.join(format!("exchange-{}-{}", b.sha256, third.sha256));
    c.stage(third);
    let app = AppImage::open(&c.app).unwrap();
    assert!(app
        .install_if(&c.download, b.record(), third.record(), || {
            fs::write(slot.join("incoming"), &a.bytes).unwrap();
            true
        })
        .is_err());
    assert!(app.can_restore(b.record(), a.record()));
    drop(app);
    drop(AppImage::open(&c.app).unwrap());
    assert_eq!(fs::read(&pending).unwrap(), a.bytes);
    fs::write(&pending, &third.bytes).unwrap();
    pending
}

/// Install each later release over the one before it without confirming.
/// Returns how many replacements succeeded before the folder was full.
fn unconfirmed_chain(c: &Case, start: &Release, later: &[Release]) -> usize {
    let mut current = start;
    for (done, next) in later.iter().enumerate() {
        c.stage(next);
        let app = AppImage::open(&c.app).unwrap();
        match app.install(&c.download, current.record(), next.record()) {
            Ok(()) => {
                assert_eq!(fs::read(&c.app).unwrap(), next.bytes);
                current = next;
            }
            Err(e) => {
                assert_eq!(e.to_string(), FULL);
                assert_eq!(fs::read(&c.app).unwrap(), current.bytes);
                // A retry is refused with the same message.
                let again = app.install(&c.download, current.record(), next.record());
                assert_eq!(again.unwrap_err().to_string(), FULL);
                return done;
            }
        }
    }
    later.len()
}

#[test]
fn an_abandoned_exchange_file_does_not_use_a_recovery_slot() {
    let a = Release::new(b"A");
    let b = Release::new(b"B");
    let third = Release::new(b"C");
    let later: Vec<_> = (0..4).map(|n| Release::new(&[b'G', n])).collect();

    let plain = Case::new(&a);
    plain.stage(&b);
    AppImage::open(&plain.app)
        .unwrap()
        .install(&plain.download, a.record(), b.record())
        .unwrap();
    assert_eq!(unconfirmed_chain(&plain, &b, &later), 3);

    let c = Case::new(&a);
    let pending = abandoned_replacement(&c, &a, &b, &third);
    assert_eq!(unconfirmed_chain(&c, &b, &later), 3);
    assert_eq!(fs::read(&pending).unwrap(), third.bytes);
    let slot = c.slot();
    assert_eq!(fs::read(slot.join("previous")).unwrap(), later[1].bytes);
    assert_eq!(fs::read(slot.join("retained-1")).unwrap(), a.bytes);
    assert_eq!(fs::read(slot.join("retained-2")).unwrap(), b.bytes);
    assert_eq!(fs::read(slot.join("retained-3")).unwrap(), later[0].bytes);
}

#[test]
fn an_abandoned_exchange_file_left_after_a_restore_does_not_use_a_slot() {
    let a = Release::new(b"A");
    let b = Release::new(b"B");
    let third = Release::new(b"C");
    let d = Release::new(b"D");
    let later: Vec<_> = (0..4).map(|n| Release::new(&[b'G', n])).collect();

    let c = Case::new(&a);
    let pending = abandoned_replacement(&c, &a, &b, &third);
    let app = AppImage::open(&c.app).unwrap();
    app.restore(b.record(), a.record()).unwrap();
    app.confirm(a.record(), b.record()).unwrap();
    drop(app);
    assert!(pending.exists());
    c.stage(&d);
    AppImage::open(&c.app)
        .unwrap()
        .install(&c.download, a.record(), d.record())
        .unwrap();
    assert!(pending.exists());

    assert_eq!(unconfirmed_chain(&c, &d, &later), 3);
    assert_eq!(fs::read(&pending).unwrap(), third.bytes);
    let slot = c.slot();
    assert_eq!(fs::read(slot.join("retained-1")).unwrap(), a.bytes);
    assert_eq!(fs::read(slot.join("retained-2")).unwrap(), d.bytes);
    assert_eq!(fs::read(slot.join("retained-3")).unwrap(), later[0].bytes);
}

#[test]
fn the_same_replacement_still_reuses_its_exchange_file() {
    let a = Release::new(b"A");
    let b = Release::new(b"B");
    let third = Release::new(b"C");
    let c = Case::new(&a);
    let pending = abandoned_replacement(&c, &a, &b, &third);
    let app = AppImage::open(&c.app).unwrap();
    c.stage(&third);
    app.install(&c.download, b.record(), third.record())
        .unwrap();
    assert!(app.can_restore(third.record(), b.record()));
    assert!(!pending.exists());
    assert_eq!(fs::read(c.slot().join("retained-1")).unwrap(), a.bytes);
    assert_eq!(c.names().len(), 2);
}

#[test]
fn repeated_abandoned_replacements_stay_bounded_across_confirmations() {
    let mut live = Release::new(b"first");
    let c = Case::new(&live);
    let mut saved = Vec::new();
    for id in 0..6u8 {
        let b = Release::new(&[b'B', id]);
        let next = Release::new(&[b'C', id]);
        if id < 3 {
            let path = abandoned_replacement(&c, &live, &b, &next);
            saved.push((path, next.bytes));
        } else {
            c.stage(&b);
            AppImage::open(&c.app)
                .unwrap()
                .install(&c.download, live.record(), b.record())
                .unwrap();
            assert_eq!(unconfirmed_chain(&c, &b, &[next]), 0);
        }
        let app = AppImage::open(&c.app).unwrap();
        assert!(app.can_restore(b.record(), live.record()));
        app.confirm(b.record(), live.record()).unwrap();
        assert_eq!(fs::read(&c.app).unwrap(), b.bytes);
        assert_eq!(c.names().len(), saved.len());
        for (path, bytes) in &saved {
            assert_eq!(&fs::read(path).unwrap(), bytes);
        }
        live = b;
    }
}

#[test]
fn the_last_exchange_can_resume_beside_an_abandoned_one() {
    let a = Release::new(b"A");
    let b = Release::new(b"B");
    let third = Release::new(b"C");
    let later: Vec<_> = (0..4).map(|n| Release::new(&[b'G', n])).collect();
    let c = Case::new(&a);
    let leftover = abandoned_replacement(&c, &a, &b, &third);
    assert_eq!(unconfirmed_chain(&c, &b, &later[..2]), 2);
    let slot = c.slot();
    let malformed = slot.join("exchange-unknown-entry");
    fs::rename(&leftover, &malformed).unwrap();
    assert_eq!(unconfirmed_chain(&c, &later[1], &later[2..]), 0);
    fs::rename(&malformed, &leftover).unwrap();
    // Simulate a stop after the last candidate was staged but before the swap.
    let pending = slot.join(format!("exchange-{}-{}", later[1].sha256, later[2].sha256));
    fs::write(&pending, &later[2].bytes).unwrap();
    fs::set_permissions(&pending, Permissions::from_mode(0o755)).unwrap();
    fs::remove_file(&c.download).unwrap();
    AppImage::open(&c.app)
        .unwrap()
        .install(&c.download, later[1].record(), later[2].record())
        .unwrap();
    assert!(!pending.exists());
    let app = AppImage::open(&c.app).unwrap();
    assert!(app.can_restore(later[2].record(), later[1].record()));
    assert_eq!(fs::read(leftover).unwrap(), third.bytes);
    assert_eq!(fs::read(slot.join("retained-3")).unwrap(), later[0].bytes);
    assert_eq!(c.names().len(), 5);
}

#[test]
fn last_slot_reopens_on_both_sides_of_archive_then_rolls_back() {
    for archived in [false, true] {
        let a = Release::new(b"A");
        let b = Release::new(b"B");
        let bad = Release::new(b"C");
        let c = Case::new(&a);
        let abandoned = abandoned_replacement(&c, &a, &b, &bad);
        let later: Vec<_> = (0..4).map(|n| Release::new(&[b'G', n])).collect();
        assert_eq!(unconfirmed_chain(&c, &b, &later[..2]), 2);
        let slot = c.slot();
        let pending = slot.join(format!("exchange-{}-{}", later[1].sha256, later[2].sha256));
        fs::rename(&c.app, &pending).unwrap();
        fs::write(&c.app, &later[2].bytes).unwrap();
        fs::set_permissions(&c.app, Permissions::from_mode(0o700)).unwrap();
        if archived {
            fs::rename(slot.join("previous"), slot.join("retained-3")).unwrap();
            // Five names alone do not prove that the last move can finish.
            let unknown = slot.join("exchange-unknown-entry");
            fs::rename(&pending, &unknown).unwrap();
            assert!(AppImage::open(&c.app).is_err());
            assert!(!slot.join("previous").exists());
            fs::rename(&unknown, &pending).unwrap();
        }
        for _ in 0..3 {
            let app = AppImage::open(&c.app).unwrap();
            assert!(app.can_restore(later[2].record(), later[1].record()));
            assert_eq!(fs::read(&abandoned).unwrap(), bad.bytes);
            assert_eq!(fs::read(slot.join("retained-3")).unwrap(), later[0].bytes);
            assert!(!pending.exists());
            assert_eq!(c.names().len(), 5);
        }
        let app = AppImage::open(&c.app).unwrap();
        app.restore(later[2].record(), later[1].record()).unwrap();
        app.confirm(later[1].record(), later[2].record()).unwrap();
        drop(app);
        assert_eq!(unconfirmed_chain(&c, &later[1], &later[3..]), 1);
        assert!(AppImage::open(&c.app)
            .unwrap()
            .can_restore(later[3].record(), later[1].record()));
        assert_eq!(fs::read(&abandoned).unwrap(), bad.bytes);
    }
}
