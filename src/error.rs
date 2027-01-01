//! أخطاء النواة بصيغة منظمة، وقشرة CLI تترجمها حسب لغة الواجهة.

use std::fmt;
use std::path::PathBuf;

/// خطأ من نواة الأداة، يحمل ما يكفي لرسالة واضحة للمستخدم.
#[derive(Debug)]
pub enum Error {
    /// ملف الإدخال غير موجود أو لا يُقرأ.
    InputUnreadable { path: PathBuf, reason: String },
    /// ملف الإدخال موجود لكنه ليس صورة مدعومة.
    InputNotImage { path: PathBuf, reason: String },
    /// فشل كتابة ملف مخرجات.
    WriteFailed { path: PathBuf, reason: String },
}

impl fmt::Display for Error {
    /// صيغة إنجليزية احتياطية للسجلات؛ رسائل المستخدم تمر بالترجمة.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InputUnreadable { path, reason } => {
                write!(f, "cannot read input {}: {reason}", path.display())
            }
            Error::InputNotImage { path, reason } => {
                write!(
                    f,
                    "input {} is not a supported image: {reason}",
                    path.display()
                )
            }
            Error::WriteFailed { path, reason } => {
                write!(f, "cannot write {}: {reason}", path.display())
            }
        }
    }
}

impl std::error::Error for Error {}
