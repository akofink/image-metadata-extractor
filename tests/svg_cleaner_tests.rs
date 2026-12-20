//! SVG cleaning drops comments and editor data along with metadata.

use image_metadata_extractor::binary_cleaner::BinaryCleaner;

fn clean(svg: &str) -> String {
    String::from_utf8(BinaryCleaner::clean_metadata(svg.as_bytes(), "svg").unwrap()).unwrap()
}

#[test]
fn drops_comments_xmp_packets_and_editor_data() {
    let cleaned = clean(concat!(
        "<?xml version=\"1.0\"?>\n",
        "<!-- SECRET-COMMENT -->\n",
        "<svg xmlns=\"http://www.w3.org/2000/svg\" ",
        "xmlns:sodipodi=\"http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd\" ",
        "xmlns:inkscape=\"http://www.inkscape.org/namespaces/inkscape\" ",
        "sodipodi:docname=\"SECRET-NAME.svg\" inkscape:export-filename='/home/SECRET/a.png'>",
        "<sodipodi:namedview id=\"v\"><inkscape:page x=\"SECRET\"/></sodipodi:namedview>",
        "<?xpacket begin=\"\" id=\"SECRET-PACKET\"?>",
        "<x:xmpmeta xmlns:x=\"adobe:ns:meta/\"><x:creator>SECRET-XMP</x:creator></x:xmpmeta>",
        "<?xpacket end=\"w\"?>",
        "<g inkscape:label=\"SECRET-LAYER\" id=\"g\"><rect width=\"1\" height=\"1\"/></g>",
        "</svg>",
    ));

    assert!(!cleaned.contains("SECRET"), "{cleaned}");
    assert!(
        !cleaned.contains("inkscape") && !cleaned.contains("sodipodi"),
        "{cleaned}"
    );
    assert!(cleaned.contains("<g id=\"g\"><rect width=\"1\" height=\"1\"/></g></svg>"));
}

#[test]
fn keeps_text_that_only_looks_like_editor_data() {
    let svg = concat!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" role=\"img\" aria-label=\"Chart\">",
        "<style><![CDATA[/* <!-- kept --> <title> */]]></style>",
        "<text data-note=\"inkscape:label='x'\">sodipodi:docname &lt;desc&gt;</text></svg>",
    );
    assert_eq!(clean(svg), svg);
}

#[test]
fn drops_titles_and_descriptions_at_any_depth() {
    let cleaned = clean(concat!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:s=\"http://www.w3.org/2000/svg\">",
        "<title>SECRET-FILE.svg</title><desc>SECRET <tspan>SECRET</tspan></desc>",
        "<g role=\"img\" aria-label=\"kept\"><title id=\"t\"><![CDATA[SECRET]]></title>",
        "<g><s:desc>SECRET</s:desc><rect width=\"1\" height=\"1\"><title>SECRET</title></rect></g>",
        "<title/></g></svg>",
    ));

    assert_eq!(
        cleaned,
        concat!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:s=\"http://www.w3.org/2000/svg\">",
            "<g role=\"img\" aria-label=\"kept\"><g><rect width=\"1\" height=\"1\"></rect></g></g></svg>",
        )
    );
}
