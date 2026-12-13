//! Suzaku extension. Share the normal fontdue compiler and rasterizer with
//! callers that need one character at a time from a large font collection.
use super::*;

pub(super) fn compile_glyph(face: &Face<'_>, index: u16, scale: f32) -> FontResult<Glyph> {
    let glyph_count = face.number_of_glyphs();
    let units_per_em = face.units_per_em() as f32;
    if index >= glyph_count {
        return Err("Attempted to map a codepoint out of bounds.");
    }

    let mut glyph = Glyph::default();
    let glyph_id = GlyphId(index);
    if let Some(advance_width) = face.glyph_hor_advance(glyph_id) {
        glyph.advance_width = advance_width as f32;
    }
    if let Some(advance_height) = face.glyph_ver_advance(glyph_id) {
        glyph.advance_height = advance_height as f32;
    }

    let mut geometry = Geometry::new(scale, units_per_em);
    face.outline_glyph(glyph_id, &mut geometry);
    geometry.finalize(&mut glyph);
    Ok(glyph)
}

pub(super) fn rasterize_glyph(glyph: &Glyph, scale: f32) -> (Metrics, Vec<u8>) {
    let (metrics, offset_x, offset_y) = Font::metrics_raw(scale, glyph, 0.0);
    let mut canvas = Raster::new(metrics.width, metrics.height);
    canvas.draw(glyph, scale, scale, offset_x, offset_y);
    (metrics, canvas.get_bitmap())
}

/// A single character's reusable geometry, independent of the source bytes.
pub struct PreparedGlyph {
    glyph: Glyph,
    units_per_em: f32,
    lines: LineMetrics,
}

impl PreparedGlyph {
    /// Check the collection index and read the name without building outlines.
    pub fn face_name(data: &[u8], index: u32) -> FontResult<Option<String>> {
        let face = Face::parse(data, index).map_err(convert_error)?;
        Ok(convert_name(&face))
    }

    /// Uses the same last nonzero cmap mapping as Font::from_bytes. There is no
    /// layout or substitution step when rasterizing an individual character.
    pub fn from_char(data: &[u8], index: u32, scale: f32, ch: char) -> FontResult<Option<Self>> {
        let face = Face::parse(data, index).map_err(convert_error)?;
        let mut mapped = None;
        if let Some(cmap) = face.tables().cmap {
            for table in cmap.subtables {
                if let Some(GlyphId(id)) = table.glyph_index(ch as u32) {
                    if id != 0 {
                        mapped = Some(id);
                    }
                }
            }
        }
        let Some(id) = mapped else { return Ok(None) };
        Ok(Some(Self {
            glyph: compile_glyph(&face, id, scale)?,
            units_per_em: face.units_per_em() as f32,
            lines: LineMetrics::new(face.ascender(), face.descender(), face.line_gap()),
        }))
    }

    pub fn horizontal_line_metrics(&self, px: f32) -> LineMetrics {
        self.lines.scale(px / self.units_per_em)
    }

    pub fn metrics(&self, px: f32) -> Metrics {
        Font::metrics_raw(px / self.units_per_em, &self.glyph, 0.0).0
    }

    pub fn rasterize(&self, px: f32) -> (Metrics, Vec<u8>) {
        if px <= 0.0 {
            return (Metrics::default(), Vec::new());
        }
        rasterize_glyph(&self.glyph, px / self.units_per_em)
    }
}
