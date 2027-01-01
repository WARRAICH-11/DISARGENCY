//! Preserve normal recordings and raise low-gain microphone input before VAD.
use std::borrow::Cow;
pub(crate) fn level(pcm: &[f32]) -> Cow<'_, [f32]> {
    let peak = pcm.iter().map(|x| x.abs()).fold(0.0_f32, f32::max);
    if !(0.0002..0.12).contains(&peak) {
        return Cow::Borrowed(pcm);
    }
    let gain = (0.35 / peak).min(40.);
    Cow::Owned(pcm.iter().map(|x| x * gain).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gain_is_bounded_and_preserves_polarity() {
        assert_eq!(
            level(&[0., -0.001, 0.002]).as_ref(),
            &[0., -0.040000003, 0.080000006]
        );
        assert!(matches!(level(&[0.; 100]), Cow::Borrowed(_)));
        assert!(matches!(level(&[-0.98, 0.02]), Cow::Borrowed(_)));
        assert!((level(&[-0.1])[0] + 0.35).abs() < 1e-5);
    }
}
