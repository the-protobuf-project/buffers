//! The parameter string: the plugin's own options and the ones of protogen that
//! it swallows, read in the order and with the texts of protoc-gen-go's library.

use buffers_core::diag::go_quote;
use buffers_core::ledger::LOCK_FILE_NAME;

/// The plugin's own options.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Params {
    /// The output backend, from `target=`. Empty when it was not given.
    pub target: String,
    /// The path of the ordinal ledger, from `lock=`, relative to the working
    /// directory. Empty turns the ledger off.
    pub lock: String,
    /// The severity spec, from `strict=`.
    pub strict: String,
    /// The languages the schema will be compiled into, from every `lang=`.
    pub languages: Vec<String>,
    /// The Go module of generated Cap'n Proto code, from `go_module=`.
    pub go_module: String,
}

/// What protogen takes out of the parameters before the plugin's options see
/// them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Protogen {
    /// The `module=` prefix that a generated file's name must have.
    pub module: String,
    /// Whether `paths=source_relative` was the last `paths=`.
    pub source_relative: bool,
    /// The `Mfile=path;name` mappings in the order given: file, then value.
    pub mappings: Vec<(String, String)>,
}

/// The text of a bad API level, as protogen writes it.
fn bad_level(value: &str, name: &str) -> String {
    format!(
        "unknown API level {} for parameter {}: want \"API_OPEN\", \"API_HYBRID\" or \"API_OPAQUE\"",
        go_quote(value),
        go_quote(name)
    )
}

/// Reads the parameter string as protogen does, with the plugin's options as
/// its flags. The first bad entry is the error.
pub fn parse(param: &str) -> Result<(Params, Protogen), String> {
    let mut p = Params {
        target: String::new(),
        lock: LOCK_FILE_NAME.into(),
        strict: String::new(),
        languages: Vec::new(),
        go_module: String::new(),
    };
    let mut pg = Protogen::default();
    for item in param.split(',') {
        let (name, value) = item.split_once('=').unwrap_or((item, ""));
        match name {
            "" => {}
            "module" => pg.module = value.into(),
            "paths" => match value {
                "import" => pg.source_relative = false,
                "source_relative" => pg.source_relative = true,
                _ => {
                    return Err(format!(
                        "unknown path type {}: want \"import\" or \"source_relative\"",
                        go_quote(value)
                    ));
                }
            },
            "annotate_code" => match value {
                "true" | "" | "false" => {}
                _ => {
                    return Err(format!(
                        "bad value for parameter {}: want \"true\" or \"false\"",
                        go_quote(name)
                    ));
                }
            },
            "default_api_level" => {
                if !matches!(value, "API_OPEN" | "API_HYBRID" | "API_OPAQUE") {
                    return Err(bad_level(value, name));
                }
            }
            _ => {
                if let Some(file) = name.strip_prefix('M') {
                    pg.mappings.push((file.into(), value.into()));
                } else if name.starts_with("apilevelM") {
                    if !matches!(value, "API_OPEN" | "API_HYBRID" | "API_OPAQUE") {
                        return Err(bad_level(value, name));
                    }
                } else {
                    set_flag(&mut p, name, value)?;
                }
            }
        }
    }
    if !pg.module.is_empty() && pg.source_relative {
        return Err("cannot use module= with paths=source_relative".into());
    }
    Ok((p, pg))
}

/// Sets one of the plugin's flags, as Go's flag.FlagSet.Set does: a name that
/// is no flag is an error, and `lang` adds to its list, skipping blanks.
fn set_flag(p: &mut Params, name: &str, value: &str) -> Result<(), String> {
    match name {
        "target" => p.target = value.into(),
        "lock" => p.lock = value.into(),
        "strict" => p.strict = value.into(),
        "go_module" => p.go_module = value.into(),
        "lang" => {
            let v = value.trim();
            if !v.is_empty() {
                p.languages.push(v.into());
            }
        }
        _ => return Err(format!("no such flag -{name}")),
    }
    Ok(())
}
