//! قشرة CLI رقيقة فوق نواة admh_favicon: تحليل الأوامر والخيارات،
//! وترجمة الرسائل، ورموز الخروج. المنطق كله في المكتبة.
#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

use admh_favicon::{generate, Error, GenerateReport, Lang, Locale};

/// رمز خروج خطأ الاستخدام أو الإدخال، كما يعد به README.
const EXIT_USAGE: u8 = 2;

/// نقطة الدخول: تمرّر الوسائط وتحوّل النتيجة إلى رمز خروج.
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    ExitCode::from(run(&args))
}

/// يشغّل الأمر المطلوب ويعيد رمز الخروج: 0 نجاح، 2 خطأ استخدام/إدخال.
fn run(args: &[String]) -> u8 {
    let lang = scan_lang(args);
    let locale = Locale::load(lang);

    let Some(command) = args.first() else {
        eprintln!("{}", help_text(&locale));
        return EXIT_USAGE;
    };

    match command.as_str() {
        "-h" | "--help" | "help" => {
            println!("{}", help_text(&locale));
            0
        }
        "-V" | "--version" | "version" => {
            println!("admh-favicon {}", env!("CARGO_PKG_VERSION"));
            0
        }
        "generate" => run_generate(&args[1..], &locale),
        "check" => {
            // فحص المواقع الحية دفعة الأسبوع الثاني؛ لا ادعاء بعملها الآن.
            eprintln!("{}", locale.t("check_coming_soon"));
            EXIT_USAGE
        }
        other => {
            eprintln!("{}", fill(&locale.t("err_unknown_command"), "name", other));
            eprintln!("{}", locale.t("usage"));
            EXIT_USAGE
        }
    }
}

/// خيارات أمر generate بعد تحليلها.
struct GenerateOptions {
    input: PathBuf,
    out_dir: PathBuf,
    json: bool,
}

/// يحلّل وسائط generate وينفّذه ويعرض النتيجة نصاً أو JSON.
fn run_generate(args: &[String], locale: &Locale) -> u8 {
    let options = match parse_generate(args, locale) {
        Ok(options) => options,
        Err(message) => {
            eprintln!("{message}");
            return EXIT_USAGE;
        }
    };

    match generate(&options.input, &options.out_dir) {
        Ok(report) => {
            print_report(&report, locale, options.json);
            0
        }
        Err(error) => {
            let message = error_message(&error, locale);
            if options.json {
                eprintln!("{}", serde_json::json!({ "error": message }));
            } else {
                eprintln!("{message}");
            }
            EXIT_USAGE
        }
    }
}

/// يحلّل وسائط generate: مدخل واحد وخيارات --out و--lang و--json.
fn parse_generate(args: &[String], locale: &Locale) -> Result<GenerateOptions, String> {
    let mut input: Option<PathBuf> = None;
    let mut out_dir = PathBuf::from("./icons");
    let mut json = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                out_dir = PathBuf::from(next_value(args, &mut i, "--out", locale)?);
            }
            "--lang" => {
                let code = next_value(args, &mut i, "--lang", locale)?;
                if Lang::from_code(&code).is_none() {
                    return Err(fill(&locale.t("err_invalid_lang"), "name", &code));
                }
            }
            "--json" => json = true,
            flag if flag.starts_with('-') => {
                return Err(fill(&locale.t("err_unknown_option"), "name", flag));
            }
            value => {
                if input.is_some() {
                    return Err(fill(&locale.t("err_unknown_option"), "name", value));
                }
                input = Some(PathBuf::from(value));
            }
        }
        i += 1;
    }
    match input {
        Some(input) => Ok(GenerateOptions {
            input,
            out_dir,
            json,
        }),
        None => Err(locale.t("err_missing_input")),
    }
}

/// يأخذ قيمة الخيار التالية في الوسائط أو يخطئ برسالة مترجمة.
fn next_value(
    args: &[String],
    i: &mut usize,
    flag: &str,
    locale: &Locale,
) -> Result<String, String> {
    *i += 1;
    args.get(*i)
        .cloned()
        .ok_or_else(|| fill(&locale.t("err_missing_value"), "name", flag))
}

/// يمسح الوسائط عن --lang قبل أي شيء، حتى تخرج حتى رسائل الخطأ
/// الأولى بلغة المستخدم؛ الافتراضي إنجليزية.
fn scan_lang(args: &[String]) -> Lang {
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--lang" {
            if let Some(code) = args.get(i + 1) {
                if let Some(lang) = Lang::from_code(code) {
                    return lang;
                }
            }
        }
        i += 1;
    }
    Lang::En
}

/// يعرض تقرير التوليد: JSON نظيف للآلات، أو نص مترجم للبشر
/// مع قائمة الملفات ووسوم HTML الجاهزة للصق.
fn print_report(report: &GenerateReport, locale: &Locale, json: bool) {
    if json {
        let payload = serde_json::json!({
            "command": "generate",
            "input": report.input,
            "out_dir": report.out_dir,
            "files": report.files,
            "html_tags": report.html_tags,
            "warnings": report.warnings,
        });
        println!("{payload}");
        return;
    }
    for warning in &report.warnings {
        let text = fill(&locale.t(warning), "size", &report.source_size.to_string());
        eprintln!("! {text}");
    }
    let done = fill(
        &locale.t("gen_done"),
        "count",
        &report.files.len().to_string(),
    );
    println!("{}", fill(&done, "dir", &report.out_dir));
    for file in &report.files {
        if file.width > 0 {
            println!(
                "  {} ({}x{}, {} bytes)",
                file.name, file.width, file.height, file.size_bytes
            );
        } else {
            println!("  {} ({} bytes)", file.name, file.size_bytes);
        }
    }
    println!("\n{}", locale.t("gen_html_tags_title"));
    println!("{}", report.html_tags);
}

/// يترجم خطأ النواة إلى رسالة بلغة الواجهة مع مساره وسببه.
fn error_message(error: &Error, locale: &Locale) -> String {
    let (key, path, reason) = match error {
        Error::InputUnreadable { path, reason } => ("err_input_unreadable", path, reason),
        Error::InputNotImage { path, reason } => ("err_input_not_image", path, reason),
        Error::WriteFailed { path, reason } => ("err_write_failed", path, reason),
    };
    let text = fill(&locale.t(key), "path", &path.display().to_string());
    fill(&text, "reason", reason)
}

/// يستبدل عنصراً نائباً مثل {name} في قالب رسالة بقيمته.
fn fill(template: &str, placeholder: &str, value: &str) -> String {
    template.replace(&format!("{{{placeholder}}}"), value)
}

/// نص المساعدة كاملاً بلغة الواجهة.
fn help_text(locale: &Locale) -> String {
    [
        format!("admh-favicon {}", env!("CARGO_PKG_VERSION")),
        locale.t("app_tagline"),
        String::new(),
        locale.t("usage"),
        String::new(),
        locale.t("help_commands"),
        format!("  {}", locale.t("help_generate")),
        format!("  {}", locale.t("help_check")),
        String::new(),
        locale.t("help_options"),
        format!("  {}", locale.t("opt_out")),
        format!("  {}", locale.t("opt_lang")),
        format!("  {}", locale.t("opt_json")),
        format!("  {}", locale.t("opt_help")),
        format!("  {}", locale.t("opt_version")),
    ]
    .join("\n")
}
