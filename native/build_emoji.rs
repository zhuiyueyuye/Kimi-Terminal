// Twemoji 17.0.2 (CC BY 4.0, see THIRD_PARTY_NOTICES.md).
// assets/twemoji-17.txt contains the sorted basenames of assets/72x72/*.png
// in the locked twemoji-assets crate, without the extension.
use crate::emoji_pixels::{unpack, BYTES, SIDE};
use std::{collections::HashMap, fmt::Write, fs, path::PathBuf};

fn encode(rgba: &[u8], dst: &mut Vec<u8>) {
    let mut ids = HashMap::<[u8; 4], u16>::new();
    let mut palette = Vec::new();
    let mut lengths = Vec::<u8>::new();
    let mut indices = Vec::new();
    for px in rgba.chunks_exact(4) {
        let color: [u8; 4] = px.try_into().unwrap();
        let index = *ids.entry(color).or_insert_with(|| {
            let id = (palette.len() / 4) as u16;
            palette.extend_from_slice(px);
            id
        });
        if indices.last() == Some(&index) && lengths.last() != Some(&255) {
            *lengths.last_mut().unwrap() += 1;
        } else {
            indices.push(index);
            lengths.push(1);
        }
    }
    dst.extend_from_slice(&(ids.len() as u16).to_le_bytes());
    dst.extend_from_slice(&(lengths.len() as u16).to_le_bytes());
    dst.extend_from_slice(&palette);
    dst.extend_from_slice(&lengths);
    if ids.len() <= 256 {
        dst.extend(indices.into_iter().map(|x| x as u8));
    } else {
        dst.extend(indices.into_iter().flat_map(u16::to_le_bytes));
    }
}

pub fn generate() {
    println!("cargo:rerun-if-changed=assets/twemoji-17.txt");
    println!("cargo:rerun-if-changed=build_emoji.rs");
    println!("cargo:rerun-if-changed=src/terminal/emoji_pixels.rs");
    println!("cargo:rerun-if-changed=build.rs");
    let dir = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let mut pixels = Vec::new();
    let mut entries = Vec::new();
    let mut decoded = vec![0; BYTES];
    let mut keys: Vec<String> = include_str!("assets/twemoji-17.txt")
        .lines()
        .map(|line| {
            line.split('-')
                .map(|c| char::from_u32(u32::from_str_radix(c, 16).unwrap()).unwrap())
                .collect()
        })
        .collect();
    // Group variants so their identical outlines are near each other on disk.
    keys.sort_by_cached_key(|s| {
        s.chars()
            .filter(|&c| !('\u{1f3fb}'..='\u{1f3ff}').contains(&c))
            .collect::<String>()
    });
    for key in keys {
        let png = twemoji_assets::png::PngTwemojiAsset::from_emoji(&key).expect("missing Twemoji");
        let image = image::load_from_memory_with_format(png.data.0, image::ImageFormat::Png)
            .unwrap()
            .to_rgba8();
        assert_eq!(image.dimensions(), (SIDE as u32, SIDE as u32));
        let start = pixels.len();
        encode(&image, &mut pixels);
        unpack(&pixels[start..], &mut decoded).expect("invalid encoded glyph");
        assert_eq!(
            image.as_raw(),
            &decoded,
            "Twemoji round-trip failed for {key}"
        );
        entries.push((key, start, pixels.len()));
    }
    entries.sort_unstable();
    assert_eq!(entries.len(), 4009);
    assert!(entries.windows(2).all(|pair| pair[0].0 < pair[1].0));
    let mut index = String::from("static EMOJI_INDEX: &[(&str, u32, u32)] = &[\n");
    for (key, start, end) in entries {
        writeln!(index, "({key:?},{start},{end}),").unwrap();
    }
    index.push_str("];\n");
    fs::write(dir.join("emoji_index.rs"), index).unwrap();
    fs::write(dir.join("emoji_pixels.bin"), pixels).unwrap();
}
