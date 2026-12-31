//! Optional, anonymous acoustic grouping within one clip. A crude estimate,
//! never a person identifier. Discard features when transcription ends.
#[derive(Default)]
pub struct Groups(Vec<[f32; 9]>);

fn signature(pcm: &[f32]) -> Option<[f32; 9]> {
    let mut pitches = Vec::new();
    let mut shape = [0.; 9];
    for frame in pcm.chunks_exact(640) {
        let x: Vec<f32> = frame.chunks_exact(2).map(|s| (s[0] + s[1]) * 0.5).collect();
        let energy = x.iter().map(|v| v * v).sum::<f32>();
        if energy < 0.005 {
            continue;
        }
        let corr = |d: usize| x[d..].iter().zip(&x).map(|(a, b)| a * b).sum::<f32>() / energy;
        let mut best = (0, 0.4);
        for d in 22..115 {
            let c = corr(d);
            if c > best.1 && c > corr(d - 1) && c >= corr(d + 1) {
                best = (d, c)
            }
        }
        if best.0 == 0 {
            continue;
        }
        pitches.push(8000. / best.0 as f32);
        for (k, d) in [1, 2, 3, 4, 6, 8, 10, 12].into_iter().enumerate() {
            shape[k + 1] += corr(d);
        }
    }
    if pitches.len() < 10 {
        return None;
    }
    pitches.sort_by(f32::total_cmp);
    shape[0] = pitches[pitches.len() / 2].ln();
    for v in &mut shape[1..] {
        *v /= pitches.len() as f32;
    }
    Some(shape)
}
impl Groups {
    pub fn label(&mut self, pcm: &[f32]) -> String {
        let Some(x) = signature(pcm) else {
            return "Voice ?".into();
        };
        let closest = self
            .0
            .iter()
            .enumerate()
            .map(|(i, y)| {
                let d = x
                    .iter()
                    .zip(y)
                    .map(|(a, b)| (a - b).powi(2))
                    .sum::<f32>()
                    .sqrt();
                (i, d)
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let id = match closest {
            Some((i, d)) if d < 0.29 => i + 1,
            Some((_, d)) if d < 0.38 || self.0.len() >= 6 => return "Voice ?".into(),
            _ => {
                self.0.push(x);
                self.0.len()
            }
        };
        format!("Voice {id}?")
    }
}
