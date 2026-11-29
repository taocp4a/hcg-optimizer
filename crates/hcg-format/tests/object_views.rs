use std::path::Path;

fn sample(name: &str) -> Vec<u8> {
    std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../project/samples")
            .join(name),
    )
    .unwrap()
}

#[test]
fn borrowed_views_preserve_original_byte_ranges_and_writes() {
    let data = sample("v03_textAB.hcg");
    let file = hcg_format::parse(&data).unwrap();
    let object = file.objects().next().unwrap();
    assert_eq!(object.record.len(), 0xF8);
    assert_eq!(&object.record[0x1C..0x20], &6_i32.to_le_bytes());
    assert_eq!(object.text_utf16, b"A\0B\0");
    assert!(object.font_utf16.is_empty());
    assert_eq!(&object.rich_text.unwrap()[..8], b"\x02\0\0\0A\0B\0");
    assert_eq!((object.page, object.layer, object.object), (Some(0), 0, 0));
    assert_eq!(&data[object.offset..object.offset + 0xF8], object.record);
    assert_eq!(file.to_bytes(), data);
}

#[test]
fn global_objects_embedded_images_and_page_metadata_are_readable() {
    let data = sample("speedtest.hcg");
    let file = hcg_format::parse(&data).unwrap();
    assert_eq!(file.objects().next().unwrap().page, None);
    assert_eq!(
        file.objects().count(),
        file.global_object_count() + file.pages().map(|page| page.object_count).sum::<usize>()
    );
    let data = sample("i05_embedded_png.hcg");
    let file = hcg_format::parse(&data).unwrap();
    let image = &file.images()[0];
    assert!(
        file.embedded_image(image.slot)
            .unwrap()
            .starts_with(b"\x89PNG\r\n\x1a\n")
    );
    let data = sample("p5_auto_5s_L2R.hcg");
    let file = hcg_format::parse(&data).unwrap();
    assert!(file.pages().next().unwrap().auto_advance);
    assert_eq!(file.pages().next().unwrap().layer_count, 1);
}

#[test]
fn points_sequence_timing_and_auto_advance_are_borrowed_without_rewriting() {
    for name in [
        "s03_line_t2_rel.hcg",
        "i04_sequence3.hcg",
        "p5_auto_5s_L2R.hcg",
    ] {
        let bytes = sample(name);
        let file = hcg_format::parse(&bytes).unwrap();
        if name.starts_with("s03") {
            let object = file.objects().next().unwrap();
            assert_eq!(object.points.len(), 24);
            assert_eq!(&object.points[4..8], &(-300_i32).to_le_bytes());
        } else if name.starts_with("i04") {
            let object = file.objects().next().unwrap();
            assert_eq!(&object.sequence_settings[..4], &300_i32.to_le_bytes());
            assert_eq!(object.sequence_images, 3);
        } else {
            assert_eq!(file.pages().next().unwrap().advance_seconds, 5);
        }
        assert_eq!(file.to_bytes(), bytes);
    }
}
