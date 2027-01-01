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
    let transfer = "test-only distinct transfer";
    assert!(a.export(&file, PASS).is_err());
    assert!(!file.exists());
    a.export(&file, transfer)?;
    assert!(a.export(&file, transfer).is_err());
    let mut b = Vault::unlock(":memory:", "other vault password")?;
    b.save(note("other"))?;
    assert_eq!(b.import(&file, transfer)?, 1);
    assert_eq!(b.import(&file, transfer)?, 0);
    let mut bytes = fs::read(&file)?;
    bytes[25] ^= 1;
    fs::write(&file, bytes)?;
    assert!(b.import(&file, transfer).is_err());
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

#[test]
fn reject_invalid_input_before_loading_models() {
    let absent = Path::new("no-models-here");
    for audio in [
        vec![],
        vec![f32::NAN],
        vec![f32::INFINITY],
        vec![0.; 1_920_001],
    ] {
        let error = transcribe(absent, &audio, "").unwrap_err().to_string();
        assert!(
            error.contains("audio") || error.contains("sample"),
            "{error}"
        );
    }
}

#[test]
fn reject_stereo_imports() -> anyhow::Result<()> {
    let path = std::env::temp_dir().join(format!("stereo-{}.wav", std::process::id()));
    let mut writer = hound::WavWriter::create(
        &path,
        hound::WavSpec {
            channels: 2,
            sample_rate: 16_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        },
    )?;
    writer.write_sample(1i16)?;
    writer.write_sample(-1i16)?;
    writer.finalize()?;
    let result = wav_at(Path::new("absent"), &path, "ur", false);
    fs::remove_file(path)?;
    assert!(result.unwrap_err().to_string().contains("mono"));
    Ok(())
}

#[test]
fn extremely_faint_audio_asks_for_a_new_recording() {
    let e = transcribe(Path::new("absent"), &[3. / 32768.; 16000], "en").unwrap_err();
    assert!(e.to_string().contains("too quiet"));
}
