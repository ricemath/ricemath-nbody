//! Coverage of the C header by the Ada and JavaScript (WebAssembly) folders.
//! Each C function (without the prefix `rm_nbody_` and without the `_f32` form) must be a whole word
//! in the sources of `ada/src` (as an Ada name, case ignored) or in `wasm/js` (as the name that the
//! table `JS_NAMES` gives, or as the camelCase of the C name). A function in `EXCEPTIONS` has a reason.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

const HEADERS: [&str; 2] = [
    "capi/include/ricemath_nbody.h",
    "capi/include/ricemath_nbody_x13.h",
];

/// C name, other name in the JavaScript module. The four functions are members of `tree` and `units`.
const JS_NAMES: [(&str, &str); 4] = [
    ("accelerations_tiled_nhp07", "accelerationsTiled"),
    ("accelerations_tree_bh86", "accelerationsBarnesHut"),
    ("henon_units_hm86", "henon"),
    ("to_henon_hm86", "toHenon"),
];

/// C name, reason that no language of this check offers it.
const EXCEPTIONS: [(&str, &str); 5] = [
    (
        "error_kind",
        "a C helper for the status code; Ada has Status_Kind and JavaScript has NbodyError",
    ),
    (
        "error_kind_name",
        "a C helper for the status text; Ada and JavaScript give the text of the error",
    ),
    (
        "yoshida6",
        "the task of the C bindings names no Ada and no WebAssembly folder; a later task adds them",
    ),
    (
        "tree_node_align",
        "a C helper for the memory of a tree node; Ada and JavaScript allocate it inside",
    ),
    (
        "tree_node_size",
        "a C helper for the memory of a tree node; Ada and JavaScript allocate it inside",
    ),
];

fn c_names() -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for header in HEADERS {
        let text = fs::read_to_string(header).expect("read the C header");
        for line in text.lines() {
            let Some(rest) = line.split("rm_nbody_").nth(1) else {
                continue;
            };
            let Some((name, _)) = rest.split_once('(') else {
                continue;
            };
            let word = name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
            if word
                && !name.is_empty()
                && !name.ends_with("_f32")
                && !line.trim_start().starts_with('#')
            {
                names.insert(name.to_string());
            }
        }
    }
    // Number forms of these languages come with their own tasks; keep checking each plain name.
    let forms: BTreeSet<_> = names
        .iter()
        .filter(|name| {
            ["_ratio", "_i64"].iter().any(|s| {
                name.strip_suffix(s)
                    .is_some_and(|base| names.contains(base))
            })
        })
        .cloned()
        .collect();
    names.retain(|name| !forms.contains(name));
    names
}

fn words(dir: &str, extensions: &[&str], fold: bool) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    let mut stack = vec![Path::new(dir).to_path_buf()];
    while let Some(d) = stack.pop() {
        for entry in fs::read_dir(&d).expect("read folder").flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| extensions.contains(&e))
            {
                let text = fs::read_to_string(&path).expect("read source");
                let text = if fold { text.to_lowercase() } else { text };
                for w in text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
                    set.insert(w.to_string());
                }
            }
        }
    }
    set
}

fn camel(name: &str) -> String {
    let mut parts = name.split('_');
    let mut out = parts.next().unwrap_or("").to_string();
    for p in parts {
        let mut cs = p.chars();
        if let Some(f) = cs.next() {
            out.push(f.to_ascii_uppercase());
            out.push_str(cs.as_str());
        }
    }
    out
}

fn is_exception(name: &str) -> bool {
    EXCEPTIONS
        .iter()
        .any(|(n, reason)| *n == name && !reason.is_empty())
}

fn missing_ada(names: &BTreeSet<String>, ada: &BTreeSet<String>) -> Vec<String> {
    names
        .iter()
        .filter(|n| !is_exception(n) && !ada.contains(n.as_str()))
        .cloned()
        .collect()
}

fn missing_js(names: &BTreeSet<String>, js: &BTreeSet<String>) -> Vec<String> {
    let other = |n: &str| {
        JS_NAMES
            .iter()
            .find(|(c, _)| *c == n)
            .map_or_else(|| camel(n), |(_, j)| (*j).to_string())
    };
    names
        .iter()
        .filter(|n| !is_exception(n) && !js.contains(&other(n)))
        .cloned()
        .collect()
}

#[test]
fn ada_has_each_c_function() {
    let missing = missing_ada(&c_names(), &words("ada/src", &["ads", "adb"], true));
    assert!(missing.is_empty(), "Ada lacks: {missing:?}");
}

#[test]
fn javascript_has_each_c_function() {
    let missing = missing_js(&c_names(), &words("wasm/js", &["js"], false));
    assert!(missing.is_empty(), "JavaScript lacks: {missing:?}");
}

#[test]
fn a_folder_without_a_function_fails_and_names_it() {
    let names = c_names();
    let mut ada = words("ada/src", &["ads", "adb"], true);
    assert!(ada.remove("hill_radius"));
    assert_eq!(missing_ada(&names, &ada), vec!["hill_radius".to_string()]);
    let mut js = words("wasm/js", &["js"], false);
    assert!(js.remove("toHenon"));
    assert_eq!(missing_js(&names, &js), vec!["to_henon_hm86".to_string()]);
}
