//! Restricted reader and greedy decoder for the pinned Argos English → Spanish
//! OpenNMT TransformerSpec revision 3. Only a byte-for-byte known pack is read.
use anyhow::{Context, Result, ensure};
use sentencepiece_rs::SentencePieceProcessor;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs::File,
    io::{Read, Seek},
    path::Path,
};

const SHA: &str = "d698d0ef87ad70d5d184b7fa6965905bf4368f09a2bb9ffb165a79bac96af0c4";
const D: usize = 512;
type Row = Vec<f32>;

fn check(f: &mut File) -> Result<()> {
    ensure!(f.metadata()?.len() < 100_000_000, "Pack too large");
    let mut hash = Sha256::new();
    std::io::copy(f, &mut hash)?;
    ensure!(
        format!("{:x}", hash.finalize()) == SHA,
        "Expected the original English to Spanish v1.0 Argos pack"
    );
    f.rewind()?;
    Ok(())
}
pub fn install(root: &Path) -> Result<()> {
    let source = root.join("language.tmp");
    check(&mut File::open(&source)?)?;
    std::fs::rename(&source, root.join("en_es.argosmodel"))?;
    Ok(())
}

struct Net {
    weights: HashMap<String, Vec<u8>>,
    params: HashMap<String, Row>,
}
fn number(r: &mut impl Read, n: usize) -> Result<usize> {
    let mut b = [0; 4];
    r.read_exact(&mut b[..n])?;
    Ok(u32::from_le_bytes(b) as usize)
}
impl Net {
    fn load(mut r: impl Read) -> Result<Self> {
        let mut weights = HashMap::new();
        let mut params = HashMap::new();
        let mut header = [0; 26];
        r.read_exact(&mut header)?;
        for _ in 0..number(&mut r, 4)? {
            let mut name = vec![0; number(&mut r, 2)?];
            r.read_exact(&mut name)?;
            name.pop();
            let name = String::from_utf8(name)?;
            for _ in 0..number(&mut r, 1)? {
                number(&mut r, 4)?;
            }
            let kind = number(&mut r, 1)?;
            let mut bytes = vec![0; number(&mut r, 4)?];
            r.read_exact(&mut bytes)?;
            if kind == 0 {
                params.insert(
                    name,
                    bytes
                        .chunks_exact(4)
                        .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
                        .collect(),
                );
            } else {
                weights.insert(name, bytes);
            }
        }
        Ok(Self { weights, params })
    }
    fn norm(&self, x: &[f32], scope: &str) -> Row {
        let a = &self.params[&format!("{scope}/layer_norm/gamma")];
        let b = &self.params[&format!("{scope}/layer_norm/beta")];
        let m = x.iter().sum::<f32>() / D as f32;
        let v = x.iter().map(|z| (z - m).powi(2)).sum::<f32>() / D as f32;
        (0..D)
            .map(|i| (x[i] - m) * a[i] / (v + 1e-6).sqrt() + b[i])
            .collect()
    }
    fn linear(&self, x: &[f32], scope: &str) -> Row {
        let w = &self.weights[&format!("{scope}/weight")];
        let scales = &self.params[&format!("{scope}/weight_scale")];
        let bias = &self.params[&format!("{scope}/bias")];
        let scale = x.iter().fold(1e-9f32, |m, z| m.max(z.abs())) / 127.;
        let q: Vec<i8> = x.iter().map(|v| (v / scale).round() as i8).collect();
        w.chunks_exact(q.len())
            .enumerate()
            .map(|(i, r)| {
                let sum: i32 = r
                    .iter()
                    .zip(&q)
                    .map(|(&a, &b)| (a as i8 as i32) * (b as i32))
                    .sum();
                sum as f32 * scale / scales[i] + bias[i]
            })
            .collect()
    }
    fn embedding(&self, side: &str, id: usize, t: usize) -> Row {
        let w = &self.weights[&format!("{side}/embeddings/weight")];
        let scale = (D as f32).sqrt() / self.params[&format!("{side}/embeddings/weight_scale")][id];
        (0..D)
            .map(|i| {
                let theta = (t + 1) as f32 * 10000f32.powf(-((i % 256) as f32) / 255.);
                (w[id * D + i] as i8 as f32) * scale
                    + if i < 256 { theta.sin() } else { theta.cos() }
            })
            .collect()
    }
    fn feed(&self, x: &mut Row, layer: &str) {
        let name = format!("{layer}/ffn");
        let mut h = self.linear(&self.norm(x, &name), &format!("{name}/linear_0"));
        for z in &mut h {
            *z = z.max(0.);
        }
        residual(x, self.linear(&h, &format!("{name}/linear_1")));
    }
    fn encode(&self, tokens: &[usize]) -> Vec<Row> {
        let mut x: Vec<_> = tokens
            .iter()
            .enumerate()
            .map(|(i, &t)| self.embedding("encoder", t, i))
            .collect();
        for l in 0..6 {
            let scope = format!("encoder/layer_{l}");
            let a = format!("{scope}/self_attention");
            let qkv: Vec<_> = x
                .iter()
                .map(|r| self.linear(&self.norm(r, &a), &format!("{a}/linear_0")))
                .collect();
            for (r, q) in x.iter_mut().zip(&qkv) {
                residual(r, self.linear(&attend(q, &qkv), &format!("{a}/linear_1")));
                self.feed(r, &scope);
            }
        }
        x.iter().map(|r| self.norm(r, "encoder")).collect()
    }
    fn generate(&self, input: &[usize]) -> Result<Vec<usize>> {
        let memory = self.encode(input);
        let kv: Vec<Vec<_>> = (0..6)
            .map(|l| {
                memory
                    .iter()
                    .map(|r| self.linear(r, &format!("decoder/layer_{l}/attention/linear_1")))
                    .collect()
            })
            .collect();
        let mut past = [const { Vec::new() }; 6];
        let mut out = vec![];
        let mut token = 1;
        for t in 0..(input.len() * 3 + 12).min(96) {
            let mut x = self.embedding("decoder", token, t);
            for l in 0..6 {
                let scope = format!("decoder/layer_{l}");
                let a = format!("{scope}/self_attention");
                past[l].push(self.linear(&self.norm(&x, &a), &format!("{a}/linear_0")));
                let h = attend(&past[l][t], &past[l]);
                residual(&mut x, self.linear(&h, &format!("{a}/linear_1")));
                let a = format!("{scope}/attention");
                let q = self.linear(&self.norm(&x, &a), &format!("{a}/linear_0"));
                residual(
                    &mut x,
                    self.linear(&attend(&q, &kv[l]), &format!("{a}/linear_2")),
                );
                self.feed(&mut x, &scope);
            }
            let scores = self.linear(&self.norm(&x, "decoder"), "decoder/projection");
            token = scores
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.total_cmp(b.1))
                .unwrap()
                .0;
            if token == 2 {
                return Ok(out);
            }
            out.push(token);
        }
        anyhow::bail!("Incomplete translation. Try a shorter phrase")
    }
}

fn residual(x: &mut [f32], delta: Row) {
    for (p, z) in x.iter_mut().zip(delta) {
        *p += z;
    }
}
// Eight heads. A fused QKV row and a cross-attention KV row both end in K,V.
fn attend(q: &[f32], memory: &[Row]) -> Row {
    let mut out = vec![0.; D];
    for h in (0..D).step_by(64) {
        let mut scores: Row = memory
            .iter()
            .map(|r| {
                let k = r.len() - 2 * D + h;
                q[h..h + 64]
                    .iter()
                    .zip(&r[k..k + 64])
                    .map(|(a, b)| a * b)
                    .sum::<f32>()
                    / 8.
            })
            .collect();
        let peak = scores.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        for z in &mut scores {
            *z = (*z - peak).exp();
        }
        let total = scores.iter().sum::<f32>();
        for (r, p) in memory.iter().zip(scores) {
            let v = r.len() - D + h;
            for j in 0..64 {
                out[h + j] += r[v + j] * p / total;
            }
        }
    }
    out
}

pub fn translate(path: &Path, text: &str) -> Result<String> {
    ensure!(
        !text.trim().is_empty() && text.len() <= 600,
        "Enter a short English phrase"
    );
    let mut f = File::open(path).context("Install the English to Spanish language pack first")?;
    check(&mut f)?;
    let mut zip = zip::ZipArchive::new(f)?;
    let mut sp = Vec::new();
    zip.by_name("en_es/sentencepiece.model")?
        .read_to_end(&mut sp)?;
    let tokenizer = SentencePieceProcessor::from_serialized_model(&sp)?;
    let mut vocab = String::new();
    zip.by_name("en_es/model/shared_vocabulary.txt")?
        .read_to_string(&mut vocab)?;
    let mut words: Vec<_> = vocab.lines().collect();
    words.push("<unk>");
    let mut ids = Vec::new();
    for piece in tokenizer.encode(text.trim())? {
        ids.push(
            words
                .iter()
                .position(|&word| word == piece)
                .context("Unsupported token. Check spelling or split the phrase")?,
        );
    }
    ensure!(
        !ids.is_empty() && ids.len() <= 48,
        "Use up to 48 word pieces"
    );
    ids.push(2);
    let model = Net::load(zip.by_name("en_es/model/model.bin")?)?;
    let tokens = model.generate(&ids)?;
    ensure!(!tokens.is_empty(), "No translation. Ask an interpreter");
    ensure!(
        tokens.iter().all(|i| *i < words.len()),
        "Unknown translation token"
    );
    let pieces: Vec<_> = tokens.iter().map(|&n| words[n]).collect();
    Ok(tokenizer.decode(&pieces)?)
}
