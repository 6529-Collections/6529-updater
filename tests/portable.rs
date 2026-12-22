//! These checks run on each supported operating system without an installer.
use std::fs::{self, File, OpenOptions};
use std::io::{self, Cursor, Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use updater_6529::{measure, unique, Artifact, Debian};

const RECORD: Artifact<'static> = Artifact {
    size: 3,
    sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
};

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_file(&self.0).unwrap();
    }
}

fn scratch() -> (Scratch, File) {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let path = std::env::temp_dir().join(format!(
        "updater-stage-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&path)
        .unwrap();
    (Scratch(path), file)
}

#[test]
fn staged_bytes_survive_close_and_reopen() {
    let (path, file) = scratch();
    assert!(RECORD.stage(&b"abc"[..], &file).unwrap());
    drop(file);
    assert!(RECORD.matches(File::open(&path.0).unwrap()).unwrap());
}

#[test]
fn failure_leaves_the_scratch_file_with_the_caller() {
    for data in [&b""[..], b"ab", b"xbc", b"abcd"] {
        let (path, file) = scratch();
        assert!(!RECORD.stage(data, &file).unwrap());
        drop(file);
        assert_eq!(fs::read(&path.0).unwrap(), &data[..data.len().min(3)]);
    }
}

#[test]
fn invalid_destinations_do_not_consume_input() {
    let (path, mut file) = scratch();
    let mut input = Cursor::new(b"abc");
    let empty = Artifact { size: 0, ..RECORD };
    assert!(!empty.stage(&mut input, &file).unwrap());
    file.seek(SeekFrom::Start(1)).unwrap();
    assert!(!RECORD.stage(&mut input, &file).unwrap());
    file.rewind().unwrap();
    file.write_all(b"keep").unwrap();
    file.rewind().unwrap();
    assert!(!RECORD.stage(&mut input, &file).unwrap());
    assert_eq!(input.position(), 0);
    drop(file);
    assert_eq!(fs::read(&path.0).unwrap(), b"keep");
}

#[test]
fn the_length_check_reads_one_byte_past_the_boundary() {
    let mut data = Cursor::new(b"abcde");
    assert!(!RECORD.matches(&mut data).unwrap());
    assert_eq!(data.position(), 4);
    let (_path, file) = scratch();
    data.rewind().unwrap();
    assert!(!RECORD.stage(&mut data, &file).unwrap());
    assert_eq!(data.position(), 4);
}

#[test]
fn current_offset_and_multiple_buffers_are_respected() {
    let data = vec![72u8; 600_000];
    let mut source = Cursor::new(&data);
    source.set_position(5);
    let (size, digest) = measure(&mut source).unwrap();
    assert_eq!(size, 599_995);
    let record = Artifact {
        size,
        sha256: &digest,
    };
    let (path, file) = scratch();
    assert!(record.stage(&data[5..], &file).unwrap());
    drop(file);
    assert_eq!(fs::read(&path.0).unwrap(), &data[5..]);
}

struct InterruptOnce(bool);

impl Read for InterruptOnce {
    fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
        if self.0 {
            self.0 = false;
            Err(io::ErrorKind::Interrupted.into())
        } else {
            Ok(0)
        }
    }
}

#[test]
fn interrupted_reads_are_retried_and_other_errors_propagate() {
    assert_eq!(
        measure(InterruptOnce(true)).unwrap(),
        measure(io::empty()).unwrap()
    );
    struct Broken;
    impl Read for Broken {
        fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
            Err(io::ErrorKind::ConnectionReset.into())
        }
    }
    let (_path, file) = scratch();
    let input = (&b"abc"[..]).chain(Broken);
    assert_eq!(
        RECORD.stage(input, &file).unwrap_err().kind(),
        io::ErrorKind::ConnectionReset
    );
}

#[test]
fn package_selection_rejects_an_ambiguous_platform() {
    let entries = [("linux", 1), ("mac", 1), ("linux", 2)];
    assert_eq!(unique(entries, |e| e.0 == "linux"), None);
    assert_eq!(unique(entries, |e| *e == ("linux", 2)), Some(("linux", 2)));
    assert_eq!(unique(entries, |e| e.0 == "windows"), None);
}

#[test]
fn debian_fields_preserve_the_epoch_and_reject_empty_or_duplicate_values() {
    let fields = "package: app\nArchitecture: amd64\nVersion: 1:2.0.0-1\n";
    let parsed = Debian::parse(fields).unwrap();
    assert_eq!(parsed.version, "1:2.0.0-1");
    assert_eq!(parsed.package, "app");
    assert!(Debian::parse(&fields.replace("amd64", "  ")).is_none());
    for line in ["PACKAGE: app", "architecture: arm64", "VERSION: 1:2.0.0-1"] {
        assert!(Debian::parse(&format!("{fields}{line}")).is_none());
    }
}
