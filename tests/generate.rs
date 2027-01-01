//! اختبارات دفعة الأسبوع الأول: توليد كامل من صورة مولّدة برمجياً،
//! وبنية ICO، وصحة manifest، وتكافؤ اللغات، ورفض الإدخال الفاسد.

use std::fs;
use std::path::{Path, PathBuf};

use admh_favicon::{generate, Lang, Locale};
use image::{GenericImageView, ImageBuffer, Rgba};

/// مجلد مؤقت فريد لكل اختبار، يُنظَّف عند الإسقاط.
struct TempDir(PathBuf);

impl TempDir {
    /// ينشئ مجلداً مؤقتاً باسم الاختبار وختم زمني فريد.
    fn new(label: &str) -> TempDir {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let path = std::env::temp_dir().join(format!("admh-favicon-{label}-{stamp}"));
        fs::create_dir_all(&path).expect("create temp dir");
        TempDir(path)
    }
}

impl Drop for TempDir {
    /// يحذف المجلد المؤقت ومحتوياته بعد الاختبار.
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// يولّد صورة مصدر مربعة برمجياً: تدرّج لوني بسيط بمقاس معطى.
fn make_source(path: &Path, size: u32) {
    let image = ImageBuffer::from_fn(size, size, |x, y| {
        Rgba([(x % 256) as u8, (y % 256) as u8, 128, 255])
    });
    image.save(path).expect("save source image");
}

/// يقرأ مقاس صورة PNG من القرص للتحقق من أبعاد المخرجات.
fn png_dimensions(path: &Path) -> (u32, u32) {
    image::open(path).expect("open generated png").dimensions()
}

#[test]
fn generate_produces_full_set_from_png() {
    let tmp = TempDir::new("full");
    let input = tmp.0.join("logo.png");
    let out = tmp.0.join("icons");
    make_source(&input, 512);

    let report = generate(&input, &out).expect("generate should succeed");

    assert_eq!(report.files.len(), 7);
    assert!(report.warnings.is_empty());
    for (name, size) in [
        ("favicon-16x16.png", 16),
        ("favicon-32x32.png", 32),
        ("apple-touch-icon.png", 180),
        ("icon-192.png", 192),
        ("icon-512.png", 512),
    ] {
        assert_eq!(png_dimensions(&out.join(name)), (size, size), "{name}");
    }
    assert!(out.join("favicon.ico").exists());
    assert!(out.join("site.webmanifest").exists());
    assert!(report
        .html_tags
        .contains(r#"rel="icon" href="/favicon.ico""#));
    assert!(report.html_tags.contains("apple-touch-icon"));
    assert!(report.html_tags.contains("site.webmanifest"));
}

#[test]
fn ico_structure_has_three_png_entries() {
    let tmp = TempDir::new("ico");
    let input = tmp.0.join("logo.png");
    let out = tmp.0.join("icons");
    make_source(&input, 512);
    generate(&input, &out).expect("generate should succeed");

    let ico = fs::read(out.join("favicon.ico")).expect("read ico");
    // ICONDIR: محجوز 0، نوع 1، عدد الصور 3.
    assert_eq!(&ico[0..2], &[0, 0]);
    assert_eq!(&ico[2..4], &[1, 0]);
    assert_eq!(&ico[4..6], &[3, 0]);

    let mut sizes = Vec::new();
    for i in 0..3 {
        let entry = 6 + i * 16;
        sizes.push(ico[entry] as u32);
        assert_eq!(ico[entry], ico[entry + 1], "entry {i} must be square");
        let len = u32::from_le_bytes(ico[entry + 8..entry + 12].try_into().unwrap()) as usize;
        let offset = u32::from_le_bytes(ico[entry + 12..entry + 16].try_into().unwrap()) as usize;
        assert!(offset + len <= ico.len(), "entry {i} data inside file");
        // كل صورة مضمّنة PNG حقيقية بتوقيعها المعروف.
        assert_eq!(
            &ico[offset..offset + 8],
            b"\x89PNG\r\n\x1a\n",
            "entry {i} png"
        );
    }
    assert_eq!(sizes, vec![16, 32, 48]);
}

#[test]
fn manifest_is_valid_json_with_two_icons() {
    let tmp = TempDir::new("manifest");
    let input = tmp.0.join("logo.png");
    let out = tmp.0.join("icons");
    make_source(&input, 512);
    generate(&input, &out).expect("generate should succeed");

    let text = fs::read_to_string(out.join("site.webmanifest")).expect("read manifest");
    let value: serde_json::Value = serde_json::from_str(&text).expect("manifest parses");
    let icons = value["icons"].as_array().expect("icons array");
    assert_eq!(icons.len(), 2);
    assert_eq!(icons[0]["sizes"], "192x192");
    assert_eq!(icons[1]["sizes"], "512x512");
}

#[test]
fn generate_accepts_jpeg_and_crops_non_square() {
    let tmp = TempDir::new("jpeg");
    let input = tmp.0.join("logo.jpg");
    let out = tmp.0.join("icons");
    let image = ImageBuffer::from_fn(600, 400, |_, _| image::Rgb([200u8, 120, 40]));
    image.save(&input).expect("save jpeg source");

    let report = generate(&input, &out).expect("jpeg generate should succeed");
    assert!(report.warnings.contains(&"warn_cropped".to_string()));
    assert_eq!(png_dimensions(&out.join("icon-512.png")), (512, 512));
}

#[test]
fn generate_rejects_missing_and_invalid_input() {
    let tmp = TempDir::new("invalid");
    let out = tmp.0.join("icons");

    let missing = tmp.0.join("nope.png");
    assert!(generate(&missing, &out).is_err(), "missing file must fail");

    let bogus = tmp.0.join("bogus.png");
    fs::write(&bogus, b"this is not an image at all").expect("write bogus");
    assert!(generate(&bogus, &out).is_err(), "non-image must fail");
}

#[test]
fn locale_keys_match_between_english_and_arabic() {
    let en = Locale::load(Lang::En);
    let ar = Locale::load(Lang::Ar);
    assert_eq!(en.keys(), ar.keys(), "locale key sets must be identical");
    assert!(!en.keys().is_empty());
    for key in en.keys() {
        assert_ne!(en.t(&key), key, "en message {key} must exist");
        assert_ne!(ar.t(&key), key, "ar message {key} must exist");
        assert!(!en.t(&key).trim().is_empty(), "en message {key} non-empty");
        assert!(!ar.t(&key).trim().is_empty(), "ar message {key} non-empty");
    }
}
