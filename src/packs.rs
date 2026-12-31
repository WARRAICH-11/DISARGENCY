//! Optional speech packs. Verify the compressed file before parsing it. A
//! network request is made only when a user selects an explicit download.
use anyhow::{Result, ensure};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Cursor, Read},
    path::Path,
};
pub fn install(root: &Path, source: Option<&Path>, language: &str) -> Result<String> {
    let (file, expected) = match language {
        "ar" => (
            "ar.tzf",
            "5fe1ead077de58c3ad899b9ca8f25bf64797872ca8f8a380d41a8ed927e8cbb4",
        ),
        "fr" | "de" => (
            "fr-de.tzf",
            "bad824503ae2250abab9004e36e863746e540209e01200a2294314e185a6b226",
        ),
        _ => anyhow::bail!("Select Arabic, French or German"),
    };
    let bytes = match source {
        Some(path) => {
            ensure!(fs::metadata(path)?.len() < 48_000_000, "Pack too large");
            fs::read(path)?
        }
        None => {
            let url = format!(
                "https://raw.githubusercontent.com/dkaraush/tinyasr/c2e03f26442ab2e4b9e14c3919a85eede2f86d84/models/{file}.gz"
            );
            let mut r = super::sync::client(240).get(&url).call().map_err(|_| {
                anyhow::anyhow!("Download failed. Try importing the verified .tzf.gz file instead.")
            })?;
            ensure!(
                r.status().as_u16() == 200,
                "Download unavailable. Use offline import."
            );
            r.body_mut().with_config().limit(48_000_000).read_to_vec()?
        }
    };
    ensure!(
        format!("{:x}", Sha256::digest(&bytes)) == expected,
        "Wrong language pack or damaged download"
    );
    let mut decoder = flate2::read::GzDecoder::new(Cursor::new(bytes));
    let mut data = Vec::new();
    decoder.read_to_end(&mut data)?;
    fs::create_dir_all(root)?;
    let tmp = root.join(format!("{file}.tmp"));
    fs::write(&tmp, data)?;
    fs::rename(tmp, root.join(file))?;
    Ok(format!("{file} installed. Ready offline."))
}
