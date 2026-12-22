//! QR symbols are rendered and decoded locally, including the four-module
//! quiet zone. A scanner never opens URLs, writes photos or returns other text.
use super::{INVITE, MAX_QR, PairError, RESPONSE};
use qrcodegen::{QrCode, QrCodeEcc};

fn recognized(frame: &str) -> bool {
    frame.len() <= MAX_QR
        && frame
            .strip_prefix(INVITE)
            .or_else(|| frame.strip_prefix(RESPONSE))
            .is_some_and(|encoded| {
                !encoded.is_empty()
                    && encoded
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
            })
}

/// Row-major, one luminance byte per module, white = 255.
pub fn modules(frame: &str) -> Result<Vec<u8>, PairError> {
    if !recognized(frame) {
        return Err(PairError::Invalid);
    }
    let code = QrCode::encode_binary(frame.as_bytes(), QrCodeEcc::Medium)
        .map_err(|_| PairError::TooLarge)?;
    let edge = code.size() + 4;
    let mut pixels = Vec::with_capacity((edge + 4).pow(2) as usize);
    for y in -4..edge {
        for x in -4..edge {
            pixels.push(if code.get_module(x, y) { 0 } else { 255 });
        }
    }
    Ok(pixels)
}

pub fn scan(width: usize, height: usize, luma: &[u8]) -> Option<String> {
    if !(32..=1920).contains(&width)
        || !(32..=1920).contains(&height)
        || width * height != luma.len()
        || luma.len() > 1920 * 1080
    {
        return None;
    }
    std::panic::catch_unwind(|| {
        let mut reader = quircs::Quirc::default();
        let mut frames = reader
            .identify(width, height, luma)
            .take(8)
            .flatten()
            .filter_map(|code| code.decode().ok())
            .filter_map(|data| String::from_utf8(data.payload).ok())
            .filter(|frame| recognized(frame));
        let first = frames.next()?;
        frames.next().is_none().then_some(first)
    })
    .ok()
    .flatten()
}
