//! كتابة ملف ICO حقيقي متعدد المقاسات يدوياً، بصور PNG مضمّنة
//! (الصيغة القياسية منذ Windows Vista وتقبلها المتصفحات الحديثة).

/// صورة PNG واحدة داخل ملف ICO، بمقاسها المربع.
pub struct IcoEntry<'a> {
    /// طول ضلع الصورة بالبكسل (16 أو 32 أو 48 عندنا).
    pub size: u32,
    /// بايتات PNG الكاملة لهذا المقاس.
    pub png: &'a [u8],
}

/// يبني بايتات ملف ICO من مداخل PNG: ترويسة ICONDIR ثم جدول مداخل
/// ثم بيانات الصور متتالية، وكل الإزاحات محسوبة من بداية الملف.
pub fn build_ico(entries: &[IcoEntry<'_>]) -> Vec<u8> {
    const HEADER_LEN: usize = 6;
    const ENTRY_LEN: usize = 16;
    let data_start = HEADER_LEN + ENTRY_LEN * entries.len();
    let total: usize = data_start + entries.iter().map(|e| e.png.len()).sum::<usize>();
    let mut out = Vec::with_capacity(total);

    // ICONDIR: محجوز 0، نوع 1 (أيقونة)، عدد الصور.
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());

    let mut offset = data_start;
    for entry in entries {
        // المقاس 256 يُكتب 0 في الصيغة؛ مقاساتنا أصغر دائماً.
        let dim = if entry.size >= 256 {
            0
        } else {
            entry.size as u8
        };
        out.push(dim); // العرض
        out.push(dim); // الارتفاع
        out.push(0); // ألوان لوحة الألوان: لا لوحة
        out.push(0); // محجوز
        out.extend_from_slice(&1u16.to_le_bytes()); // مستويات اللون
        out.extend_from_slice(&32u16.to_le_bytes()); // بت لكل بكسل
        out.extend_from_slice(&(entry.png.len() as u32).to_le_bytes());
        out.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += entry.png.len();
    }
    for entry in entries {
        out.extend_from_slice(entry.png);
    }
    out
}
