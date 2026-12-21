#![cfg(target_arch = "wasm32")]

use image_metadata_extractor::components::metadata_display::MetadataDisplay;
use image_metadata_extractor::types::{ImageData, Theme};
use std::collections::{HashMap, HashSet};
use wasm_bindgen_test::*;
use yew::prelude::*;

wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

fn image(name: &str, exif: &[(&str, &str)]) -> ImageData {
    ImageData {
        name: name.to_string(),
        size: 1,
        mime_type: "image/jpeg".to_string(),
        data_url: String::new(),
        width: None,
        height: None,
        exif_data: exif
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<HashMap<_, _>>(),
        gps_coords: None,
        sha256_hash: None,
    }
}

/// Shows a photo with metadata, then, once rendered, a photo without any.
#[function_component(Switcher)]
fn switcher() -> Html {
    let data = use_state(|| image("a.jpg", &[("Make", "Camera")]));
    {
        let data = data.clone();
        use_effect_with((), move |_| data.set(image("b.jpg", &[])));
    }
    html! {
        <MetadataDisplay
            image_data={(*data).clone()}
            selected_metadata={HashSet::<String>::new()}
            show_explanations={false}
            on_metadata_selection_change={Callback::noop()}
            on_toggle_explanations={Callback::noop()}
            theme={Theme::Light}
        />
    }
}

/// Yew checks, in debug builds, that a component calls the same hooks on every
/// render. A panic there stops all later rendering, so the page would not update.
#[wasm_bindgen_test]
async fn metadata_display_survives_a_photo_without_metadata() {
    let root = gloo::utils::document().create_element("div").unwrap();
    gloo::utils::body().append_child(&root).unwrap();
    yew::Renderer::<Switcher>::with_root(root.clone()).render();
    gloo::timers::future::TimeoutFuture::new(300).await;
    let html = root.inner_html();
    assert!(
        html.contains("No metadata found in this file"),
        "the second photo was not shown: {html}"
    );
}
