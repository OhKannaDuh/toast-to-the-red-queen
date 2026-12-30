use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

use serde_json::{Map, Value};
use walkdir::WalkDir;

const DEFAULT_LANG: &str = "en";
const SCOPES_OUT: &str = "src/app/i18n/scopes.rs";
const SRC_DIR: &str = "locales-src";
const OUT_DIR: &str = "assets/locales";

const PLURAL_KEYS: &[&str] = &["zero", "none", "one", "two", "few", "many", "other"];

const GENDER_KEYS: &[&str] = &["male", "female", "neutral", "other"];

type Bundles = BTreeMap<(String, String), Vec<(String, PathBuf)>>;

type ScopeMethods = BTreeMap<(String, String), Vec<(String, Value)>>;

pub fn build() {
    println!("cargo::rerun-if-changed={SRC_DIR}");
    println!("cargo::rerun-if-changed={SCOPES_OUT}");

    let src_root = Path::new(SRC_DIR);

    if !src_root.is_dir() {
        write_scopes_file(&BTreeMap::new());
        return;
    }

    let mut bundles: Bundles = BTreeMap::new();

    for entry in WalkDir::new(src_root)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
    {
        let path = entry.path();

        let ext = path.extension().and_then(|s| s.to_str());

        if !matches!(ext, Some("json5" | "json")) {
            continue;
        }

        let rel = path.strip_prefix(src_root).expect("under locales-src");

        let parts: Vec<&str> = rel
            .components()
            .map(|c| c.as_os_str().to_str().expect("valid UTF-8 locale path"))
            .collect();

        if parts.len() < 3 {
            panic!(
                "Expected `{SRC_DIR}/<lang>/<namespace>/<name>.(json5|json)`, got `{}`",
                rel.display()
            );
        }

        let lang = parts[0].to_string();
        let namespace = parts[1].to_string();

        let mut prefix_parts: Vec<String> = parts[2..parts.len() - 1]
            .iter()
            .map(|s| (*s).to_string())
            .collect();

        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .expect("valid UTF-8 file stem");

        prefix_parts.push(stem.to_string());

        bundles
            .entry((lang, namespace))
            .or_default()
            .push((prefix_parts.join("."), path.to_path_buf()));
    }

    // Keep output ordering deterministic.
    for files in bundles.values_mut() {
        files.sort_by(|a, b| a.0.cmp(&b.0));
    }

    let mut scope_methods = ScopeMethods::new();

    for ((lang, namespace), files) in &bundles {
        let mut merged = Map::new();

        for (prefix, path) in files {
            let raw = fs::read_to_string(path)
                .unwrap_or_else(|e| panic!("Failed to read `{}`: {e}", path.display()));

            let value: Value = match path.extension().and_then(|s| s.to_str()) {
                Some("json") => serde_json::from_str(&raw)
                    .unwrap_or_else(|e| panic!("Failed to parse `{}`: {e}", path.display())),

                _ => json5::from_str(&raw)
                    .unwrap_or_else(|e| panic!("Failed to parse `{}`: {e}", path.display())),
            };

            // Collect helper methods from the default language.
            if lang == DEFAULT_LANG {
                let mut methods = Vec::new();

                collect_scope_methods("", &value, &mut methods, path);

                scope_methods.insert((namespace.clone(), prefix.clone()), methods);
            }

            flatten(prefix, value, &mut merged, path);
        }

        let out_path = Path::new(OUT_DIR)
            .join(lang)
            .join(format!("{namespace}.json"));

        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent).expect("create assets/locales/<lang>");
        }

        let json = serde_json::to_string_pretty(&Value::Object(merged))
            .expect("serialize merged locale JSON");

        fs::write(&out_path, format!("{json}\n"))
            .unwrap_or_else(|e| panic!("Failed to write `{}`: {e}", out_path.display()));
    }

    write_scopes_file(&scope_methods);
}

// -----------------------------------------------------------------------------
// Translation tree helpers
// -----------------------------------------------------------------------------

fn is_plural_key(key: &str) -> bool {
    PLURAL_KEYS.contains(&key) || (!key.is_empty() && key.bytes().all(|b| b.is_ascii_digit()))
}

fn is_plural_object(map: &Map<String, Value>) -> bool {
    !map.is_empty()
        && map
            .iter()
            .all(|(key, value)| is_plural_key(key) && value.is_string())
}

fn is_gender_object(map: &Map<String, Value>) -> bool {
    !map.is_empty()
        && map.iter().all(|(key, value)| {
            GENDER_KEYS.contains(&key.as_str())
                && match value {
                    Value::String(_) => true,
                    Value::Object(inner) => is_plural_object(inner),
                    _ => false,
                }
        })
}

fn is_leaf_object(map: &Map<String, Value>) -> bool {
    is_plural_object(map) || is_gender_object(map)
}

// -----------------------------------------------------------------------------
// Flatten translations
// -----------------------------------------------------------------------------

fn flatten(prefix: &str, value: Value, out: &mut Map<String, Value>, source: &Path) {
    match value {
        Value::Object(map) if !is_leaf_object(&map) => {
            for (key, value) in map {
                let next_key = format!("{prefix}.{key}");

                flatten(&next_key, value, out, source);
            }
        }

        leaf => {
            if out.insert(prefix.to_string(), leaf).is_some() {
                panic!(
                    "Duplicate translation key `{prefix}` while processing `{}`",
                    source.display()
                );
            }
        }
    }
}

// -----------------------------------------------------------------------------
// Scope method collection
// -----------------------------------------------------------------------------

fn collect_scope_methods(
    prefix: &str,
    value: &Value,
    methods: &mut Vec<(String, Value)>,
    source: &Path,
) {
    match value {
        Value::Object(map) if !is_leaf_object(map) => {
            for (key, value) in map {
                let next_key = if prefix.is_empty() {
                    key.clone()
                } else {
                    format!("{prefix}.{key}")
                };

                collect_scope_methods(&next_key, value, methods, source);
            }
        }

        Value::String(_) => {
            methods.push((prefix.to_string(), value.clone()));
        }

        Value::Object(map) if is_plural_object(map) => {
            methods.push((prefix.to_string(), value.clone()));
        }

        Value::Object(map) if is_gender_object(map) => {
            // Gender selection needs its own explicit API.
            // Do not generate an incorrect helper without a gender argument.
            panic!(
                "Cannot generate a translation helper for gender object \
                 `{prefix}` in `{}`: gender selection is not yet supported",
                source.display()
            );
        }

        _ => {
            panic!(
                "Unsupported translation value at `{prefix}` in `{}`",
                source.display()
            );
        }
    }
}

// -----------------------------------------------------------------------------
// Interpolation extraction
// -----------------------------------------------------------------------------

fn collect_variables(value: &Value, variables: &mut BTreeSet<String>, source: &Path, prefix: &str) {
    match value {
        Value::String(value) => {
            let mut remaining = value.as_str();

            while let Some(start) = remaining.find("{{") {
                remaining = &remaining[start + 2..];

                let Some(end) = remaining.find("}}") else {
                    panic!(
                        "Unclosed interpolation in `{prefix}` in `{}`",
                        source.display()
                    );
                };

                let name = remaining[..end].trim();

                if !is_valid_identifier(name) {
                    panic!(
                        "Invalid interpolation name `{name}` in `{prefix}` \
                         in `{}`",
                        source.display()
                    );
                }

                variables.insert(name.to_string());

                remaining = &remaining[end + 2..];
            }

            if remaining.contains("}}") {
                panic!(
                    "Unexpected closing interpolation in `{prefix}` \
                     in `{}`",
                    source.display()
                );
            }
        }

        Value::Object(map) => {
            for value in map.values() {
                collect_variables(value, variables, source, prefix);
            }
        }

        Value::Array(values) => {
            for value in values {
                collect_variables(value, variables, source, prefix);
            }
        }

        _ => {}
    }
}

// -----------------------------------------------------------------------------
// Rust identifier validation
// -----------------------------------------------------------------------------

fn is_valid_identifier(value: &str) -> bool {
    if value.is_empty() || is_rust_keyword(value) {
        return false;
    }

    let mut chars = value.chars();

    let Some(first) = chars.next() else {
        return false;
    };

    (first == '_' || first.is_ascii_alphabetic())
        && chars.all(|c| c == '_' || c.is_ascii_alphanumeric())
}

fn is_rust_keyword(value: &str) -> bool {
    matches!(
        value,
        "as" | "break"
            | "const"
            | "continue"
            | "crate"
            | "else"
            | "enum"
            | "extern"
            | "false"
            | "fn"
            | "for"
            | "if"
            | "impl"
            | "in"
            | "let"
            | "loop"
            | "match"
            | "mod"
            | "move"
            | "mut"
            | "pub"
            | "ref"
            | "return"
            | "self"
            | "Self"
            | "static"
            | "struct"
            | "super"
            | "trait"
            | "true"
            | "type"
            | "unsafe"
            | "use"
            | "where"
            | "while"
            | "async"
            | "await"
            | "dyn"
            | "abstract"
            | "become"
            | "box"
            | "do"
            | "final"
            | "macro"
            | "override"
            | "priv"
            | "typeof"
            | "unsized"
            | "virtual"
            | "yield"
            | "try"
    )
}

// -----------------------------------------------------------------------------
// Method generation
// -----------------------------------------------------------------------------

fn write_translation_method(out: &mut String, prefix: &str, value: &Value, source: &Path) {
    let method_name = prefix.replace('.', "_");

    if !is_valid_identifier(&method_name) {
        panic!(
            "Invalid generated method name `{method_name}` \
             from translation key `{prefix}` in `{}`",
            source.display()
        );
    }

    let plural = matches!(
        value,
        Value::Object(map) if is_plural_object(map)
    );

    let mut variables = BTreeSet::new();

    collect_variables(value, &mut variables, source, prefix);

    if plural && variables.contains("count") {
        panic!(
            "Interpolation variable `count` conflicts with the plural \
             count parameter in `{prefix}` in `{}`",
            source.display()
        );
    }

    let mut params = Vec::new();

    if plural {
        params.push("count: usize".to_string());
    }

    for variable in &variables {
        params.push(format!("{variable}: impl ToString"));
    }

    let params = if params.is_empty() {
        String::new()
    } else {
        format!(", {}", params.join(", "))
    };

    let interpolation_args = variables
        .iter()
        .map(|variable| format!("{variable} => {variable}"))
        .collect::<Vec<_>>()
        .join(", ");

    let macro_args = match (plural, variables.is_empty()) {
        (false, true) => String::new(),

        (true, true) => ", count".to_string(),

        (false, false) => {
            format!(", {{ {interpolation_args} }}")
        }

        (true, false) => {
            format!(", count, {{ {interpolation_args} }}")
        }
    };

    out.push_str(&format!(
        "\n    pub fn {method_name}(&self{params}) -> String {{\n\
         \t\tsuper::t!(self, {prefix:?}{macro_args})\n\
    \t}}\n"
    ));
}

// -----------------------------------------------------------------------------
// Scope generation
// -----------------------------------------------------------------------------

fn to_pascal_case(prefix: &str) -> String {
    prefix
        .split(['.', '_', '-'])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();

            match chars.next() {
                Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),

                None => String::new(),
            }
        })
        .collect()
}

fn write_scopes_file(scope_methods: &ScopeMethods) {
    let mut entries: Vec<(String, String, String, Vec<(String, Value)>)> = Vec::new();

    for ((namespace, prefix), methods) in scope_methods {
        entries.push((
            to_pascal_case(prefix),
            namespace.clone(),
            prefix.clone(),
            methods.clone(),
        ));
    }

    entries.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

    let scopes_path = Path::new(SCOPES_OUT);

    if let Some(parent) = scopes_path.parent() {
        fs::create_dir_all(parent).expect("create src/app/i18n");
    }

    let mut out = String::from("// @generated by build/i18n.rs — do not edit by hand.\n");

    if !entries.is_empty() {
        out.push_str("\nuse super::{I18nPrefix, ScopedI18nParam};\n");

        let mut seen_scopes = BTreeMap::<String, String>::new();

        for (name, namespace, prefix, methods) in entries {
            if !is_valid_identifier(&name) {
                panic!(
                    "Invalid generated scope name `{name}` \
                     from prefix `{prefix}`"
                );
            }

            if let Some(prev_namespace) = seen_scopes.insert(name.clone(), namespace.clone()) {
                panic!(
                    "Duplicate i18n scope `{name}` across namespaces \
                     `{prev_namespace}` and `{namespace}`"
                );
            }

            out.push_str(&format!(
                "\npub struct {name}Scope;\n\
                 impl I18nPrefix for {name}Scope {{\n\
                     \tconst NAMESPACE: &'static str = {namespace:?};\n\
                     \tconst PREFIX: &'static str = {prefix:?};\n\
                 }}\n\
                 pub type {name}I18N<'w> = ScopedI18nParam<'w, {name}Scope>;\n"
            ));

            if methods.is_empty() {
                continue;
            }

            out.push_str(&format!("\nimpl {name}I18N<'_> {{\n"));

            let mut seen_methods = BTreeSet::new();

            for (method_prefix, value) in methods {
                let method_name = method_prefix.replace('.', "_");

                if !seen_methods.insert(method_name.clone()) {
                    panic!(
                        "Duplicate generated method `{method_name}` \
                         in scope `{name}`"
                    );
                }

                // The source path is only used for diagnostic messages.
                // The translation key and value are already parsed.
                write_translation_method(
                    &mut out,
                    &method_prefix,
                    &value,
                    Path::new("<generated scope>"),
                );
            }

            out.push_str("}\n");
        }
    }

    // Only touch the file when contents change so Cargo does not
    // unnecessarily retrigger rebuilds.
    if fs::read_to_string(scopes_path).ok().as_deref() != Some(out.as_str()) {
        fs::write(scopes_path, out).expect("write src/app/i18n/scopes.rs");
    }
}
