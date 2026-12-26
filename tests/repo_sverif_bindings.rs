//! Repository test (not in the crate package): binding declarations in the C header and Go files
//! carry documentation. Moved out of `tests/sverif.rs`.

/// One binding declaration and the comment block directly above it.
struct BindingItem {
    name: String,
    doc: String,
}

/// Scan `file` for lines that start with `prefix` and keep the comment lines (`marker`) above each.
fn binding_items(file: &str, prefix: &str, marker: &str) -> Vec<BindingItem> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
    let text = std::fs::read_to_string(path).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let mut items = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let Some(rest) = line.strip_prefix(prefix) else {
            continue;
        };
        let name = rest
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .find(|s| !s.is_empty())
            .unwrap_or_default()
            .to_owned();
        let mut doc = String::new();
        let mut j = i;
        while j > 0 {
            j -= 1;
            let l = lines[j].trim_start();
            if l.starts_with(marker) {
                doc.push_str(l);
                doc.push('\n');
            } else if !l.starts_with(prefix) {
                break;
            }
        }
        items.push(BindingItem { name, doc });
    }
    items
}

#[test]
fn documentation_audit_binding_declarations_are_mapped() {
    // R3-5 (D6.2, D6.4): map binding declaration docs item by item. Gaps are printed for the report.
    let sets = [
        ("capi/include/ricemath_nbody.h", "int32_t rm_nbody_", "/*"),
        ("go/vector.go", "func ", "//"),
        ("go/stages.go", "func ", "//"),
    ];
    for (file, prefix, marker) in sets {
        let items = binding_items(file, prefix, marker);
        assert!(!items.is_empty(), "{file}: no declarations found");
        let no_doc: Vec<&str> = items
            .iter()
            .filter(|d| d.doc.is_empty())
            .map(|d| d.name.as_str())
            .collect();
        let no_unit: Vec<&str> = items
            .iter()
            .filter(|d| !d.doc.contains("unit"))
            .map(|d| d.name.as_str())
            .collect();
        let no_error: Vec<&str> = items
            .iter()
            .filter(|d| !d.doc.contains("error"))
            .map(|d| d.name.as_str())
            .collect();
        eprintln!(
            "{file}: items={} no_doc={} no_unit_word={} no_error_word={}",
            items.len(),
            no_doc.len(),
            no_unit.len(),
            no_error.len()
        );
        eprintln!(
            "{file}: items={} no_doc={no_doc:?} no_unit_word={no_unit:?} no_error_word={no_error:?}",
            items.len()
        );
    }
}
