//! Values and tag names as the EXIF parser really produces them.

use image_metadata_extractor::exif_core::extract_exif_data;
use image_metadata_extractor::export::*;
use image_metadata_extractor::preferences::ExportProfile;
use image_metadata_extractor::types::ImageData;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// A TIFF block with a Make, a CameraOwnerName and an ISO speed.
fn parsed() -> HashMap<String, String> {
    let mut tiff = b"II*\0\x08\0\0\0\x02\0".to_vec();
    tiff.extend_from_slice(b"\x0f\x01\x02\0\x09\0\0\0\x26\0\0\0");
    tiff.extend_from_slice(b"\x69\x87\x04\0\x01\0\0\0\x30\0\0\0");
    tiff.extend_from_slice(b"\0\0\0\0AuditCam\0\0");
    tiff.extend_from_slice(b"\x02\0\x27\x88\x03\0\x01\0\0\0\x90\x01\0\0");
    tiff.extend_from_slice(b"\x30\xa4\x02\0\x0d\0\0\0\x4e\0\0\0\0\0\0\0Owner Person\0");
    extract_exif_data(&tiff).0
}

fn image(exif_data: HashMap<String, String>) -> ImageData {
    ImageData {
        name: "a.jpg".to_string(),
        size: 100,
        mime_type: "image/jpeg".to_string(),
        data_url: String::new(),
        width: None,
        height: None,
        exif_data,
        gps_coords: None,
        sha256_hash: None,
    }
}

#[test]
fn text_values_are_not_wrapped_in_quotes() {
    let exif = parsed();
    assert_eq!(exif["Make"], "AuditCam");
    assert_eq!(exif["CameraOwnerName"], "Owner Person");
}

#[test]
fn the_owner_name_is_reported_as_sensitive() {
    let risk = image(parsed()).calculate_privacy_risk();
    assert!(
        risk.sensitive_fields
            .contains(&"Owner/Artist Name".to_string())
    );
}

#[test]
fn profiles_that_ask_for_iso_export_it() {
    let exif = parsed();
    for profile in ExportProfile::get_presets() {
        if ["Journalism", "Research/Technical"].contains(&profile.name.as_str()) {
            let kept = image(exif.clone()).filter_metadata(&profile.selected_fields, true, false);
            assert_eq!(
                kept.exif_data["PhotographicSensitivity"], "400",
                "{}",
                profile.name
            );
        }
    }
}

#[test]
fn excluded_file_info_leaves_no_blank_rows() {
    let data = image(parsed()).filter_metadata(&HashSet::new(), false, true);
    for export in [
        generate_csv,
        generate_txt,
        generate_md,
        generate_yaml,
        generate_xml,
    ] {
        let out = export(&data).to_lowercase();
        for label in [
            "filename",
            "file size",
            "name:",
            "size:",
            "<name>",
            "<size>",
            "0.0 b",
        ] {
            assert!(!out.contains(label), "{label} in {out}");
        }
    }
    let items = [Rc::new(data)];
    assert!(!generate_csv_batch(&items).contains("0.0 B"));
    assert!(!generate_txt_batch(&items).contains("# \n"));
}
