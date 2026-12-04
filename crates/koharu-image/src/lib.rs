//! An imported page's colour profile. Every page is drawn, read by the
//! models, and exported as sRGB, so import converts a page from the profile
//! its file embeds, as Photoshop and browsers read it; a file with none is
//! sRGB.

use std::io::Cursor;

use anyhow::Result;
use image::{
    ExtendedColorType, ImageDecoder as _, ImageEncoder as _, ImageReader,
    codecs::png::{CompressionType, FilterType, PngEncoder},
};
use moxcms::{ColorProfile, DataColorSpace, Layout, TransformOptions};

/// The encoded `image` in sRGB: its pixels converted from the profile it
/// embeds, as an 8-bit PNG, the depth every page is drawn at. It stays as it
/// is when it embeds no profile, or one that can't apply: one that doesn't
/// parse, which a browser ignores too; one of other channels than it decodes
/// to, as a CMYK JPEG's, which the decoder has already made RGB; or one
/// moxcms can't convert. It stays too when converting moves no channel more
/// than a level, which no one sees, so a page tagged sRGB keeps its bytes
/// rather than becoming a larger PNG.
pub fn to_srgb(image: Vec<u8>) -> Result<Vec<u8>> {
    let (icc, color) = {
        let mut decoder = ImageReader::new(Cursor::new(&image))
            .with_guessed_format()?
            .into_decoder()?;
        (decoder.icc_profile()?, decoder.color_type())
    };
    let Some(profile) = icc.and_then(|icc| ColorProfile::new_from_slice(&icc).ok()) else {
        return Ok(image);
    };
    let layout = match (profile.color_space, color.has_color(), color.has_alpha()) {
        (DataColorSpace::Rgb, true, false) => Layout::Rgb,
        (DataColorSpace::Rgb, true, true) => Layout::Rgba,
        (DataColorSpace::Gray, false, false) => Layout::Gray,
        (DataColorSpace::Gray, false, true) => Layout::GrayAlpha,
        _ => return Ok(image),
    };
    let Ok(transform) = profile.create_transform_8bit(
        layout,
        &ColorProfile::new_srgb(),
        layout,
        TransformOptions::default(),
    ) else {
        return Ok(image);
    };
    let decoded = image::load_from_memory(&image)?;
    let (width, height) = (decoded.width(), decoded.height());
    let (source, color) = match layout {
        Layout::Rgb => (decoded.into_rgb8().into_raw(), ExtendedColorType::Rgb8),
        Layout::Rgba => (decoded.into_rgba8().into_raw(), ExtendedColorType::Rgba8),
        Layout::Gray => (decoded.into_luma8().into_raw(), ExtendedColorType::L8),
        _ => (
            decoded.into_luma_alpha8().into_raw(),
            ExtendedColorType::La8,
        ),
    };
    let mut pixels = vec![0; source.len()];
    transform.transform(&source, &mut pixels)?;
    if pixels.iter().zip(&source).all(|(a, b)| a.abs_diff(*b) <= 1) {
        return Ok(image);
    }
    let mut png = Vec::new();
    PngEncoder::new_with_quality(&mut png, CompressionType::Default, FilterType::Adaptive)
        .write_image(&pixels, width, height, color)?;
    Ok(png)
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Write as _};

    use flate2::{Compression, write::ZlibEncoder};
    use image::{ImageFormat, RgbImage};

    use super::*;

    fn png(pixel: [u8; 3]) -> Vec<u8> {
        let mut bytes = Vec::new();
        RgbImage::from_raw(1, 1, pixel.to_vec())
            .expect("a pixel")
            .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
            .expect("a PNG");
        bytes
    }

    /// `png` with an iCCP chunk after IHDR, as a page exported from an
    /// image editor carries its profile.
    fn tagged(mut png: Vec<u8>, icc: &[u8]) -> Vec<u8> {
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(icc).expect("the profile");
        let compressed = encoder.finish().expect("the profile");
        let mut data = b"Adobe RGB".to_vec();
        data.push(0);
        data.push(0);
        data.extend_from_slice(&compressed);

        let mut out = png[..8].to_vec();
        let mut at = 8;
        while at < png.len() {
            let length = u32::from_be_bytes(png[at..at + 4].try_into().expect("a length")) as usize;
            let end = at + 12 + length;
            out.extend_from_slice(&png[at..end]);
            if &png[at + 4..at + 8] == b"IHDR" {
                out.extend_from_slice(&(data.len() as u32).to_be_bytes());
                out.extend_from_slice(b"iCCP");
                out.extend_from_slice(&data);
                let mut crc = crc32fast::Hasher::new();
                crc.update(b"iCCP");
                crc.update(&data);
                out.extend_from_slice(&crc.finalize().to_be_bytes());
            }
            at = end;
        }
        png.clear();
        out
    }

    #[test]
    fn an_adobe_rgb_page_is_converted_to_srgb() {
        let source = png([128, 0, 0]);
        let profile = ColorProfile::new_adobe_rgb()
            .encode()
            .expect("an ICC profile");
        let original = tagged(source, &profile);

        let converted = to_srgb(original.clone()).expect("a converted page");

        assert_ne!(converted, original, "the tagged page changed");
        let pixel = image::load_from_memory(&converted)
            .expect("a PNG")
            .into_rgb8()
            .get_pixel(0, 0)
            .0;
        assert_eq!(pixel, [150, 0, 0], "Adobe RGB mid red in sRGB");
    }

    #[test]
    fn an_srgb_tagged_page_keeps_its_bytes() {
        let source = png([12, 34, 56]);
        let profile = ColorProfile::new_srgb().encode().expect("an ICC profile");
        let original = tagged(source, &profile);

        assert_eq!(to_srgb(original.clone()).expect("a page"), original);
    }

    #[test]
    fn an_untagged_page_keeps_its_bytes() {
        let source = png([12, 34, 56]);
        assert_eq!(to_srgb(source.clone()).expect("a page"), source);
    }
}
