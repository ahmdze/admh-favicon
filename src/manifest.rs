//! بناء ملف site.webmanifest ووسوم HTML الجاهزة للصق.

use serde_json::json;

/// يبني محتوى site.webmanifest بصيغة JSON منسقة، بأيقونتي 192 و512.
pub fn build_manifest() -> String {
    let manifest = json!({
        "icons": [
            { "src": "/icon-192.png", "sizes": "192x192", "type": "image/png" },
            { "src": "/icon-512.png", "sizes": "512x512", "type": "image/png" }
        ]
    });
    let mut text = serde_json::to_string_pretty(&manifest).unwrap_or_else(|_| "{}".to_string());
    text.push('\n');
    text
}

/// وسوم link الدقيقة للصقها في head، بمسارات من جذر الموقع.
pub fn html_tags() -> String {
    [
        r#"<link rel="icon" href="/favicon.ico" sizes="48x48">"#,
        r#"<link rel="icon" type="image/png" sizes="32x32" href="/favicon-32x32.png">"#,
        r#"<link rel="icon" type="image/png" sizes="16x16" href="/favicon-16x16.png">"#,
        r#"<link rel="apple-touch-icon" sizes="180x180" href="/apple-touch-icon.png">"#,
        r#"<link rel="manifest" href="/site.webmanifest">"#,
    ]
    .join("\n")
}
