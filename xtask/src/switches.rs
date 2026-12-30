use std::fs;

use anyhow::{Context, Result, anyhow, bail};
use rnix::ast::{Apply, AttrSet, BinOpKind, Entry, Expr, HasEntry};
use rnix::{SyntaxKind, tokenize};

// D-031
const DECLARES: &str = "options.programs.pinax";

pub fn of_the_module(file: &str) -> Result<Vec<String>> {
    let module = fs::read_to_string(file).with_context(|| format!("{file} is not read"))?;
    switches(&module).with_context(|| file.to_owned())
}

fn switches(module: &str) -> Result<Vec<String>> {
    let root = rnix::Root::parse(module).ok().context("it is no Nix")?;
    let set = attributes(root.expr()).context("it is no function that gives a set of attributes")?;
    let mut declared = Vec::new();
    under("", &set, &mut declared)?;
    let mut switches = Vec::new();
    for (name, option) in declared {
        if is_switch(&option)
            .with_context(|| format!("{name} is no option made by a function of lib that is known here"))?
        {
            switches.push(name.trim_start_matches("options.").to_owned());
        }
    }
    if switches.is_empty() {
        bail!("no switch is declared under {DECLARES}");
    }
    Ok(switches)
}

fn attributes(of: Option<Expr>) -> Option<AttrSet> {
    match of? {
        Expr::AttrSet(set) => Some(set),
        Expr::Lambda(function) => attributes(function.body()),
        Expr::LetIn(names) => attributes(names.body()),
        Expr::With(names) => attributes(names.body()),
        Expr::Paren(inner) => attributes(inner.expr()),
        _ => None,
    }
}

fn under(place: &str, set: &AttrSet, declared: &mut Vec<(String, Expr)>) -> Result<()> {
    for entry in set.entries() {
        let Entry::AttrpathValue(entry) = entry else {
            if place.starts_with(DECLARES) {
                bail!("{place} inherits what is not read here: {entry}");
            }
            continue;
        };
        let path = entry.attrpath().context("a value with no name")?;
        let path: Vec<_> = path.attrs().map(|attr| attr.to_string()).collect();
        let name = if place.is_empty() { path.join(".") } else { format!("{place}.{}", path.join(".")) };
        let value = entry.value().ok_or_else(|| anyhow!("{name} has no value"))?;
        match value {
            Expr::AttrSet(set) => under(&name, &set, declared)?,
            value if name.starts_with(DECLARES) => declared.push((name, value)),
            _ => {}
        }
    }
    Ok(())
}

fn is_switch(option: &Expr) -> Option<bool> {
    match option {
        Expr::Paren(inner) => is_switch(&inner.expr()?),
        Expr::BinOp(merged) if merged.operator() == Some(BinOpKind::Update) => is_switch(&merged.lhs()?),
        Expr::Apply(made) => is_made_a_switch(made),
        _ => None,
    }
}

fn is_made_a_switch(made: &Apply) -> Option<bool> {
    let by = made.lambda()?.to_string();
    match by.split_whitespace().next()?.trim_start_matches("lib.") {
        "mkEnableOption" => Some(true),
        "mkOption" => {
            let holds = attributes(made.argument())?;
            let is_type = |path: String| path == "type";
            let mut types = holds.entries().filter_map(|entry| match entry {
                Entry::AttrpathValue(entry) if is_type(entry.attrpath()?.to_string()) => entry.value(),
                _ => None,
            });
            let is_bool = |of: Expr| tokenize(&of.to_string()).any(|token| token == (SyntaxKind::TOKEN_IDENT, "bool"));
            Some(types.any(is_bool))
        }
        "mkPackageOption" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(options: &str) -> Result<Vec<String>> {
        switches(&format!(
            "{{ packages }}: {{ lib, ... }}: let a = 1; in {{ options.programs.pinax = {{ {options} }}; config = {{ enable = a; }}; }}"
        ))
    }

    #[test]
    fn a_switch_is_an_option_of_yes_or_no_however_it_is_written() {
        let options = "enable = lib.mkEnableOption \"Pinax\";
            app = { enable = lib.mkEnableOption \"the app\" // { default = true; }; };
            menu.icon = mkOption { type = with lib.types; nullOr bool; };
            package = lib.mkPackageOption pkgs \"pinax\" { };
            size = lib.mkOption { type = lib.types.int; description = \"no bool\"; };";
        let names = ["enable", "app.enable", "menu.icon"].map(|name| format!("programs.pinax.{name}"));
        assert_eq!(of(options).expect("the switches"), names);
    }

    #[test]
    fn what_cannot_be_read_is_said_and_never_passed_over() {
        for (options, says) in [
            ("enable = shared.enable;", "options.programs.pinax.enable is no option"),
            (
                "enable = lib.mkEnableOption \"Pinax\"; app.enable = mkAgent \"the app\";",
                "options.programs.pinax.app.enable is no option",
            ),
            ("inherit (shared) enable;", "options.programs.pinax inherits"),
            ("size = lib.mkOption { type = lib.types.int; };", "no switch is declared"),
            ("enable = ;", "it is no Nix"),
        ] {
            let said = format!("{:#}", of(options).expect_err(options));
            assert!(said.contains(says), "{options}: {said}");
        }
    }
}
