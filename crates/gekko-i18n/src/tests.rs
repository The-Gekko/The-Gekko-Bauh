//! Lo que tiene que cumplirse para publicar:
//! - todos los `.ftl` se leen sin errores y no repiten claves;
//! - inglés y español tienen exactamente las mismas claves (los demás pueden ir atrasados: caen al
//!   inglés), y ningún idioma tiene claves que el inglés no conozca;
//! - una traducción solo usa variables que el inglés también usa (una variable mal escrita sale
//!   como `{$nmae}` en pantalla);
//! - toda clave que el código pide con `t!`/`tr`/`tr_args` existe en inglés.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use fluent_syntax::ast;

use super::*;

type Messages = BTreeMap<String, BTreeSet<String>>;

fn collect_vars(pattern: &ast::Pattern<&str>, out: &mut BTreeSet<String>) {
    for element in &pattern.elements {
        if let ast::PatternElement::Placeable { expression } = element {
            collect_expression(expression, out);
        }
    }
}

fn collect_inline(inline: &ast::InlineExpression<&str>, out: &mut BTreeSet<String>) {
    match inline {
        ast::InlineExpression::VariableReference { id } => {
            out.insert(id.name.to_owned());
        }
        ast::InlineExpression::Placeable { expression } => collect_expression(expression, out),
        ast::InlineExpression::FunctionReference { arguments, .. } => {
            for arg in &arguments.positional {
                collect_inline(arg, out);
            }
        }
        _ => {}
    }
}

fn collect_expression(expression: &ast::Expression<&str>, out: &mut BTreeSet<String>) {
    match expression {
        ast::Expression::Inline(inline) => collect_inline(inline, out),
        ast::Expression::Select { selector, variants } => {
            collect_inline(selector, out);
            for variant in variants {
                collect_vars(&variant.value, out);
            }
        }
    }
}

/// Claves de un idioma (core + ui) con las variables que usa cada una.
fn messages(language: &str) -> Messages {
    let (_, core, ui) = sources_of(language).expect("idioma con archivos");
    let mut out = Messages::new();
    for (file, text) in [("core.ftl", core), ("ui.ftl", ui)] {
        let resource = match fluent_syntax::parser::parse(*text) {
            Ok(resource) => resource,
            Err((_, errors)) => panic!("{language}/{file} no se lee: {errors:?}"),
        };
        for entry in resource.body {
            if let ast::Entry::Message(message) = entry {
                let mut vars = BTreeSet::new();
                if let Some(value) = &message.value {
                    collect_vars(value, &mut vars);
                }
                let id = message.id.name.to_owned();
                assert!(
                    out.insert(id.clone(), vars).is_none(),
                    "{language}: la clave {id} está repetida"
                );
            }
        }
    }
    out
}

#[test]
fn every_file_parses_and_languages_agree() {
    let english = messages("en");
    let spanish = messages("es");
    let en_keys: BTreeSet<&String> = english.keys().collect();
    let es_keys: BTreeSet<&String> = spanish.keys().collect();
    assert_eq!(
        en_keys.symmetric_difference(&es_keys).collect::<Vec<_>>(),
        Vec::<&&String>::new(),
        "inglés y español deben tener las mismas claves"
    );

    for language in LANGUAGES {
        let translated = messages(language);
        let mut missing = 0;
        for (id, vars) in &translated {
            let Some(expected) = english.get(id) else {
                panic!("{language}: la clave {id} no existe en inglés");
            };
            let unknown: Vec<&String> = vars.difference(expected).collect();
            assert!(
                unknown.is_empty(),
                "{language}/{id} usa variables que el inglés no tiene: {unknown:?}"
            );
        }
        for id in english.keys() {
            if !translated.contains_key(id) {
                missing += 1;
            }
        }
        if missing > 0 {
            println!("{language}: faltan {missing} claves (se usará el inglés)");
        }
    }
}

/// Las claves que aparecen como primer argumento literal de `t!(`, `tr(` o `tr_args(`.
fn ids_in_source(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for marker in ["t!(\"", "tr(\"", "tr_args(\""] {
        let mut rest = text;
        while let Some(at) = rest.find(marker) {
            let after = &rest[at + marker.len()..];
            let before_ok = at == 0
                || !rest[..at]
                    .chars()
                    .next_back()
                    .is_some_and(|c| c.is_alphanumeric() || c == '_');
            if before_ok && let Some(end) = after.find('"') {
                out.push(after[..end].to_owned());
            }
            rest = after;
        }
    }
    out
}

fn rust_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn every_key_used_in_code_exists() {
    let english = messages("en");
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for entry in std::fs::read_dir(&crates).unwrap().flatten() {
        rust_files(&entry.path().join("src"), &mut files);
    }
    assert!(!files.is_empty());
    let mut unknown = Vec::new();
    for file in files {
        if file.ends_with("gekko-i18n/src/tests.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&file).unwrap();
        for id in ids_in_source(&text) {
            if !english.contains_key(&id) {
                unknown.push(format!("{}: {id}", file.display()));
            }
        }
    }
    assert!(
        unknown.is_empty(),
        "claves que no existen en inglés:\n{}",
        unknown.join("\n")
    );
}

#[test]
fn finds_ids_in_source() {
    let text = r#"t!("a-b", x = 1); crate::tr("c"); tr_args("d", &[]); part("e"); my_t!("f")"#;
    assert_eq!(ids_in_source(text), ["a-b", "c", "d"]);
}

#[test]
fn resolves_language_from_config_or_environment() {
    let env = |vars: &'static [(&'static str, &'static str)]| {
        move |name: &str| {
            vars.iter()
                .find(|(k, _)| *k == name)
                .map(|(_, v)| (*v).to_owned())
        }
    };
    assert_eq!(resolve(Some("pt"), env(&[("LANG", "es_MX.UTF-8")])), "pt");
    assert_eq!(resolve(None, env(&[("LANG", "es_MX.UTF-8")])), "es");
    assert_eq!(resolve(Some(" "), env(&[("LANG", "de_DE.UTF-8")])), "de");
    assert_eq!(
        resolve(None, env(&[("LC_ALL", "fr_FR"), ("LANG", "es_MX.UTF-8")])),
        "fr"
    );
    assert_eq!(
        resolve(None, env(&[("LC_ALL", ""), ("LANG", "it_IT")])),
        "it"
    );
    assert_eq!(resolve(None, env(&[("LANG", "C")])), "en");
    assert_eq!(resolve(None, env(&[("LANG", "ja_JP.UTF-8")])), "en");
    assert_eq!(resolve(None, env(&[])), "en");
}

#[test]
fn formats_with_arguments_and_falls_back() {
    let es = Localizer::new("es");
    let mut args = FluentArgs::new();
    args.set("name", "pfetch");
    assert_eq!(es.format("task-install", Some(&args)), "Instalando pfetch");
    assert_eq!(
        es.format("no-existe-esta-clave", None),
        "no-existe-esta-clave"
    );
    assert_eq!(Localizer::new("xx").language(), "en");
}

#[test]
fn plurals_per_language() {
    let count = |localizer: &Localizer, n: usize| {
        let mut args = FluentArgs::new();
        args.set("count", n);
        localizer.format("tray-updates-available", Some(&args))
    };
    let es = Localizer::new("es");
    assert_eq!(count(&es, 1), "1 actualización disponible");
    assert_eq!(count(&es, 4), "4 actualizaciones disponibles");
    let en = Localizer::new("en");
    assert_eq!(count(&en, 1), "1 update available");
    assert_eq!(count(&en, 0), "0 updates available");
    let fr = Localizer::new("fr");
    assert_eq!(count(&fr, 2), "2 mises à jour disponibles");
}
