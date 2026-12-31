//! Keep the stored string in Unicode logical order. Shape an independent
//! right-to-left reading view, including mixed Latin timestamps and numbers.
use cosmic_text::{Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, SwashCache, fontdb};
use eframe::egui;
pub fn needs_shaping(s: &str) -> bool {
    s.chars().any(|c| matches!(c, '\u{0600}'..='\u{08ff}'))
}
#[derive(Default)]
pub struct Layout {
    fonts: Option<FontSystem>,
    swash: Option<SwashCache>,
    images: std::collections::HashMap<u64, egui::TextureHandle>,
}
impl Layout {
    pub fn show(&mut self, ui: &mut egui::Ui, s: &str) {
        use std::hash::{Hash, Hasher};
        let width = ui.available_width().clamp(80., 700.) as usize * 2;
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (width, s).hash(&mut h);
        if self.images.len() > 16 {
            self.images.clear();
        }
        let texture = self.images.entry(h.finish()).or_insert_with(|| {
            let sys = self.fonts.get_or_insert_with(|| {
                let mut db = fontdb::Database::new();
                db.load_font_data(include_bytes!("../assets/NotoNaskhArabic-Regular.ttf").to_vec());
                db.load_font_data(include_bytes!("../assets/NotoSans-Regular.ttf").to_vec());
                db.set_sans_serif_family("Noto Sans");
                FontSystem::new_with_locale_and_db("en-US".into(), db)
            });
            let mut buf = Buffer::new(sys, Metrics::new(43., 76.));
            buf.set_size(sys, Some(width as f32), Some(1920.));
            buf.set_text(
                sys,
                s,
                &Attrs::new().family(Family::SansSerif),
                Shaping::Advanced,
            );
            buf.shape_until_scroll(sys, false);
            let height = ((buf.layout_runs().count() + 1) * 76).min(1920);
            let mut im = egui::ColorImage::new([width, height], egui::Color32::TRANSPARENT);
            buf.draw(
                sys,
                self.swash.get_or_insert_with(SwashCache::new),
                Color::rgb(17, 44, 57),
                |x, y, _, _, c| {
                    let (x, y) = (x as usize, y as usize);
                    if x < width && y < height {
                        im[(x, y)] =
                            egui::Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), c.a());
                    }
                },
            );
            ui.ctx().load_texture("reading", im, Default::default())
        });
        ui.image((texture.id(), texture.size_vec2() / 2.));
    }
}
