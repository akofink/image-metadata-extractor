//! Cleaning must keep the EXIF orientation, or sideways photos come out rotated.

use exif::{In, Reader, Tag};
use image_metadata_extractor::binary_cleaner::BinaryCleaner;
use std::io::Cursor;

/// A little-endian TIFF block with an Artist and an Orientation of 6.
fn exif_block() -> Vec<u8> {
    let mut tiff = b"II*\0\x08\0\0\0\x02\0".to_vec();
    tiff.extend_from_slice(b"\x12\x01\x03\0\x01\0\0\0\x06\0\0\0");
    tiff.extend_from_slice(b"\x3b\x01\x02\0\x0e\0\0\0\x26\0\0\0");
    tiff.extend_from_slice(b"\0\0\0\0SECRET-ARTIST\0");
    tiff
}

fn assert_only_orientation(cleaned: &[u8]) {
    let exif = Reader::new()
        .read_from_container(&mut Cursor::new(cleaned))
        .expect("cleaned file should still carry its orientation");
    let orientation = exif.get_field(Tag::Orientation, In::PRIMARY);
    assert_eq!(orientation.and_then(|f| f.value.get_uint(0)), Some(6));
    assert!(exif.get_field(Tag::Artist, In::PRIMARY).is_none());
    assert!(!cleaned.windows(6).any(|w| w == b"SECRET"));
}

#[test]
fn jpeg_keeps_orientation() {
    let exif = [b"Exif\0\0".as_slice(), &exif_block()].concat();
    let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE1];
    jpeg.extend_from_slice(&(exif.len() as u16 + 2).to_be_bytes());
    jpeg.extend_from_slice(&exif);
    jpeg.extend_from_slice(&[0xFF, 0xD9]);

    assert_only_orientation(&BinaryCleaner::clean_metadata(&jpeg, "jpg").unwrap());
}

#[test]
fn png_keeps_orientation() {
    let mut png = Vec::new();
    image::DynamicImage::new_rgb8(2, 1)
        .write_to(&mut Cursor::new(&mut png), image::ImageOutputFormat::Png)
        .unwrap();
    let exif = exif_block();
    let mut chunk = (exif.len() as u32).to_be_bytes().to_vec();
    chunk.extend_from_slice(b"eXIf");
    chunk.extend_from_slice(&exif);
    chunk.extend_from_slice(&[0; 4]);
    png.splice(33..33, chunk);

    let cleaned = BinaryCleaner::clean_metadata(&png, "png").unwrap();

    assert_only_orientation(&cleaned);
    let at = cleaned.windows(4).position(|w| w == b"eXIf").unwrap();
    // CRC-32 of the type and the 26-byte orientation block, from Python's zlib.
    assert_eq!(cleaned[at + 30..at + 34], 0xb748_1129_u32.to_be_bytes());
}

#[test]
fn webp_keeps_orientation() {
    let exif = exif_block();
    let mut body = b"WEBPVP8X\x0a\0\0\0\x08\0\0\0\0\0\0\0\0\0".to_vec();
    body.extend_from_slice(b"EXIF");
    body.extend_from_slice(&(exif.len() as u32).to_le_bytes());
    body.extend_from_slice(&exif);
    let mut webp = b"RIFF".to_vec();
    webp.extend_from_slice(&(body.len() as u32).to_le_bytes());
    webp.extend_from_slice(&body);

    let cleaned = BinaryCleaner::clean_metadata(&webp, "webp").unwrap();

    assert_only_orientation(&cleaned);
    assert_eq!(cleaned[4..8], (cleaned.len() as u32 - 8).to_le_bytes());
}

#[test]
fn tiff_keeps_orientation() {
    use tiff::encoder::{TiffEncoder, colortype};
    use tiff::tags::Tag as TiffTag;

    let mut file = Vec::new();
    let mut encoder = TiffEncoder::new(Cursor::new(&mut file)).unwrap();
    let mut image = encoder.new_image::<colortype::Gray8>(2, 1).unwrap();
    image
        .encoder()
        .write_tag(TiffTag::Orientation, 6u16)
        .unwrap();
    image
        .encoder()
        .write_tag(TiffTag::Artist, "SECRET-ARTIST")
        .unwrap();
    image.write_data(&[0, 255]).unwrap();

    assert_only_orientation(&BinaryCleaner::clean_metadata(&file, "tiff").unwrap());
}
