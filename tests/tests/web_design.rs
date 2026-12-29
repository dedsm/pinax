use std::collections::BTreeSet;

use pinax_spec::web_checked::{features, lints, pairs, uses};
use pinax_spec::{Run, stays_though_it_opens_no_browser};

fn crossings(run: &Run) -> BTreeSet<BTreeSet<String>> {
    let mut named: Vec<BTreeSet<String>> = Vec::new();
    for line in format!("{}{}", run.stdout, run.stderr).lines() {
        if line.trim_start().starts_with("error ") {
            named.push(BTreeSet::new());
        }
        if let Some(last) = named.last_mut() {
            last.extend(line.split_whitespace().filter_map(|word| word.strip_prefix("src/")).map(str::to_owned));
        }
    }
    named.into_iter().collect()
}

#[test]
fn ac189b_each_import_that_crosses_the_features_fails_the_check_with_its_files_and_no_other_does() {
    stays_though_it_opens_no_browser("it alone takes more than ten seconds of CPU, which the gate would wait for");
    let s = features();
    let sound = lints(&s);
    assert_eq!(sound.code, 0, "{}{}", sound.stdout, sound.stderr);
    let mut planted: BTreeSet<BTreeSet<String>> = BTreeSet::new();
    let mut plant = |files: &[(&str, String)], named: &[&str]| {
        for (file, text) in files {
            s.write(&format!("web/src/{file}"), text);
        }
        planted.insert(named.iter().map(|file| (*file).to_owned()).collect());
    };
    for (row, used, name) in pairs() {
        if used <= row {
            let file = format!("features/{}/uses-{}.ts", name.0, name.1);
            let text = uses(&format!("../{}", name.1), name.1);
            plant(&[(&file, text)], &[&file, &format!("features/{}/index.ts", name.1)]);
        }
    }
    let of_a_type = "import type { day } from '../day'\n\nexport type Day = typeof day\n";
    plant(&[("features/find/types.ts", of_a_type.to_owned())], &["features/find/types.ts", "features/day/index.ts"]);
    plant(
        &[("features/day/within.ts", uses("../work/own", "work"))],
        &["features/day/within.ts", "features/work/own.ts"],
    );
    plant(&[("app.tsx", uses("./features/work/own", "work"))], &["app.tsx", "features/work/own.ts"]);
    plant(&[("shared/feature.ts", uses("../features/find", "find"))], &["shared/feature.ts", "features/find/index.ts"]);
    plant(&[("start.ts", uses("./features/find", "find"))], &["start.ts", "features/find/index.ts"]);
    plant(
        &[
            ("features/harbour/index.ts", "export const harbour = 'harbour'\n".to_owned()),
            ("features/day/harbour.ts", uses("../harbour", "harbour")),
        ],
        &["features/day/harbour.ts", "features/harbour/index.ts"],
    );
    let round = |to: &str, named: &str, made: &str| {
        format!("import type {{ {named} }} from '{to}'\n\nexport type {made} = {named} | null\n")
    };
    for (one, other, to, back) in [
        ("features/day/one.ts", "features/day/other.ts", "./other", "./one"),
        ("shared/one.ts", "shared/other.ts", "./other", "./one"),
        ("shared/text/one.ts", "shared/round.ts", "../round", "./text/one"),
    ] {
        plant(&[(one, round(to, "Other", "One")), (other, round(back, "One", "Other"))], &[one, other]);
    }
    let run = lints(&s);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    assert_eq!(crossings(&run), planted, "{}{}", run.stdout, run.stderr);
}
