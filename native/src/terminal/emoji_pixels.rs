// Shared by the asset compiler (which round-trips every glyph) and the
// terminal. Only immutable, locally bundled data is accepted by the caller.
pub const SIDE: usize = 72;
pub const BYTES: usize = SIDE * SIDE * 4;

/// Each glyph holds the RGBA palette, run lengths, and palette indices in
/// separate streams, so the installer's solid dictionary can match outlines
/// shared by different skin tones. A glyph can be accessed independently.
pub fn unpack(data: &[u8], out: &mut [u8]) -> Option<()> {
    if out.len() != BYTES {
        return None;
    }
    let colors = u16::from_le_bytes(data.get(..2)?.try_into().ok()?) as usize;
    let runs = u16::from_le_bytes(data.get(2..4)?.try_into().ok()?) as usize;
    let palette_end = 4 + colors * 4;
    let palette = data.get(4..palette_end)?;
    let counts = data.get(palette_end..palette_end + runs)?;
    let indices = data.get(palette_end + runs..)?;
    let step = if colors > 256 { 2 } else { 1 };
    if indices.len() != step * runs {
        return None;
    }
    let mut pos = 0;
    for (&len, index) in counts.iter().zip(indices.chunks_exact(step)) {
        let offset = 4 * (usize::from(index[0]) + 256 * usize::from(*index.get(1).unwrap_or(&0)));
        let pixel = palette.get(offset..offset + 4)?;
        let end = pos + 4 * usize::from(len);
        for dst in out.get_mut(pos..end)?.chunks_exact_mut(4) {
            dst.copy_from_slice(pixel);
        }
        pos = end;
    }
    (pos == BYTES).then_some(())
}
