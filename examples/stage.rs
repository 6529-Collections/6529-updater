//! Run with `cargo run --locked --example stage`. This example uses local bytes only.
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use updater_6529::Artifact;

// In an application, both values come from the same verified release record.
const PACKAGE: Artifact<'static> = Artifact {
    size: 3,
    sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
};

fn stage_once(data: &[u8]) -> io::Result<bool> {
    let path = std::env::temp_dir().join(format!("updater-example-{}", std::process::id()));
    let mut options = OpenOptions::new();
    options.create_new(true).read(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let file = options.open(&path)?;
    let result = PACKAGE.stage(data, &file);
    drop(file);
    // We own this scratch file even if staging failed.
    fs::remove_file(path)?;
    result
}

fn main() -> io::Result<()> {
    let complete = stage_once(b"abc")?;
    let appended = stage_once(b"abcd")?;
    let mut out = io::stdout().lock();
    writeln!(out, "Exact package accepted: {complete}")?;
    writeln!(out, "Package with an extra byte accepted: {appended}")?;
    assert!(complete && !appended);
    Ok(())
}
