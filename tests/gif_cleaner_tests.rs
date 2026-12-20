//! GIF cleaning keeps the animation loop and drops every comment.

use image_metadata_extractor::binary_cleaner::BinaryCleaner;

const FRAME: &[u8] = b"\x21\xf9\x04\0\x0a\0\0\0\x2c\0\0\0\0\x01\0\x01\0\0\x02\x02\x44\x01\0";
const HEADER: &[u8] = b"GIF89a\x01\0\x01\0\x80\0\0\0\0\0\xff\xff\xff";
const LOOP: &[u8] = b"\x21\xff\x0bNETSCAPE2.0\x03\x01\0\0\0";

fn comment(text: &[u8]) -> Vec<u8> {
    [&[0x21, 0xFE, text.len() as u8], text, &[0]].concat()
}

#[test]
fn keeps_the_loop_and_drops_comments_between_and_after_frames() {
    let gif = [
        HEADER,
        LOOP,
        &comment(b"SECRET-FIRST"),
        FRAME,
        &comment(b"SECRET-LATE"),
        FRAME,
        &comment(b"SECRET-LAST"),
        b";SECRET-TRAILER",
    ]
    .concat();

    let cleaned = BinaryCleaner::clean_metadata(&gif, "gif").unwrap();

    assert_eq!(cleaned, [HEADER, LOOP, FRAME, FRAME, b";"].concat());
}

#[test]
fn drops_data_hidden_in_the_loop_extension() {
    let padded = b"\x21\xff\x0bNETSCAPE2.0\x03\x01\x05\0\x06SECRET\0";
    let gif = [HEADER, padded, FRAME, b";"].concat();

    let cleaned = BinaryCleaner::clean_metadata(&gif, "gif").unwrap();

    let looped = b"\x21\xff\x0bNETSCAPE2.0\x03\x01\x05\0\0";
    assert_eq!(cleaned, [HEADER, looped, FRAME, b";"].concat());
}

#[test]
fn survives_truncated_files() {
    let gif = [HEADER, LOOP, FRAME, b";"].concat();
    for length in 6..gif.len() {
        BinaryCleaner::clean_metadata(&gif[..length], "gif").unwrap();
    }
}
