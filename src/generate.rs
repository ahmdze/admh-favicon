//! أمر generate: من صورة مصدر واحدة إلى مجموعة الأيقونات كاملة،
//! أوفلاين تماماً بلا أي لمس للشبكة.

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use image::{DynamicImage, GenericImageView, ImageFormat};
use serde::Serialize;

use crate::error::Error;
use crate::ico::{build_ico, IcoEntry};
use crate::manifest::{build_manifest, html_tags};

/// مقاسات PNG المنفردة وأسماء ملفاتها، كما يعد بها README.
const PNG_OUTPUTS: [(&str, u32); 5] = [
    ("favicon-16x16.png", 16),
    ("favicon-32x32.png", 32),
    ("apple-touch-icon.png", 180),
    ("icon-192.png", 192),
    ("icon-512.png", 512),
];

/// مقاسات الصور داخل favicon.ico.
const ICO_SIZES: [u32; 3] = [16, 32, 48];

/// ملف واحد وُلّد، باسمه ومقاسه وحجمه بالبايت.
#[derive(Debug, Clone, Serialize)]
pub struct GeneratedFile {
    pub name: String,
    pub path: String,
    pub width: u32,
    pub height: u32,
    pub size_bytes: u64,
}

/// تقرير توليد كامل: الملفات والوسوم والتحذيرات، جاهز للعرض أو JSON.
#[derive(Debug, Clone, Serialize)]
pub struct GenerateReport {
    pub input: String,
    pub out_dir: String,
    pub files: Vec<GeneratedFile>,
    pub html_tags: String,
    /// مفاتيح تحذيرات تترجمها قشرة CLI، مثل warn_cropped.
    pub warnings: Vec<String>,
    /// مقاس الصورة المصدر بعد القص إلى مربع، لرسالة warn_small_source.
    pub source_size: u32,
}

/// يولّد مجموعة الأيقونات من صورة مصدر إلى مجلد المخرجات،
/// وينشئ المجلد إن لم يوجد، ويعيد تقريراً بما كُتب فعلاً.
pub fn generate(input: &Path, out_dir: &Path) -> Result<GenerateReport, Error> {
    let source = load_source(input)?;
    let (square, cropped) = crop_to_square(source);
    let source_size = square.width();

    let mut warnings = Vec::new();
    if cropped {
        warnings.push("warn_cropped".to_string());
    }
    if source_size < 512 {
        warnings.push("warn_small_source".to_string());
    }

    fs::create_dir_all(out_dir).map_err(|e| Error::WriteFailed {
        path: out_dir.to_path_buf(),
        reason: e.to_string(),
    })?;

    let mut files = Vec::new();

    // favicon.ico الحقيقية بمقاساتها الثلاثة.
    let ico_pngs: Vec<(u32, Vec<u8>)> = ICO_SIZES
        .iter()
        .map(|&size| encode_png(&square, size))
        .collect::<Result<_, _>>()?;
    let entries: Vec<IcoEntry<'_>> = ico_pngs
        .iter()
        .map(|(size, png)| IcoEntry { size: *size, png })
        .collect();
    let ico_bytes = build_ico(&entries);
    files.push(write_output(out_dir, "favicon.ico", &ico_bytes, 48, 48)?);

    // ملفات PNG المنفردة.
    for (name, size) in PNG_OUTPUTS {
        let (_, png) = encode_png(&square, size)?;
        files.push(write_output(out_dir, name, &png, size, size)?);
    }

    // ملف manifest.
    let manifest = build_manifest();
    files.push(write_output(
        out_dir,
        "site.webmanifest",
        manifest.as_bytes(),
        0,
        0,
    )?);

    Ok(GenerateReport {
        input: input.display().to_string(),
        out_dir: out_dir.display().to_string(),
        files,
        html_tags: html_tags(),
        warnings,
        source_size,
    })
}

/// يقرأ الصورة المصدر من القرص ويفكّها، مفرّقاً بين تعذّر القراءة
/// وكون الملف ليس صورة مدعومة.
fn load_source(input: &Path) -> Result<DynamicImage, Error> {
    let bytes = fs::read(input).map_err(|e| Error::InputUnreadable {
        path: input.to_path_buf(),
        reason: e.to_string(),
    })?;
    image::load_from_memory(&bytes).map_err(|e| Error::InputNotImage {
        path: input.to_path_buf(),
        reason: e.to_string(),
    })
}

/// يقص الصورة من المنتصف إلى مربع إن لم تكن مربعة،
/// ويعيد علماً يخبر هل حدث قص فعلاً.
fn crop_to_square(image: DynamicImage) -> (DynamicImage, bool) {
    let (width, height) = image.dimensions();
    if width == height {
        return (image, false);
    }
    let side = width.min(height);
    let x = (width - side) / 2;
    let y = (height - side) / 2;
    (image.crop_imm(x, y, side, side), true)
}

/// يغيّر مقاس الصورة إلى مربع بالمقاس المطلوب ويرمّزه PNG في الذاكرة.
fn encode_png(square: &DynamicImage, size: u32) -> Result<(u32, Vec<u8>), Error> {
    let resized = square.resize_exact(size, size, image::imageops::FilterType::Lanczos3);
    let mut png = Vec::new();
    resized
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .map_err(|e| Error::WriteFailed {
            path: PathBuf::from(format!("{size}x{size}.png")),
            reason: e.to_string(),
        })?;
    Ok((size, png))
}

/// يكتب ملف مخرجات واحداً ويعيد سجلّه في التقرير.
fn write_output(
    out_dir: &Path,
    name: &str,
    bytes: &[u8],
    width: u32,
    height: u32,
) -> Result<GeneratedFile, Error> {
    let path = out_dir.join(name);
    fs::write(&path, bytes).map_err(|e| Error::WriteFailed {
        path: path.clone(),
        reason: e.to_string(),
    })?;
    Ok(GeneratedFile {
        name: name.to_string(),
        path: path.display().to_string(),
        width,
        height,
        size_bytes: bytes.len() as u64,
    })
}
