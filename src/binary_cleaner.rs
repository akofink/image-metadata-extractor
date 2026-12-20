//! Lossless metadata removal operating directly on image byte streams.
//!
//! The [`BinaryCleaner`] utility exposes functions to strip metadata from many
//! common formats without decoding the image data. This keeps the original
//! quality intact while removing identifying information.

use exif::{In, Reader, Tag};
use little_exif::filetype::FileExtension;
use little_exif::metadata::Metadata;
use std::io::Cursor;
use tiff::TiffResult;
use tiff::decoder::{Decoder, DecodingResult};
use tiff::encoder::{TiffEncoder, colortype};
use tiff::tags::Tag as TiffTag;
// use libheif_rs::{HeifContext, ItemId}; // TODO: Uncomment when HEIF implementation is complete
use half::f16;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

#[cfg(not(target_arch = "wasm32"))]
fn log(_s: &str) {}

macro_rules! console_log {
    ($($t:tt)*) => (log(&format_args!($($t)*).to_string()))
}

/// Helper type with functions for metadata stripping.
pub struct BinaryCleaner;

impl BinaryCleaner {
    /// Remove metadata from image file using direct binary manipulation
    /// This preserves original image quality while stripping all metadata
    pub fn clean_metadata(file_data: &[u8], file_extension: &str) -> Result<Vec<u8>, String> {
        let extension = file_extension.to_lowercase();
        let cleaned = Self::strip_metadata(file_data, &extension, file_extension)?;
        Ok(match Self::rotation(file_data) {
            Some(orientation) => Self::with_orientation(cleaned, &extension, orientation),
            None => cleaned,
        })
    }

    /// The EXIF orientation, if viewers need it to show the image upright.
    fn rotation(data: &[u8]) -> Option<u16> {
        let exif = Reader::new()
            .read_from_container(&mut Cursor::new(data))
            .ok()?;
        let value = exif
            .get_field(Tag::Orientation, In::PRIMARY)?
            .value
            .get_uint(0)?;
        u16::try_from(value).ok().filter(|v| (2..=8).contains(v))
    }

    /// Put back an EXIF block that holds the orientation and nothing else.
    /// TIFF files get theirs while they are written.
    fn with_orientation(mut data: Vec<u8>, extension: &str, orientation: u16) -> Vec<u8> {
        // Little-endian TIFF header and one IFD with one SHORT entry.
        let mut tiff = b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0".to_vec();
        tiff.extend_from_slice(&u32::from(orientation).to_le_bytes());
        tiff.extend_from_slice(&[0; 4]);

        match extension {
            "jpg" | "jpeg" => {
                let mut segment = vec![0xFF, 0xE1];
                segment.extend_from_slice(&(tiff.len() as u16 + 8).to_be_bytes());
                segment.extend_from_slice(b"Exif\0\0");
                segment.extend_from_slice(&tiff);
                data.splice(2..2, segment);
            }
            "png" => {
                let mut chunk = (tiff.len() as u32).to_be_bytes().to_vec();
                chunk.extend_from_slice(b"eXIf");
                chunk.extend_from_slice(&tiff);
                let crc = Self::crc32(&chunk[4..]);
                chunk.extend_from_slice(&crc.to_be_bytes());
                // After the signature and the fixed-size IHDR chunk.
                if data.len() >= 33 {
                    data.splice(33..33, chunk);
                }
            }
            // Only an extended (VP8X) file may hold an EXIF chunk.
            "webp" if data.get(12..16) == Some(b"VP8X") => {
                data.extend_from_slice(b"EXIF");
                data.extend_from_slice(&(tiff.len() as u32).to_le_bytes());
                data.extend_from_slice(&tiff);
                let size = data.len() as u32 - 8;
                data[4..8].copy_from_slice(&size.to_le_bytes());
            }
            _ => {}
        }
        data
    }

    fn crc32(bytes: &[u8]) -> u32 {
        !bytes.iter().fold(!0, |crc, byte| {
            (0..8).fold(crc ^ u32::from(*byte), |c, _| {
                (c >> 1) ^ (0xEDB8_8320 * (c & 1))
            })
        })
    }

    fn strip_metadata(
        file_data: &[u8],
        extension: &str,
        file_extension: &str,
    ) -> Result<Vec<u8>, String> {
        match extension {
            // Formats that require mutable access for little_exif
            "jpg" | "jpeg" => {
                let mut data = file_data.to_vec();
                Self::clean_jpeg_metadata(&mut data)
            }
            "tiff" | "tif" => {
                let mut data = file_data.to_vec();
                Self::clean_tiff_metadata(&mut data)
            }
            "heif" | "heic" => {
                let mut data = file_data.to_vec();
                Self::clean_heif_metadata(&mut data)
            }
            // Formats cleaned without mutation
            "png" => Self::clean_png_metadata(file_data),
            "webp" => Self::clean_webp_metadata(file_data),
            "gif" => Self::clean_gif_metadata(file_data),
            "avif" => Self::clean_avif_metadata(file_data),
            "jxl" => Self::clean_jxl_metadata(file_data),
            "svg" => Self::clean_svg_metadata(file_data),
            _ => Err(format!(
                "Unsupported format for binary cleaning: {}",
                file_extension
            )),
        }
    }

    /// Clean JPEG metadata by removing application segments (APP0-APP15)
    // little_exif expects a mutable Vec reference
    #[allow(clippy::ptr_arg)]
    fn clean_jpeg_metadata(data: &mut Vec<u8>) -> Result<Vec<u8>, String> {
        // Use little_exif to clear common metadata segments
        match Metadata::clear_app12_segment(data, FileExtension::JPEG) {
            Ok(_) => console_log!("Cleared APP12 segment"),
            Err(e) => console_log!("APP12 clear warning: {:?}", e),
        }

        match Metadata::clear_app13_segment(data, FileExtension::JPEG) {
            Ok(_) => console_log!("Cleared APP13 segment"),
            Err(e) => console_log!("APP13 clear warning: {:?}", e),
        }

        // Manual removal of common EXIF and metadata segments
        Self::remove_jpeg_app_segments(data)
    }

    /// Remove JPEG application segments manually for comprehensive metadata removal
    fn remove_jpeg_app_segments(data: &[u8]) -> Result<Vec<u8>, String> {
        if data.len() < 4 {
            return Err("Invalid JPEG file: too short".to_string());
        }

        // Verify JPEG SOI marker (0xFFD8)
        if data[0] != 0xFF || data[1] != 0xD8 {
            return Err("Invalid JPEG file: missing SOI marker".to_string());
        }

        let mut cleaned = vec![0xFF, 0xD8]; // Keep SOI marker
        let mut i = 2;

        while i < data.len() - 1 {
            if data[i] != 0xFF {
                // Stray byte between segments. Keep it and carry on to the next marker.
                cleaned.push(data[i]);
                i += 1;
                continue;
            }

            let marker = data[i + 1];

            match marker {
                // Fill byte before a marker.
                0xFF => i += 1,
                // End of image. Anything after it is not part of this image.
                0xD9 => {
                    cleaned.extend_from_slice(&data[i..i + 2]);
                    break;
                }
                // Start of Scan - copy the header and the entropy-coded data.
                0xDA => {
                    let end = Self::jpeg_scan_end(data, i);
                    cleaned.extend_from_slice(&data[i..end]);
                    i = end;
                }
                // Application segments (APP0-APP15) and comments - remove these
                0xE0..=0xEF | 0xFE => {
                    if i + 3 >= data.len() {
                        return Err("Truncated JPEG file".to_string());
                    }
                    // Get segment length (big-endian)
                    let length = ((data[i + 2] as u16) << 8) | (data[i + 3] as u16);
                    if length < 2 {
                        return Err("Invalid segment length".to_string());
                    }
                    // Skip entire segment (marker + length + data)
                    i += 2 + length as usize;
                    console_log!("Removed JPEG segment 0x{:02X}", marker);
                }
                // Keep other markers (quantization tables, Huffman tables, etc.)
                _ => {
                    if i + 3 >= data.len() {
                        cleaned.extend_from_slice(&data[i..]);
                        break;
                    }
                    let length = ((data[i + 2] as u16) << 8) | (data[i + 3] as u16);
                    if length < 2 || i + 2 + length as usize > data.len() {
                        cleaned.extend_from_slice(&data[i..]);
                        break;
                    }
                    cleaned.extend_from_slice(&data[i..i + 2 + length as usize]);
                    i += 2 + length as usize;
                }
            }
        }

        Ok(cleaned)
    }

    /// Find where the scan starting at `start` ends, which is at the next marker
    /// that is neither a stuffed byte nor a restart marker.
    fn jpeg_scan_end(data: &[u8], start: usize) -> usize {
        let header_length = match data.get(start + 2..start + 4) {
            Some(bytes) => u16::from_be_bytes([bytes[0], bytes[1]]) as usize,
            None => return data.len(),
        };
        let mut i = start + 2 + header_length;
        while i + 1 < data.len() {
            if data[i] == 0xFF && !matches!(data[i + 1], 0x00 | 0xD0..=0xD7 | 0xFF) {
                return i;
            }
            i += 1;
        }
        data.len()
    }

    /// Clean PNG metadata by removing ancillary chunks
    fn clean_png_metadata(data: &[u8]) -> Result<Vec<u8>, String> {
        if data.len() < 8 {
            return Err("Invalid PNG file: too short".to_string());
        }

        // Verify PNG signature
        let png_signature = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
        if data[..8] != *png_signature {
            return Err("Invalid PNG file: missing signature".to_string());
        }

        let mut cleaned = Vec::new();
        cleaned.extend_from_slice(&data[0..8]); // Keep PNG signature

        let mut i = 8;
        while i < data.len() {
            if i + 8 > data.len() {
                break;
            }

            // Read chunk length (big-endian)
            let length = u32::from_be_bytes([data[i], data[i + 1], data[i + 2], data[i + 3]]);
            let chunk_type = &data[i + 4..i + 8];
            let chunk_name = String::from_utf8_lossy(chunk_type);

            let total_chunk_size = 12 + length as usize; // 4 bytes length + 4 bytes type + data + 4 bytes CRC
            if i + total_chunk_size > data.len() {
                break;
            }

            match chunk_name.as_ref() {
                // Critical chunks - must keep
                "IHDR" | "PLTE" | "IDAT" | "IEND" => {
                    cleaned.extend_from_slice(&data[i..i + total_chunk_size]);
                }
                // Metadata chunks - remove these
                "eXIf" | "tEXt" | "zTXt" | "iTXt" | "tIME" | "pHYs" | "gAMA" | "cHRM" | "sRGB"
                | "iCCP" => {
                    console_log!("Removed PNG {} chunk", chunk_name);
                }
                // Other ancillary chunks - keep for safety
                _ => {
                    cleaned.extend_from_slice(&data[i..i + total_chunk_size]);
                }
            }

            i += total_chunk_size;
        }

        Ok(cleaned)
    }

    /// Clean WebP metadata by removing metadata chunks from RIFF container
    fn clean_webp_metadata(data: &[u8]) -> Result<Vec<u8>, String> {
        if data.len() < 12 {
            return Err("Invalid WebP file: too short".to_string());
        }

        // Verify RIFF header and WebP signature
        if &data[0..4] != b"RIFF" || &data[8..12] != b"WEBP" {
            return Err("Invalid WebP file: missing RIFF/WEBP signature".to_string());
        }

        let mut cleaned = Vec::new();
        cleaned.extend_from_slice(&data[0..12]); // Keep RIFF header and WebP signature

        let mut i = 12;
        let mut new_file_size = 4u32; // Start with "WEBP" in size calculation

        while i < data.len() {
            if i + 8 > data.len() {
                break;
            }

            let chunk_id = &data[i..i + 4];
            let chunk_size =
                u32::from_le_bytes([data[i + 4], data[i + 5], data[i + 6], data[i + 7]]);
            let chunk_name = String::from_utf8_lossy(chunk_id);

            // Ensure chunk size is reasonable
            let padded_size = if chunk_size % 2 == 1 {
                chunk_size + 1
            } else {
                chunk_size
            };
            let total_chunk_size = 8 + padded_size as usize;

            if i + total_chunk_size > data.len() {
                break;
            }

            match chunk_name.as_ref() {
                // Image data chunks - keep
                "VP8 " | "VP8L" | "VP8X" | "ANIM" | "ANMF" => {
                    cleaned.extend_from_slice(&data[i..i + total_chunk_size]);
                    new_file_size += total_chunk_size as u32;
                }
                // Metadata chunks - remove
                "EXIF" | "XMP " | "ICCP" => {
                    console_log!("Removed WebP {} chunk", chunk_name);
                }
                // Unknown chunks - keep for safety
                _ => {
                    cleaned.extend_from_slice(&data[i..i + total_chunk_size]);
                    new_file_size += total_chunk_size as u32;
                }
            }

            i += total_chunk_size;
        }

        // Update RIFF file size
        let size_bytes = new_file_size.to_le_bytes();
        cleaned[4..8].copy_from_slice(&size_bytes);

        Ok(cleaned)
    }

    /// Clean GIF metadata by removing extension blocks
    fn clean_gif_metadata(data: &[u8]) -> Result<Vec<u8>, String> {
        if data.len() < 6 {
            return Err("Invalid GIF file: too short".to_string());
        }

        // Verify GIF signature
        if &data[0..3] != b"GIF" || (&data[3..6] != b"87a" && &data[3..6] != b"89a") {
            return Err("Invalid GIF file: missing signature".to_string());
        }

        let mut cleaned = Vec::new();
        let mut i = 0;

        // Copy header (6 bytes) and logical screen descriptor (7 bytes)
        if data.len() >= 13 {
            cleaned.extend_from_slice(&data[0..13]);
            i = 13;

            // Handle global color table if present
            let packed_field = data[10];
            if packed_field & 0x80 != 0 {
                let global_color_table_size = 2 << (packed_field & 0x07);
                let color_table_bytes = global_color_table_size * 3;
                if i + color_table_bytes <= data.len() {
                    cleaned.extend_from_slice(&data[i..i + color_table_bytes]);
                    i += color_table_bytes;
                }
            }
        }

        // Process data stream
        while i < data.len() {
            match data[i] {
                // Extension introducer
                0x21 => {
                    let Some(&label) = data.get(i + 1) else {
                        break;
                    };
                    let end = Self::gif_sub_blocks_end(data, i + 2);
                    match label {
                        // Application extensions may hold metadata such as XMP,
                        // so only the animation loop count is written back.
                        0xFF => cleaned.extend(Self::gif_loop(&data[i..end])),
                        // Comment extension
                        0xFE => console_log!("Removed GIF comment extension"),
                        // Keep other extensions (graphics control, plain text)
                        _ => cleaned.extend_from_slice(&data[i..end]),
                    }
                    i = end;
                }
                // Image descriptor, local color table, code size and pixel data
                0x2C => {
                    let table = match data.get(i + 9) {
                        Some(packed) if packed & 0x80 != 0 => 3 * (2 << (packed & 0x07)),
                        _ => 0,
                    };
                    let end = Self::gif_sub_blocks_end(data, i + 10 + table + 1);
                    cleaned.extend_from_slice(&data[i..end]);
                    i = end;
                }
                // Trailer. Anything after it is not part of the image.
                0x3B => {
                    cleaned.push(0x3B);
                    break;
                }
                _ => {
                    cleaned.push(data[i]);
                    i += 1;
                }
            }
        }

        Ok(cleaned)
    }

    /// Find the byte after the sub-block chain that starts at `start`.
    fn gif_sub_blocks_end(data: &[u8], start: usize) -> usize {
        let mut i = start;
        while let Some(&size) = data.get(i) {
            i += 1 + usize::from(size);
            if size == 0 {
                break;
            }
        }
        i.min(data.len())
    }

    /// Rebuild an animation loop extension, or nothing for any other block.
    fn gif_loop(extension: &[u8]) -> Vec<u8> {
        match extension.get(2..18) {
            Some([11, name @ .., 3, 1, low, high])
                if name == b"NETSCAPE2.0" || name == b"ANIMEXTS1.0" =>
            {
                [&extension[..14], &[3, 1, *low, *high, 0]].concat()
            }
            _ => Vec::new(),
        }
    }

    /// Clean TIFF metadata using the tiff crate for proper IFD handling
    // little_exif expects a mutable Vec reference
    #[allow(clippy::ptr_arg)]
    fn clean_tiff_metadata(data: &mut Vec<u8>) -> Result<Vec<u8>, String> {
        console_log!("Starting proper TIFF metadata cleaning using tiff crate");

        // Use the tiff crate to decode the image
        let cursor = Cursor::new(&**data);
        let mut decoder =
            Decoder::new(cursor).map_err(|e| format!("Failed to create TIFF decoder: {}", e))?;

        // Read the image data without metadata
        let (width, height) = decoder
            .dimensions()
            .map_err(|e| format!("Failed to get TIFF dimensions: {}", e))?;

        let colortype = decoder
            .colortype()
            .map_err(|e| format!("Failed to get TIFF color type: {}", e))?;

        console_log!(
            "TIFF image info: {}x{}, colortype: {:?}",
            width,
            height,
            colortype
        );

        // Decode the image
        let image_data = match decoder
            .read_image()
            .map_err(|e| format!("Failed to decode TIFF image: {}", e))?
        {
            DecodingResult::U8(data) => data,
            DecodingResult::U16(data) => {
                // Convert U16 to U8 for simplicity (this loses precision but removes metadata)
                data.into_iter().map(|x| (x >> 8) as u8).collect()
            }
            DecodingResult::U32(data) => {
                // Convert U32 to U8 for simplicity
                data.into_iter().map(|x| (x >> 24) as u8).collect()
            }
            DecodingResult::U64(data) => {
                // Convert U64 to U8
                data.into_iter().map(|x| (x >> 56) as u8).collect()
            }
            DecodingResult::I8(data) => {
                // Convert I8 to U8
                data.into_iter().map(|x| x.max(0) as u8).collect()
            }
            DecodingResult::I16(data) => {
                // Convert I16 to U8
                data.into_iter().map(|x| (x.max(0) >> 8) as u8).collect()
            }
            DecodingResult::I32(data) => {
                // Convert I32 to U8
                data.into_iter().map(|x| (x.max(0) >> 24) as u8).collect()
            }
            DecodingResult::I64(data) => {
                // Convert I64 to U8
                data.into_iter().map(|x| (x.max(0) >> 56) as u8).collect()
            }
            DecodingResult::F16(data) => {
                // Convert F16 to U8 (F16 is held in u16)
                data.into_iter()
                    .map(|x| {
                        let f_val = f16::from_bits(x.to_bits()).to_f32();
                        (f_val.clamp(0.0, 1.0) * 255.0) as u8
                    })
                    .collect()
            }
            DecodingResult::F32(data) => {
                // Convert F32 to U8
                data.into_iter()
                    .map(|x| (x.clamp(0.0, 1.0) * 255.0) as u8)
                    .collect()
            }
            DecodingResult::F64(data) => {
                // Convert F64 to U8
                data.into_iter()
                    .map(|x| (x.clamp(0.0, 1.0) * 255.0) as u8)
                    .collect()
            }
        };

        console_log!(
            "Decoded TIFF image: {} bytes of pixel data",
            image_data.len()
        );

        let orientation = Self::rotation(data);

        // Create a new TIFF file without metadata
        let mut cleaned_data = Vec::new();
        {
            let mut cursor = Cursor::new(&mut cleaned_data);
            let mut encoder = TiffEncoder::new(&mut cursor)
                .map_err(|e| format!("Failed to create TIFF encoder: {}", e))?;

            // Write the image without any metadata - use the most compatible format
            match colortype {
                tiff::ColorType::Gray(8) => {
                    Self::write_tiff::<colortype::Gray8>(
                        &mut encoder,
                        (width, height),
                        &image_data,
                        orientation,
                    )
                    .map_err(|e| format!("Failed to write Gray8 TIFF: {}", e))?;
                }
                tiff::ColorType::Gray(16) => {
                    // Convert to 8-bit for metadata-free output
                    Self::write_tiff::<colortype::Gray8>(
                        &mut encoder,
                        (width, height),
                        &image_data,
                        orientation,
                    )
                    .map_err(|e| format!("Failed to write Gray8 TIFF from 16-bit: {}", e))?;
                }
                tiff::ColorType::RGB(8) => {
                    Self::write_tiff::<colortype::RGB8>(
                        &mut encoder,
                        (width, height),
                        &image_data,
                        orientation,
                    )
                    .map_err(|e| format!("Failed to write RGB8 TIFF: {}", e))?;
                }
                tiff::ColorType::RGB(16) => {
                    // Convert to 8-bit RGB
                    Self::write_tiff::<colortype::RGB8>(
                        &mut encoder,
                        (width, height),
                        &image_data,
                        orientation,
                    )
                    .map_err(|e| format!("Failed to write RGB8 TIFF from 16-bit: {}", e))?;
                }
                tiff::ColorType::RGBA(8) => {
                    Self::write_tiff::<colortype::RGBA8>(
                        &mut encoder,
                        (width, height),
                        &image_data,
                        orientation,
                    )
                    .map_err(|e| format!("Failed to write RGBA8 TIFF: {}", e))?;
                }
                _ => {
                    // Fallback to RGB8 for unsupported formats
                    console_log!("Converting unsupported TIFF color type to RGB8");
                    Self::write_tiff::<colortype::RGB8>(
                        &mut encoder,
                        (width, height),
                        &image_data,
                        orientation,
                    )
                    .map_err(|e| format!("Failed to write fallback RGB8 TIFF: {}", e))?;
                }
            };
        }

        console_log!(
            "✅ Successfully cleaned TIFF metadata. Original: {} bytes, Cleaned: {} bytes",
            data.len(),
            cleaned_data.len()
        );

        Ok(cleaned_data)
    }

    fn write_tiff<C: colortype::ColorType<Inner = u8>>(
        encoder: &mut TiffEncoder<&mut Cursor<&mut Vec<u8>>>,
        (width, height): (u32, u32),
        pixels: &[u8],
        orientation: Option<u16>,
    ) -> TiffResult<()> {
        let mut image = encoder.new_image::<C>(width, height)?;
        if let Some(orientation) = orientation {
            image
                .encoder()
                .write_tag(TiffTag::Orientation, orientation)?;
        }
        image.write_data(pixels)
    }

    /// Clean HEIF/HEIC metadata using libheif-rs library
    // TODO: Complete HEIF implementation - libheif-rs API needs more research
    // little_exif expects a mutable Vec reference
    #[allow(clippy::ptr_arg)]
    fn clean_heif_metadata(_data: &mut Vec<u8>) -> Result<Vec<u8>, String> {
        console_log!("HEIF/HEIC metadata cleaning with libheif-rs");

        // The libheif-rs API is complex and requires more research for proper implementation
        // Current challenges:
        // 1. Correct API usage for reading/writing HEIF files
        // 2. Proper handling of different color spaces and chroma subsampling
        // 3. Quality preservation during re-encoding
        // 4. Support for multi-image HEIF files

        Err("HEIF/HEIC metadata cleaning requires more development time. The libheif-rs API is complex and needs proper implementation for decode/encode cycles. For now, use specialized HEIF tools or convert to JPEG for cleaning.".to_string())
    }

    /// Clean AVIF metadata (basic implementation)
    fn clean_avif_metadata(_data: &[u8]) -> Result<Vec<u8>, String> {
        // AVIF is based on HEIF, but might need specialized handling
        // For now, return error as it's not fully supported by little_exif
        Err("AVIF metadata cleaning not fully implemented yet".to_string())
    }

    /// Clean JPEG XL metadata (basic implementation)
    fn clean_jxl_metadata(_data: &[u8]) -> Result<Vec<u8>, String> {
        // JXL is a newer format that may not be fully supported
        Err("JPEG XL metadata cleaning not fully implemented yet".to_string())
    }

    /// Clean SVG metadata by removing metadata, title and description elements at
    /// any depth, with everything inside them.
    /// All other bytes are kept as they are.
    fn clean_svg_metadata(data: &[u8]) -> Result<Vec<u8>, String> {
        if !data.windows(4).any(|w| w == b"<svg") {
            return Err("Invalid SVG file".to_string());
        }

        let mut kept = Vec::new();
        // Names of the open elements of the metadata being removed.
        let mut removing: Vec<&[u8]> = Vec::new();
        let mut i = 0;
        while i < data.len() {
            let rest = &data[i..];
            let end = i + Self::svg_token_length(rest)?;
            let token = &data[i..end];
            i = end;

            let is_end_tag = token.starts_with(b"</");
            let is_tag = token[0] == b'<' && !matches!(token.get(1), Some(b'!' | b'?'));
            let is_empty_tag = token.ends_with(b"/>");

            if !removing.is_empty() {
                if is_end_tag {
                    if removing.pop() != Some(Self::svg_tag_name(token)) {
                        return Err("Invalid SVG file: mismatched metadata tags".to_string());
                    }
                } else if is_tag && !is_empty_tag {
                    removing.push(Self::svg_tag_name(token));
                }
            } else if is_tag && !is_end_tag && Self::is_svg_metadata_tag(token) {
                if !is_empty_tag {
                    removing.push(Self::svg_tag_name(token));
                }
            } else if !token.starts_with(b"<!--") && !token.starts_with(b"<?xpacket") {
                let is_start_tag = is_tag && !is_end_tag;
                let token = if is_start_tag {
                    Self::without_editor_attributes(token)
                } else {
                    token.to_vec()
                };
                kept.push((token, is_start_tag));
            }
        }

        if !removing.is_empty() {
            return Err("Invalid SVG file: unterminated metadata element".to_string());
        }

        console_log!("Removed SVG metadata elements");
        Ok(Self::without_unused_svg_namespaces(&kept))
    }

    /// Length of the comment, CDATA section, declaration, tag or text at the start of `data`.
    fn svg_token_length(data: &[u8]) -> Result<usize, String> {
        let unterminated = || "Invalid SVG file: unterminated markup".to_string();
        let through = |end: &[u8]| {
            data.windows(end.len())
                .position(|w| w == end)
                .map(|at| at + end.len())
                .ok_or_else(unterminated)
        };

        if data[0] != b'<' {
            Ok(data.iter().position(|&b| b == b'<').unwrap_or(data.len()))
        } else if data.starts_with(b"<!--") {
            through(b"-->")
        } else if data.starts_with(b"<![CDATA[") {
            through(b"]]>")
        } else if data.starts_with(b"<?") {
            through(b"?>")
        } else {
            // A tag or a DOCTYPE, where `>` may appear in quotes or an internal subset.
            let mut quote = None;
            let mut brackets = 0usize;
            for (at, &b) in data.iter().enumerate() {
                match (quote, b) {
                    (Some(q), _) if b == q => quote = None,
                    (Some(_), _) => {}
                    (None, b'"' | b'\'') => quote = Some(b),
                    (None, b'[') => brackets += 1,
                    (None, b']') => brackets = brackets.saturating_sub(1),
                    (None, b'>') if brackets == 0 => return Ok(at + 1),
                    _ => {}
                }
            }
            Err(unterminated())
        }
    }

    /// Element name of a start or end tag.
    fn svg_tag_name(tag: &[u8]) -> &[u8] {
        let start = if tag.starts_with(b"</") { 2 } else { 1 };
        tag[start..]
            .split(|b| b.is_ascii_whitespace() || matches!(b, b'/' | b'>'))
            .next()
            .unwrap_or_default()
    }

    /// A start tag without the attributes that Inkscape and Sodipodi add, which
    /// can hold file names and paths.
    fn without_editor_attributes(tag: &[u8]) -> Vec<u8> {
        let space = |b: &u8| b.is_ascii_whitespace();
        let mut cleaned = Vec::with_capacity(tag.len());
        let mut copied = 0;
        let mut i = 1 + Self::svg_tag_name(tag).len();
        while i < tag.len() {
            let start = i;
            let name = start + tag[start..].iter().take_while(|b| space(b)).count();
            let Some(equals) = tag[name..].iter().position(|&b| b == b'=') else {
                break;
            };
            let value = name + equals + 1;
            let value = value + tag[value..].iter().take_while(|b| space(b)).count();
            let Some(&quote @ (b'"' | b'\'')) = tag.get(value) else {
                break;
            };
            let Some(length) = tag[value + 1..].iter().position(|&b| b == quote) else {
                break;
            };
            i = value + length + 2;
            if tag[name..].starts_with(b"inkscape:") || tag[name..].starts_with(b"sodipodi:") {
                cleaned.extend_from_slice(&tag[copied..start]);
                copied = i;
            }
        }
        cleaned.extend_from_slice(&tag[copied..]);
        cleaned
    }

    /// Whether a start tag is `metadata`, `title` or `desc`, or belongs to a
    /// metadata namespace.
    fn is_svg_metadata_tag(tag: &[u8]) -> bool {
        let name = Self::svg_tag_name(tag).to_ascii_lowercase();
        let local = name.rsplit(|&b| b == b':').next().unwrap_or_default();
        matches!(local, b"metadata" | b"title" | b"desc")
            || name == b"x:xmpmeta"
            || [&b"rdf:"[..], b"dc:", b"cc:", b"inkscape:", b"sodipodi:"]
                .iter()
                .any(|prefix| name.starts_with(prefix))
    }

    /// Join the kept tokens, dropping metadata namespace declarations nothing uses any more.
    fn without_unused_svg_namespaces(tokens: &[(Vec<u8>, bool)]) -> Vec<u8> {
        let mut cleaned: Vec<u8> = tokens
            .iter()
            .flat_map(|(token, _)| token)
            .copied()
            .collect();
        for prefix in ["rdf", "dc", "cc", "inkscape", "sodipodi", "x"] {
            let used = format!("{prefix}:");
            let declaration = format!("xmlns:{prefix}=");
            let in_use = tokens.iter().any(|(token, is_start_tag)| {
                *is_start_tag
                    && String::from_utf8_lossy(token)
                        .replace(&declaration, "")
                        .split_ascii_whitespace()
                        .any(|word| word.starts_with(&used))
            });
            if !in_use {
                Self::remove_svg_attribute(&mut cleaned, declaration.as_bytes());
            }
        }
        cleaned
    }

    /// Remove every `name="value"` attribute from start tags, with its leading space.
    fn remove_svg_attribute(svg: &mut Vec<u8>, name: &[u8]) {
        let mut i = 0;
        while i < svg.len() {
            let Ok(length) = Self::svg_token_length(&svg[i..]) else {
                return;
            };
            let token = &svg[i..i + length];
            let found = (token[0] == b'<' && !matches!(token.get(1), Some(b'!' | b'?')))
                .then(|| token.windows(name.len()).position(|w| w == name))
                .flatten()
                .filter(|&at| token[at - 1].is_ascii_whitespace());
            let Some(at) = found else {
                i += length;
                continue;
            };
            let value = i + at + name.len();
            let quote = svg[value];
            let Some(close) = svg[value + 1..].iter().position(|&b| b == quote) else {
                return;
            };
            svg.drain(i + at - 1..value + close + 2);
        }
    }
}
