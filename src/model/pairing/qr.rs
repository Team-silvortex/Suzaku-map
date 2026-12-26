//! QR symbols are rendered and decoded locally, including the four-module
//! quiet zone. A scanner never opens URLs, writes photos or returns other text.
use super::{INVITE, MAX_QR, PairError, RESPONSE};
use qrcodegen::{QrCode, QrCodeEcc};
use zeroize::Zeroizing;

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

// A dense symbol can be sampled on the wrong grid in one orientation. Only
// that case merits another view. Empty, ambiguous and unrelated images stop.
fn read_one(
    reader: &mut quircs::Quirc,
    width: usize,
    height: usize,
    luma: &[u8],
) -> Result<Option<String>, ()> {
    let mut answer = None;
    let mut unreadable = false;
    // False small grids sometimes overlap a dense symbol. As before, require
    // exactly one decoded Suzaku frame, not exactly one finder pattern.
    for grid in reader.identify(width, height, luma).take(8) {
        let Some(data) = grid.ok().and_then(|grid| grid.decode().ok()) else {
            unreadable = true;
            continue;
        };
        if let Ok(frame) = String::from_utf8(data.payload)
            && recognized(&frame)
            && answer.replace(frame).is_some()
        {
            return Ok(None);
        }
    }
    if unreadable && answer.is_none() {
        return Err(());
    }
    Ok(answer)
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
        if let Ok(frame) = read_one(&mut reader, width, height, luma) {
            return frame;
        }
        // One bounded scratch image, reused for 180°, 90° and 270°.
        let mut rotated = Zeroizing::new(luma.iter().rev().copied().collect::<Vec<_>>());
        if let Ok(frame) = read_one(&mut reader, width, height, &rotated) {
            return frame;
        }
        for (y, row) in luma.chunks_exact(width).enumerate() {
            for (x, pixel) in row.iter().enumerate() {
                rotated[x * height + height - 1 - y] = *pixel;
            }
        }
        if let Ok(frame) = read_one(&mut reader, height, width, &rotated) {
            return frame;
        }
        rotated.reverse();
        read_one(&mut reader, height, width, &rotated)
            .ok()
            .flatten()
    })
    .ok()
    .flatten()
}
