//! لغات الواجهة: ملف JSON واحد لكل لغة بمفاتيح متماثلة،
//! فإضافة لغة جديدة ملف واحد جديد واختبار التكافؤ يحرسها.

use std::collections::BTreeMap;

/// لغة واجهة مدعومة.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Ar,
}

impl Lang {
    /// يحوّل رمز اللغة من سطر الأوامر إلى لغة، أو None إن لم يُعرف.
    pub fn from_code(code: &str) -> Option<Lang> {
        match code {
            "en" => Some(Lang::En),
            "ar" => Some(Lang::Ar),
            _ => None,
        }
    }

    /// رمز اللغة كما يظهر للمستخدم.
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ar => "ar",
        }
    }
}

/// رسائل لغة واحدة محمّلة من ملفها المضمّن في البناء.
pub struct Locale {
    messages: BTreeMap<String, String>,
}

impl Locale {
    /// يحمّل رسائل اللغة المطلوبة من ملف JSON المضمّن.
    pub fn load(lang: Lang) -> Locale {
        let raw = match lang {
            Lang::En => include_str!("en.json"),
            Lang::Ar => include_str!("ar.json"),
        };
        let messages = serde_json::from_str(raw).unwrap_or_default();
        Locale { messages }
    }

    /// يجلب رسالة بمفتاحها، ويعيد المفتاح نفسه إن غابت (لا يحدث مع
    /// اختبار التكافؤ، لكنه يمنع الانهيار إن حدث).
    pub fn t(&self, key: &str) -> String {
        self.messages
            .get(key)
            .cloned()
            .unwrap_or_else(|| key.to_string())
    }

    /// كل مفاتيح هذه اللغة مرتبة، لاختبار تكافؤ المفاتيح بين اللغات.
    pub fn keys(&self) -> Vec<String> {
        self.messages.keys().cloned().collect()
    }
}
