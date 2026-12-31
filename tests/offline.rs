use disargency::*;
use std::{fs, path::Path};
const PASS: &str = "test-only passphrase";
fn note(s: &str) -> Note {
    Note {
        concern: s.into(),
        reviewed: true,
        ..Default::default()
    }
}
#[test]
fn encrypted_roundtrip() -> anyhow::Result<()> {
    let d = std::env::temp_dir().join(format!("field-{}", std::process::id()));
    fs::create_dir(&d)?;
    let path = d.join("a");
    let file = d.join("bundle");
    let mut a = Vault::unlock(&path, PASS)?;
    assert!(a.save(Note::default()).is_err());
    let id = a.save(note("secret-landmark"))?;
    drop(a);
    assert!(!String::from_utf8_lossy(&fs::read(&path)?).contains("secret-landmark"));
    assert!(Vault::unlock(&path, "incorrect secret").is_err());
    let a = Vault::unlock(&path, PASS)?;
    assert_eq!(a.list()?[0].id, id);
    a.export(&file, PASS)?;
    assert!(a.export(&file, PASS).is_err());
    let mut b = Vault::unlock(":memory:", "other vault password")?;
    b.save(note("other"))?;
    assert_eq!(b.import(&file, PASS)?, 1);
    assert_eq!(b.import(&file, PASS)?, 0);
    let mut bytes = fs::read(&file)?;
    bytes[25] ^= 1;
    fs::write(&file, bytes)?;
    assert!(b.import(&file, PASS).is_err());
    assert_eq!(b.list()?.len(), 2);
    drop(a);
    fs::remove_dir_all(d)?;
    Ok(())
}
#[test]
fn ffi_error() {
    unsafe {
        let result = field_call(c"bad json".as_ptr());
        assert!(
            std::ffi::CStr::from_ptr(result)
                .to_str()
                .unwrap()
                .contains("error")
        );
        field_free(result);
    }
}
#[test]
#[ignore = "requires downloaded models"]
fn silence() {
    assert_eq!(
        transcribe(Path::new("models"), &[0.; 32000], "")
            .unwrap_err()
            .to_string(),
        "No speech detected"
    );
}
