//! Bounded, on-demand Unicode glyph atlas. Only visible characters are rasterized.
use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, Weak};

use suzaku_map::ime::gpu::{FontFaceChoice, TextSmoothing};
use suzaku_map::languages::BuiltinLanguage;
use suzaku_map::platform::gpu_host::preferred_font_paths;

const MISSING: char = '\u{fffd}';
const MAX_FONT_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct FontSource {
    path: PathBuf,
    index: u32,
}

struct LoadedFont {
    bytes: Arc<Vec<u8>>,
    label: Arc<str>,
}

struct ResolvedGlyph {
    outline: fontdue::PreparedGlyph,
    label: Arc<str>,
}

fn font_bytes(path: &std::path::Path) -> Option<Arc<Vec<u8>>> {
    // A TTC can serve several locale faces and windows. Only live resolvers
    // keep its contents alive. A settings preview must not pin it forever.
    static FILES: OnceLock<Mutex<HashMap<PathBuf, Weak<Vec<u8>>>>> = OnceLock::new();
    let mut files = FILES
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if let Some(bytes) = files.get(path).and_then(Weak::upgrade) {
        return Some(bytes);
    }
    if std::fs::metadata(path).ok()?.len() > MAX_FONT_BYTES {
        return None;
    }
    let bytes = Arc::new(std::fs::read(path).ok()?);
    files.retain(|_, file| file.strong_count() > 0);
    files.insert(path.into(), Arc::downgrade(&bytes));
    Some(bytes)
}

fn load_font(source: &FontSource) -> Option<LoadedFont> {
    let bytes = font_bytes(&source.path)?;
    let name = std::panic::catch_unwind(|| fontdue::PreparedGlyph::face_name(&bytes, source.index))
        .ok()?
        .ok()?;
    let label = name
        .as_deref()
        .unwrap_or("System font")
        .chars()
        .filter(|ch| !ch.is_control())
        .take(80)
        .collect::<String>()
        .into();
    Some(LoadedFont { bytes, label })
}

impl LoadedFont {
    fn resolve(
        &self,
        index: u32,
        ch: char,
        pixels: f32,
    ) -> Option<(fontdue::Metrics, ResolvedGlyph)> {
        // Probe only this outline. A broken face or bitmap-only glyph can
        // still fall through to the next source without losing other letters.
        let (metrics, outline) = std::panic::catch_unwind(|| {
            let outline =
                fontdue::PreparedGlyph::from_char(&self.bytes, index, 96.0, ch).ok()??;
            let metrics = outline.metrics(pixels);
            if metrics.width > 512 || metrics.height > 512 {
                return None;
            }
            let (_, coverage) = outline.rasterize(pixels);
            coverage
                .iter()
                .any(|&a| a != 0)
                .then_some((metrics, outline))
        })
        .ok()??;
        Some((
            metrics,
            ResolvedGlyph {
                outline,
                label: self.label.clone(),
            },
        ))
    }
}

#[cfg(target_os = "linux")]
fn fontconfig_source(japanese: bool) -> Option<FontSource> {
    static MATCHES: [Mutex<Option<FontSource>>; 2] = [const { Mutex::new(None) }; 2];
    cached_match(&MATCHES, japanese, probe_fontconfig)
}

#[cfg(target_os = "linux")]
fn cached_match(
    matches: &[Mutex<Option<FontSource>>; 2],
    japanese: bool,
    probe: impl FnOnce(bool) -> Option<FontSource>,
) -> Option<FontSource> {
    // Keep the collection index with the path. SC and JP can share a TTC.
    // Only successful matches live as long as the loaded font cache.
    let mut slot = matches[usize::from(japanese)]
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if slot.is_none() {
        *slot = probe(japanese);
    }
    slot.clone()
}

#[cfg(target_os = "linux")]
fn probe_fontconfig(japanese: bool) -> Option<FontSource> {
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};
    // Fixed arguments, no typed input, and bounded startup work. No shell or per-frame lookup.
    let mut child = Command::new("fc-match")
        .args([
            "-f",
            "%{file}\n%{index}\n",
            if japanese {
                "sans-serif:lang=ja"
            } else {
                "sans-serif:lang=zh-cn"
            },
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let deadline = Instant::now() + Duration::from_millis(400);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(5)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    let output = child.wait_with_output().ok()?;
    if !output.status.success() || output.stdout.len() > 8192 {
        return None;
    }
    let output = String::from_utf8(output.stdout).ok()?;
    let mut lines = output.lines();
    let path = PathBuf::from(lines.next()?);
    if !path.is_absolute() {
        return None;
    }
    Some(FontSource {
        path,
        index: lines.next()?.parse::<u32>().ok()? & 0xffff,
    })
}

fn sources_for(face: FontFaceChoice, japanese: bool) -> Vec<FontSource> {
    let mut sources = Vec::new();
    let preferred = preferred_font_paths(face);
    // Preserve the chosen UI face, then consult the locale-specific system fallback.
    if let Some((path, _)) = preferred.first() {
        sources.push(FontSource {
            path: path.into(),
            index: 0,
        });
    }
    #[cfg(target_os = "linux")]
    if let Some(source) = fontconfig_source(japanese) {
        if let Some(primary) = sources.first_mut()
            && primary.path == source.path
        {
            // A manually selected CJK collection must honor the same SC/JP face as Auto.
            primary.index = source.index;
        }
        sources.push(source);
    }

    let fallback_paths = match std::env::consts::OS {
        "linux" => vec![
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ],
        "macos" => vec![
            "/System/Library/Fonts/PingFang.ttc",
            "/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc",
            "/System/Library/Fonts/Hiragino Sans GB.ttc",
            "/Library/Fonts/Arial Unicode.ttf",
            "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
        ],
        "windows" if japanese => vec![
            "C:\\Windows\\Fonts\\YuGothM.ttc",
            "C:\\Windows\\Fonts\\meiryo.ttc",
            "C:\\Windows\\Fonts\\msyh.ttc",
            "C:\\Windows\\Fonts\\arialuni.ttf",
        ],
        "windows" => vec![
            "C:\\Windows\\Fonts\\msyh.ttc",
            "C:\\Windows\\Fonts\\YuGothM.ttc",
            "C:\\Windows\\Fonts\\meiryo.ttc",
            "C:\\Windows\\Fonts\\arialuni.ttf",
        ],
        "android" => vec![
            "/system/fonts/NotoSansCJK-Regular.ttc",
            "/system/fonts/NotoSans-Regular.ttf",
            "/system/fonts/Roboto-Regular.ttf",
        ],
        _ => vec![],
    };
    sources.extend(fallback_paths.into_iter().map(|path| FontSource {
        path: path.into(),
        index: 0,
    }));
    sources.extend(preferred.into_iter().skip(1).map(|(path, _)| FontSource {
        path: path.into(),
        index: 0,
    }));
    sources.extend(
        preferred_font_paths(FontFaceChoice::Auto)
            .into_iter()
            .map(|(path, _)| FontSource {
                path: path.into(),
                index: 0,
            }),
    );
    let mut unique = Vec::new();
    for source in sources {
        // Windows need not be installed on C:. Only fixed system font paths are relocated.
        #[cfg(target_os = "windows")]
        let source = {
            let mut source = source;
            if let Some(root) = std::env::var_os("WINDIR") {
                if let Some(name) = source
                    .path
                    .to_str()
                    .and_then(|path| path.strip_prefix("C:\\Windows\\Fonts\\"))
                {
                    source.path = PathBuf::from(root).join("Fonts").join(name);
                }
            }
            source
        };
        if !unique.contains(&source) {
            unique.push(source);
        }
    }
    unique
}

struct FontResolver {
    sources: Vec<FontSource>,
    loaded: HashMap<usize, Option<LoadedFont>>,
    deferred: Option<(FontFaceChoice, bool)>,
}

impl FontResolver {
    fn new(face: FontFaceChoice, japanese: bool) -> Self {
        // The first Linux TTF is independent of locale. A collection still
        // needs its SC/JP index before the first glyph is resolved.
        #[cfg(target_os = "linux")]
        if let Some(&(path, _)) = preferred_font_paths(face).first()
            && path.ends_with(".ttf")
        {
            return Self {
                sources: vec![FontSource {
                    path: path.into(),
                    index: 0,
                }],
                loaded: HashMap::new(),
                deferred: Some((face, japanese)),
            };
        }
        Self {
            sources: sources_for(face, japanese),
            loaded: HashMap::new(),
            deferred: None,
        }
    }

    fn resolve(&mut self, ch: char, pixels: f32) -> Option<(fontdue::Metrics, ResolvedGlyph)> {
        let mut start = 0;
        loop {
            for (index, source) in self.sources.iter().enumerate().skip(start) {
                if let Some(font) = self
                    .loaded
                    .entry(index)
                    .or_insert_with(|| load_font(source))
                    && let Some(glyph) = font.resolve(source.index, ch, pixels)
                {
                    return Some(glyph);
                }
            }
            let (face, japanese) = self.deferred.take()?;
            start = self.sources.len();
            let sources = sources_for(face, japanese);
            debug_assert!(sources.starts_with(&self.sources));
            self.sources = sources;
        }
    }
}

#[path = "font_raster.rs"]
mod raster;
use raster::{CachedGlyph, GlyphFont, MAX_GLYPHS, RasterKey, RasterPage};
use suzaku_map::ime::gpu::AtlasGlyph;

pub(crate) struct FontAtlas {
    pub(crate) bind_group: wgpu::BindGroup,
    pub(crate) uses_runtime_font: bool,
    pub(crate) font_label: String,
    texture: wgpu::Texture,
    page: RasterPage,
    resolver: FontResolver,
    fonts: HashMap<char, GlyphFont>,
    uv_map: HashMap<RasterKey, CachedGlyph>,
    pub(super) layout_metrics: suzaku_map::ime::gpu::FontLayoutMetrics,
    pub(super) layout_revision: u64,
    missing: BTreeSet<char>,
    visible_missing: usize,
    face: FontFaceChoice,
    smoothing: TextSmoothing,
    japanese: bool,
    // Only retain the last over-capacity request, bounded by the scene limit.
    overflow: Option<BTreeSet<RasterKey>>,
    #[cfg(test)]
    uploads: usize,
    #[cfg(test)]
    visible_set_builds: usize,
}

impl FontAtlas {
    pub(super) fn configure(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
        face: FontFaceChoice,
        smoothing: TextSmoothing,
    ) {
        if self.smoothing != smoothing {
            self.bind_group = bind_font_texture(device, layout, &self.texture, smoothing);
            self.smoothing = smoothing;
        }
        if self.face != face {
            self.face = face;
            self.resolver = FontResolver::new(face, self.japanese);
            self.clear(queue);
        }
    }

    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn uses_japanese_face(&self) -> bool {
        self.japanese
    }

    pub(super) fn status_label(&self) -> String {
        if self.visible_missing == 0 {
            self.font_label.clone()
        } else {
            format!(
                "{} · {} glyphs unavailable (check installed fonts)",
                self.font_label, self.visible_missing
            )
        }
    }

    pub(super) fn quad_for(&self, glyph: &AtlasGlyph) -> ([f32; 4], [f32; 4]) {
        let Some(key) = RasterKey::for_glyph(glyph) else {
            return ([0.0; 4], [0.0; 4]);
        };
        self.uv_map
            .get(&key)
            .or_else(|| self.uv_map.get(&Self::fallback_key()))
            .map_or(([0.0; 4], [0.0; 4]), |cached| cached.quad(glyph))
    }

    fn fallback_key() -> RasterKey {
        RasterKey {
            ch: MISSING,
            height: 18,
        }
    }

    pub(super) fn ensure_glyphs<'a>(
        &mut self,
        queue: &wgpu::Queue,
        language: &str,
        glyphs: impl IntoIterator<Item = &'a AtlasGlyph, IntoIter: Clone>,
    ) {
        let japanese = BuiltinLanguage::resolve(language) == Some(BuiltinLanguage::Japanese);
        // Keep the outgoing font bytes through this pass only. A TTC can
        // provide both SC and JP, but its two faces need distinct outlines.
        let _previous_resolver;
        if self.japanese != japanese {
            self.japanese = japanese;
            if let Some((_, locale)) = self.resolver.deferred.as_mut() {
                // Only the locale-independent primary has been used so far.
                *locale = japanese;
            } else {
                _previous_resolver =
                    std::mem::replace(&mut self.resolver, FontResolver::new(self.face, japanese));
                self.clear(queue);
            }
        }
        let keys = glyphs
            .into_iter()
            .take(16_384)
            .filter_map(RasterKey::for_glyph);
        // A frame of cached rasters has no work to sort, evict or upload.
        // Cached placeholders need the exact count only while visible. Keep the
        // ordinary path free of per-glyph missing checks and retry overflow below.
        let cached = if self.overflow.is_some() {
            false
        } else if self.missing.is_empty() {
            self.all_cached(keys.clone(), |_| true)
        } else {
            self.all_cached(keys.clone(), |ch| !self.missing.contains(&ch))
        };
        if cached {
            self.visible_missing = 0;
            return;
        }
        #[cfg(test)]
        {
            self.visible_set_builds += 1;
        }
        let visible: BTreeSet<_> = keys.collect();
        // A fresh page already failed to hold this exact scene. Keep its
        // fallback quads and diagnostics stable across layout passes.
        if self.overflow.as_ref() == Some(&visible) {
            return;
        }
        self.overflow = None;
        let characters: BTreeSet<_> = visible.iter().map(|key| key.ch).collect();
        let unseen = characters
            .iter()
            .filter(|ch| !self.fonts.contains_key(ch))
            .count();
        if self.fonts.len() + unseen > MAX_GLYPHS {
            self.clear(queue);
        }
        for &ch in characters
            .iter()
            .filter(|&&ch| ch != MISSING)
            .take(MAX_GLYPHS - 1)
        {
            self.ensure_font(ch);
        }
        let fresh = self.uv_map.len() == 1; // Only the fallback tile.
        let mut complete = self.populate(queue, &visible);
        if !complete && !fresh {
            // Evict only bitmap placement. Stable font advances must not trigger a
            // relayout cycle whenever a new size fills the raster page.
            self.clear_rasters(queue);
            complete = self.populate(queue, &visible);
        }
        let mut unavailable: BTreeSet<_> =
            self.missing.intersection(&characters).copied().collect();
        if !complete {
            unavailable.extend(
                visible
                    .iter()
                    .filter(|key| !self.uv_map.contains_key(key))
                    .map(|key| key.ch),
            );
            self.overflow = Some(visible);
        }
        self.visible_missing = unavailable.len();
    }

    fn all_cached(
        &self,
        mut keys: impl Iterator<Item = RasterKey>,
        available: impl Fn(char) -> bool,
    ) -> bool {
        // Repeated letters in labels and candidate rows need only one lookup.
        // A collision simply checks the full key again. Keep no text between frames.
        let mut checked = [None; 128];
        keys.all(|key| {
            let slot = &mut checked[key.ch as usize % checked.len()];
            if *slot == Some(key) {
                return true;
            }
            if !available(key.ch) || !self.uv_map.contains_key(&key) {
                return false;
            }
            *slot = Some(key);
            true
        })
    }

    fn ensure_font(&mut self, ch: char) {
        if self.fonts.contains_key(&ch) {
            return;
        }
        let glyph = GlyphFont::resolve(&mut self.resolver, ch);
        if glyph.missing && ch != MISSING {
            self.missing.insert(ch);
        }
        if let Some(font) = &glyph.font {
            Arc::make_mut(&mut self.layout_metrics).insert(ch, glyph.width_ratio * 7.0);
            self.layout_revision = self.layout_revision.wrapping_add(1);
            self.uses_runtime_font = true;
            if !self.font_label.contains(font.label.as_ref()) {
                if self.font_label == "Builtin bitmap" {
                    self.font_label = font.label.to_string();
                } else {
                    self.font_label.push_str(&format!(" + {}", font.label));
                }
            }
        }
        self.fonts.insert(ch, glyph);
    }

    fn clear(&mut self, queue: &wgpu::Queue) {
        self.overflow = None;
        self.visible_missing = 0;
        self.fonts.clear();
        Arc::make_mut(&mut self.layout_metrics).clear();
        self.layout_revision = self.layout_revision.wrapping_add(1);
        self.missing.clear();
        self.font_label = "Builtin bitmap".into();
        self.uses_runtime_font = false;
        self.ensure_font(MISSING);
        self.clear_rasters(queue);
    }

    fn clear_rasters(&mut self, queue: &wgpu::Queue) {
        self.uv_map.clear();
        self.page = RasterPage::new(self.page.dimension);
        self.insert(queue, Self::fallback_key());
    }

    fn populate(&mut self, queue: &wgpu::Queue, visible: &BTreeSet<RasterKey>) -> bool {
        let mut complete = true;
        for &key in visible {
            if !self.uv_map.contains_key(&key) && !self.insert(queue, key) {
                // Height-first packing can visit an over-limit character before
                // an admitted one. Do not discard all remaining sizes in that case.
                if !self.fonts.contains_key(&key.ch) {
                    complete = false;
                    continue;
                }
                return false;
            }
        }
        complete
    }

    fn insert(&mut self, queue: &wgpu::Queue, key: RasterKey) -> bool {
        if self.uv_map.len() >= MAX_GLYPHS {
            return false;
        }
        let Some(font) = self.fonts.get(&key.ch) else {
            return false;
        };
        let glyph = font.rasterize(key);
        let Some([x, y]) = self.page.allocate(glyph.width, glyph.height) else {
            return false;
        };
        let width = glyph.width + 2;
        let height = glyph.height + 2;
        let mut padded = vec![0; (width * height) as usize];
        for row in 0..glyph.height as usize {
            let start = (row + 1) * width as usize + 1;
            padded[start..start + glyph.width as usize].copy_from_slice(
                &glyph.bytes[row * glyph.width as usize..(row + 1) * glyph.width as usize],
            );
        }
        #[cfg(test)]
        {
            self.uploads += 1;
        }
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d { x, y, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            &padded,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        let dimension = self.page.dimension as f32;
        self.uv_map.insert(
            key,
            CachedGlyph {
                uv: [
                    (x + 1) as f32 / dimension,
                    (y + 1) as f32 / dimension,
                    (x + 1 + glyph.width) as f32 / dimension,
                    (y + 1 + glyph.height) as f32 / dimension,
                ],
                size: [glyph.width, glyph.height],
                offset: glyph.offset,
            },
        );
        true
    }
}

#[cfg(test)]
#[path = "font_atlas_visual_tests.rs"]
mod visual_tests;

pub(crate) fn create_font_atlas(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    layout: &wgpu::BindGroupLayout,
    face: FontFaceChoice,
    smoothing: TextSmoothing,
    language: &str,
) -> FontAtlas {
    // Use each scene glyph's physical height, not a guessed window zoom/DPI factor.
    let page = RasterPage::new(device.limits().max_texture_dimension_2d);
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("suzaku-native-size-glyph-cache"),
        size: wgpu::Extent3d {
            width: page.dimension,
            height: page.dimension,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::R8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let japanese = BuiltinLanguage::resolve(language) == Some(BuiltinLanguage::Japanese);
    let bind_group = bind_font_texture(device, layout, &texture, smoothing);
    let mut atlas = FontAtlas {
        bind_group,
        uses_runtime_font: false,
        font_label: "Builtin bitmap".into(),
        texture,
        page,
        resolver: FontResolver::new(face, japanese),
        fonts: HashMap::new(),
        uv_map: HashMap::new(),
        layout_metrics: Arc::new(HashMap::new()),
        layout_revision: 0,
        missing: BTreeSet::new(),
        visible_missing: 0,
        face,
        smoothing,
        japanese,
        overflow: None,
        #[cfg(test)]
        uploads: 0,
        #[cfg(test)]
        visible_set_builds: 0,
    };
    atlas.ensure_font(MISSING);
    atlas.clear_rasters(queue);
    atlas
}

fn bind_font_texture(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    texture: &wgpu::Texture,
    smoothing: TextSmoothing,
) -> wgpu::BindGroup {
    let view = texture.create_view(&Default::default());
    let sampler = device.create_sampler(&font_sampler_descriptor(smoothing));
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("suzaku-unicode-font-atlas"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
        ],
    })
}

fn font_sampler_descriptor(smoothing: TextSmoothing) -> wgpu::SamplerDescriptor<'static> {
    let filter = match smoothing {
        TextSmoothing::Smooth => wgpu::FilterMode::Linear,
        TextSmoothing::Sharp => wgpu::FilterMode::Nearest,
    };
    wgpu::SamplerDescriptor {
        label: Some("suzaku-unicode-font-sampler"),
        // Native-size ink maps one texel to one pixel; keep the preference for
        // exceptional text above the bounded raster-size limit.
        mag_filter: filter,
        min_filter: filter,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_resolvers_share_only_the_bytes_and_release_the_last_copy() {
        let path = std::env::temp_dir().join(format!("suzaku-font-cache-{}", std::process::id()));
        let mut file = std::fs::File::create_new(&path).unwrap();
        std::io::Write::write_all(&mut file, b"synthetic").unwrap();
        drop(file);
        let first = font_bytes(&path).unwrap();
        let second = font_bytes(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        assert!(Arc::ptr_eq(&first, &second));
        let weak = Arc::downgrade(&first);
        drop((first, second));
        assert!(weak.upgrade().is_none());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn standalone_primary_defers_locale_and_keeps_the_same_ink() {
        let mut resolver = FontResolver::new(FontFaceChoice::Auto, false);
        assert!(resolver.deferred.is_some());
        let Some(primary) = load_font(&resolver.sources[0]) else {
            return;
        };
        let original = fontdue::Font::from_bytes(
            primary.bytes.as_slice(),
            fontdue::FontSettings {
                scale: 96.0,
                load_substitutions: false,
                ..Default::default()
            },
        )
        .unwrap();
        for ch in "Suzaku ΩЖç×…".chars() {
            for size in [11.0, 18.0, 48.125] {
                let (metrics, pixels) = original.rasterize(ch, size);
                if !original.has_glyph(ch) || !pixels.iter().any(|&a| a != 0) {
                    continue;
                }
                let (actual, glyph) = resolver.resolve(ch, size).unwrap();
                assert_eq!(actual, metrics);
                assert_eq!(glyph.outline.rasterize(size).1, pixels);
            }
        }
        assert!(resolver.deferred.is_some());
        let _ = resolver.resolve('你', 18.0);
        assert!(resolver.deferred.is_none());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn locale_matches_share_successes_but_retry_failed_probes() {
        let matches = Default::default();
        assert!(cached_match(&matches, false, |_| None).is_none());
        let mut calls = 0;
        for japanese in [false, true, false, true] {
            let source = cached_match(&matches, japanese, |jp| {
                calls += 1;
                Some(FontSource {
                    path: "/synthetic/collection.ttc".into(),
                    index: if jp { 0 } else { 2 },
                })
            })
            .unwrap();
            assert_eq!(source.index, if japanese { 0 } else { 2 });
        }
        assert_eq!(calls, 2);
    }

    #[test]
    fn text_smoothing_retains_the_selected_sampler() {
        for (smoothing, expected) in [
            (TextSmoothing::Smooth, wgpu::FilterMode::Linear),
            (TextSmoothing::Sharp, wgpu::FilterMode::Nearest),
        ] {
            let sampler = font_sampler_descriptor(smoothing);
            assert_eq!(sampler.mag_filter, expected);
            assert_eq!(sampler.min_filter, expected);
        }
    }

    #[test]
    fn no_system_fonts_keep_ascii_but_mark_unknown_unicode_distinctly() {
        let mut resolver = FontResolver {
            sources: vec![],
            deferred: None,
            loaded: HashMap::new(),
        };
        let ascii = GlyphFont::resolve(&mut resolver, '?');
        let missing = GlyphFont::resolve(&mut resolver, '你');
        assert!(!ascii.missing && missing.missing);
        let ascii = ascii.rasterize(RasterKey {
            ch: '?',
            height: 18,
        });
        let missing = missing.rasterize(RasterKey {
            ch: '你',
            height: 18,
        });
        assert!(ascii.bytes.iter().any(|value| *value != 0));
        assert!(missing.bytes.iter().any(|value| *value != 0));
        assert_ne!(ascii.bytes, missing.bytes);
    }

    #[test]
    fn nonexistent_font_is_a_recoverable_fallback() {
        assert!(
            load_font(&FontSource {
                path: "/not/a/suzaku/font.ttf".into(),
                index: 0
            })
            .is_none()
        );
    }

    #[test]
    fn narrow_system_glyphs_keep_proportional_advances_and_native_ink_at_each_size() {
        let mut resolver = FontResolver::new(FontFaceChoice::Auto, false);
        let narrow = GlyphFont::resolve(&mut resolver, 'i');
        if narrow.font.is_none() {
            return;
        }
        let normal = GlyphFont::resolve(&mut resolver, 'n');
        assert!(narrow.width_ratio < normal.width_ratio);
        for height in [11, 14, 18, 23, 36, 64] {
            let narrow = narrow.rasterize(RasterKey { ch: 'i', height });
            let normal = normal.rasterize(RasterKey { ch: 'n', height });
            assert!(narrow.width <= normal.width);
            assert!(narrow.height <= u32::from(height) + 1);
            assert!(narrow.bytes.iter().any(|&a| a != 0));
        }
    }

    #[test]
    fn installed_cjk_fallback_rasterizes_real_candidate_glyphs_in_all_font_choices() {
        let mut available = FontResolver::new(FontFaceChoice::Auto, false);
        if available.resolve('你', 48.0).is_none() {
            return;
        }
        for face in [
            FontFaceChoice::Auto,
            FontFaceChoice::Monaco,
            FontFaceChoice::PingFang,
        ] {
            for japanese in [false, true] {
                let mut resolver = FontResolver::new(face, japanese);
                #[cfg(target_os = "linux")]
                if let Some(locale) = fontconfig_source(japanese)
                    && let Some(primary) = resolver.sources.first()
                    && primary.path == locale.path
                {
                    assert_eq!(primary.index, locale.index);
                }
                for ch in "你好世界日本語こんにちは、。！？hello+−×…".chars() {
                    let font = GlyphFont::resolve(&mut resolver, ch);
                    assert!(!font.missing, "missing {ch:?}");
                    for height in [14, 18, 23, 36] {
                        let glyph = font.rasterize(RasterKey { ch, height });
                        assert!(glyph.bytes.iter().any(|&a| a != 0), "{ch:?} at {height}");
                        assert_eq!(glyph.bytes.len(), (glyph.width * glyph.height) as usize);
                    }
                }
            }
        }
    }
}
