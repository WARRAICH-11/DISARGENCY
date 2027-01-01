mod audio;
pub mod packs;
mod sync;
pub mod translate;
mod voices;
use anyhow::{Result, anyhow, ensure};
use chacha20poly1305::{
    KeyInit, XChaCha20Poly1305 as Cipher,
    aead::{Aead, AeadCore, OsRng},
};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::{fs, path::Path, time::SystemTime};

#[derive(Default, Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Note {
    pub concern: String,
    pub location: String,
    pub action: String,
    pub turns: String,
    pub reviewed: bool,
}
#[derive(Serialize, Deserialize, Debug)]
pub struct Entry {
    pub id: String,
    pub time: u64,
    pub note: Note,
}
fn key(pass: &str, salt: &[u8]) -> Result<Cipher> {
    ensure!(pass.chars().count() >= 12, "Use at least 12 characters");
    let mut k = [0; 32];
    argon2::Argon2::default()
        .hash_password_into(pass.as_bytes(), salt, &mut k)
        .map_err(|_| anyhow!("Key derivation failed"))?;
    Ok(Cipher::new((&k).into()))
}
fn seal(c: &Cipher, data: &[u8]) -> Result<Vec<u8>> {
    let n = Cipher::generate_nonce(&mut OsRng);
    Ok([
        n.to_vec(),
        c.encrypt(&n, data)
            .map_err(|_| anyhow!("Encryption failed"))?,
    ]
    .concat())
}
fn open(c: &Cipher, b: &[u8]) -> Result<Vec<u8>> {
    ensure!(b.len() >= 40, "Truncated data");
    c.decrypt(b[..24].into(), &b[24..])
        .map_err(|_| anyhow!("Wrong passphrase or damaged data"))
}
pub struct Vault {
    db: Connection,
    c: Cipher,
}
impl Vault {
    #[cfg(feature = "desktop")]
    pub fn fork(&self) -> Result<Self> {
        let p = self.db.path().ok_or(anyhow!("No notebook path"))?;
        Ok(Self {
            db: Connection::open_with_flags(p, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)?,
            c: self.c.clone(),
        })
    }
    pub fn unlock(path: impl AsRef<Path>, pass: &str) -> Result<Self> {
        let mut db = Connection::open(path)?;
        let tx = db.transaction()?;
        tx.execute_batch("CREATE TABLE IF NOT EXISTS header(id INTEGER PRIMARY KEY CHECK(id=1),salt BLOB,checkval BLOB); CREATE TABLE IF NOT EXISTS notes(id TEXT PRIMARY KEY, body BLOB NOT NULL);")?;
        let (salt, check) =
            if tx.query_row("SELECT count(*) FROM header", [], |r| r.get::<_, i64>(0))? == 0 {
                let salt = Cipher::generate_nonce(&mut OsRng).to_vec();
                let check = seal(&key(pass, &salt)?, b"DIS1")?;
                tx.execute("INSERT INTO header VALUES(1,?,?)", [&salt, &check])?;
                (salt, check)
            } else {
                tx.query_row("SELECT salt,checkval FROM header", [], |r| {
                    Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, Vec<u8>>(1)?))
                })?
            };
        let c = key(pass, &salt)?;
        ensure!(open(&c, &check)? == b"DIS1", "Invalid vault");
        tx.commit()?;
        Ok(Self { db, c })
    }
    pub fn save(&mut self, note: Note) -> Result<String> {
        let id = Cipher::generate_nonce(&mut OsRng)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        let time = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)?
            .as_secs();
        self.merge(vec![Entry {
            id: id.clone(),
            time,
            note,
        }])?;
        Ok(id)
    }
    fn merge(&mut self, entries: Vec<Entry>) -> Result<usize> {
        let tx = self.db.transaction()?;
        let mut count = 0;
        for e in entries {
            ensure!(
                e.note.reviewed && !e.note.concern.trim().is_empty(),
                "Enter a concern and confirm review and consent"
            );
            ensure!(
                e.id.len() == 48 && e.id.bytes().all(|b| b.is_ascii_hexdigit()),
                "Invalid reference"
            );
            let data = serde_json::to_vec(&e)?;
            let added = tx.execute(
                "INSERT OR IGNORE INTO notes VALUES(?,?)",
                rusqlite::params![e.id, seal(&self.c, &data)?],
            )?;
            if added == 0 {
                let old: Vec<u8> =
                    tx.query_row("SELECT body FROM notes WHERE id=?", [e.id], |r| r.get(0))?;
                ensure!(open(&self.c, &old)? == data, "Conflicting record");
            }
            count += added;
        }
        tx.commit()?;
        Ok(count)
    }
    pub fn list(&self) -> Result<Vec<Entry>> {
        let mut q = self
            .db
            .prepare("SELECT id,body FROM notes ORDER BY rowid DESC")?;
        let mut rows = q.query([])?;
        let mut entries = vec![];
        while let Some(r) = rows.next()? {
            let e: Entry = serde_json::from_slice(&open(&self.c, &r.get::<_, Vec<u8>>(1)?)?)?;
            ensure!(e.id == r.get::<_, String>(0)?, "Record mismatch");
            entries.push(e)
        }
        Ok(entries)
    }
    fn check_transfer_password(&self, secret: &str) -> Result<()> {
        let (salt, check): (Vec<u8>, Vec<u8>) =
            self.db
                .query_row("SELECT salt,checkval FROM header WHERE id=1", [], |r| {
                    Ok((r.get(0)?, r.get(1)?))
                })?;
        ensure!(
            open(&key(secret, &salt)?, &check).is_err(),
            "Use a separate transfer password"
        );
        Ok(())
    }
    fn bundle(&self, secret: &str) -> Result<Vec<u8>> {
        let salt = Cipher::generate_nonce(&mut OsRng);
        let body = seal(&key(secret, &salt)?, &serde_json::to_vec(&self.list()?)?)?;
        Ok([salt.to_vec(), body].concat())
    }
    pub fn export(&self, path: &Path, secret: &str) -> Result<()> {
        use std::io::Write;
        self.check_transfer_password(secret)?;
        let body = self.bundle(secret)?;
        ensure!(body.len() <= 16 * 1024 * 1024, "Bundle exceeds 16 MiB");
        let mut file = fs::File::create_new(path)?;
        file.write_all(&body)?;
        file.sync_all()?;
        Ok(())
    }
    pub fn import(&mut self, path: &Path, secret: &str) -> Result<usize> {
        ensure!(
            fs::metadata(path)?.len() <= 16 * 1024 * 1024,
            "Bundle exceeds 16 MiB"
        );
        self.import_bytes(&fs::read(path)?, secret)
    }
    fn import_bytes(&mut self, b: &[u8], secret: &str) -> Result<usize> {
        ensure!(b.len() >= 64, "Incomplete bundle");
        self.merge(serde_json::from_slice(&open(
            &key(secret, &b[..24])?,
            &b[24..],
        )?)?)
    }
}
pub fn transcribe(root: &Path, pcm: &[f32], language: &str) -> Result<String> {
    transcribe_clip(root, pcm, language, false)
}
pub fn transcribe_clip(root: &Path, pcm: &[f32], language: &str, group: bool) -> Result<String> {
    use tinyasr::{Models, Transcription, lid::Model};
    ensure!(
        !pcm.is_empty() && pcm.len() <= 16000 * 120,
        "Use up to two minutes of 16 kHz audio"
    );
    ensure!(pcm.iter().all(|x| x.is_finite()), "Invalid audio sample");
    let peak = pcm.iter().map(|x| x.abs()).fold(0.0_f32, f32::max);
    ensure!(
        peak == 0.0 || peak >= 0.0002,
        "Recording too quiet. Move closer and record again."
    );
    let leveled = audio::level(pcm);
    let pcm = leveled.as_ref();
    let vad = root.join("silero_vad.onnx");
    let mut lid = Model::from_file(root.join("tinylid.bin")).map_err(anyhow::Error::msg)?;
    lid.set_vad(&fs::read(&vad)?).map_err(anyhow::Error::msg)?;
    let ranges = lid.speech_ranges(pcm).unwrap_or_default();
    ensure!(!ranges.is_empty(), "No speech detected");
    let (lang, label) = if language.trim().is_empty() || language == "ur-en" {
        let (l, p) = lid
            .detect(
                pcm,
                if language == "ur-en" {
                    &["ur", "en"]
                } else {
                    &["ur", "en", "ar", "es", "fr", "de", "it", "pt"]
                },
            )
            .ok_or(anyhow!("Language unknown"))?;
        ensure!(
            p >= 0.20,
            "Language uncertain. Select the language and try again."
        );
        (l, format!("estimate {:.0}%", 100. * p))
    } else {
        (language.trim().to_owned(), "manual".to_string())
    };
    ensure!(
        lang.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'),
        "Invalid language"
    );
    let mut pack = root.join(format!("{lang}.tzf"));
    if !pack.exists() && ["en", "es", "it", "pt"].contains(&lang.as_str()) {
        pack = root.join("en-es-it-pt.tzf");
    }
    if lang == "ur" || lang == "hi" || lang == "mr" {
        pack = root.join("hi-mr-ur.tzf");
    }
    if !pack.exists() && ["fr", "de"].contains(&lang.as_str()) {
        pack = root.join("fr-de.tzf");
    }
    ensure!(
        pack.is_file(),
        "{lang}: missing pack. Use the language pack controls or choose another language."
    );
    let model = Models::load_file(pack, vad)
        .map_err(|e| anyhow!("{lang} ({label}) • install or check model: {e}"))?;
    let mut groups = voices::Groups::default();
    let mut out = String::new();
    // Preserve sentence context through short pauses. When speaker grouping
    // is requested, keep independent boundaries and avoid repeated audio.
    let windows = if group {
        ranges
            .iter()
            .enumerate()
            .map(|(i, &(start, end))| {
                let left = if i == 0 {
                    0
                } else {
                    (ranges[i - 1].1 + start) / 2
                };
                let right = ranges
                    .get(i + 1)
                    .map_or(pcm.len(), |next| (end + next.0) / 2);
                (
                    start,
                    end,
                    left.max(start.saturating_sub(4800)),
                    right.min(end + 4800),
                )
            })
            .collect::<Vec<_>>()
    } else {
        vec![(ranges[0].0, ranges.last().unwrap().1, 0, pcm.len())]
    };
    for (start, end, left, right) in windows {
        let mut tx = Transcription::new(&model, &lang, 4).map_err(anyhow::Error::msg)?;
        tx.push(&pcm[left..right]);
        tx.finish();
        for piece in tx {
            let Some(first) = piece.first() else { continue };
            let timestamp = left as f32 / 16000. + first.start;
            let mut line = String::new();
            for w in piece {
                if !w.join && !line.is_empty() {
                    line.push(' ')
                }
                line.push_str(&w.text)
            }
            if !line.is_empty() {
                let speaker = if group {
                    format!(" • {}", groups.label(&pcm[start..end]))
                } else {
                    String::new()
                };
                out += &format!("[{:.1}s • {lang} {label}{speaker}] {line}\n", timestamp);
            }
        }
    }
    ensure!(!out.is_empty(), "Could not transcribe speech");
    Ok(out)
}

pub fn wav(path: &str, lang: &str) -> Result<String> {
    wav_at(Path::new("models"), Path::new(path), lang, false)
}
pub fn wav_at(root: &Path, path: &Path, lang: &str, group: bool) -> Result<String> {
    let mut r = hound::WavReader::open(path)?;
    let s = r.spec();
    ensure!(
        s.channels == 1
            && s.sample_rate == 16000
            && s.bits_per_sample == 16
            && r.duration() <= 1920000,
        "Use mono 16 kHz PCM16 WAV up to 120 seconds"
    );
    let pcm = r
        .samples::<i16>()
        .map(|v| v.map(|x| x as f32 / 32768.))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    transcribe_clip(root, &pcm, lang, group)
}

use serde_json::{Value, json};
use std::ffi::{CStr, CString, c_char};
fn dispatch(raw: &str) -> Result<Value> {
    let req: Value = serde_json::from_str(raw)?;
    let field = |k: &str| req[k].as_str().unwrap_or_default();
    let root = Path::new(field("root"));
    let group = req["group"].as_bool().unwrap_or(false);
    match field("op") {
        "pack" => {
            let path = root.join("language.tmp");
            let source = if req["download"] == true {
                None
            } else {
                Some(path.as_path())
            };
            return Ok(json!(packs::install(root, source, field("language"))?));
        }
        "install" => {
            translate::install(root)?;
            return Ok(json!("English to Spanish pack ready"));
        }
        "translate" => {
            return Ok(json!(translate::translate(
                &root.join("en_es.argosmodel"),
                field("text")
            )?));
        }
        _ => {}
    }
    if field("op") == "wav" {
        return Ok(json!(wav_at(
            if field("models").is_empty() {
                root
            } else {
                Path::new(field("models"))
            },
            &root.join("capture.wav"),
            field("language"),
            group
        )?));
    }
    if field("op") == "speech" {
        let path = root.join("capture.pcm");
        let len = fs::metadata(&path)?.len();
        ensure!(
            len > 0 && len <= 3_840_000 && len % 2 == 0,
            "Invalid PCM16 recording"
        );
        let data = fs::read(path)?;
        let samples = data
            .chunks_exact(2)
            .map(|s| i16::from_le_bytes([s[0], s[1]]) as f32 / 32768.)
            .collect::<Vec<_>>();
        return Ok(json!(transcribe_clip(
            root,
            &samples,
            field("language"),
            group
        )?));
    }
    ensure!(
        matches!(field("op"), "list" | "save" | "export" | "import" | "sync"),
        "Unknown operation"
    );
    if matches!(field("op"), "export" | "sync") {
        ensure!(
            field("pass") != field("secret"),
            "Use a separate transfer password"
        );
    }
    let mut v = Vault::unlock(root.join("field.sqlite"), field("pass"))?;
    let path = root.join("handoff.bundle");
    Ok(match field("op") {
        "sync" => {
            ensure!(req["confirmed"] == true, "Confirm sharing all notes");
            json!(v.sync(field("url"), field("token"), field("secret"))?)
        }
        "list" => json!(v.list()?),
        "save" => json!(v.save(serde_json::from_value(req["note"].clone())?)?),
        "export" => {
            v.export(&path, field("secret"))?;
            json!("Exported")
        }
        "import" => json!(v.import(&path, field("secret"))?),
        _ => anyhow::bail!("Unknown operation"),
    })
}
/// # Safety
/// Input must be a readable NUL-terminated UTF-8 string for this call.
/// Release the returned allocation once with field_free.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn field_call(input: *const c_char) -> *mut c_char {
    let reply = std::panic::catch_unwind(|| -> Result<Value> {
        ensure!(!input.is_null(), "Missing request");
        dispatch(unsafe { CStr::from_ptr(input) }.to_str()?)
    })
    .unwrap_or_else(|_| Err(anyhow!("Engine failure")));
    let value = match reply {
        Ok(v) => json!({"data":v}),
        Err(e) => json!({"error":e.to_string()}),
    };
    CString::new(value.to_string()).unwrap().into_raw()
}
/// # Safety
/// Pass a live pointer returned by field_call exactly once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn field_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        drop(unsafe { CString::from_raw(ptr) })
    }
}

#[cfg(test)]
mod merge_tests {
    use super::*;
    fn record(n: u8, concern: &str) -> Entry {
        Entry {
            id: format!("{n:048x}"),
            time: 1,
            note: Note {
                concern: concern.into(),
                reviewed: true,
                ..Note::default()
            },
        }
    }

    #[test]
    fn conflict_rolls_back_the_whole_exchange() -> Result<()> {
        let mut db = Vault::unlock(":memory:", "local test phrase")?;
        db.merge(vec![record(1, "پانی")])?;
        assert!(
            db.merge(vec![record(2, "ماء"), record(1, "water")])
                .is_err()
        );
        assert_eq!(db.list()?.len(), 1);
        assert_eq!(db.list()?[0].note.concern, "پانی");
        assert_eq!(db.merge(vec![record(1, "پانی"), record(2, "ماء")])?, 1);
        Ok(())
    }
}
