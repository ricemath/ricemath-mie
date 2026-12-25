//! Coverage: each `rm_mie_<name>_u` function (double form) of the uncertain C header must be
//! registered in `excel-xll/src/udf_list.h`. There are no exceptions.
use std::fs;

fn header_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("int32_t rm_mie_") {
            if let Some(end) = rest.find('(') {
                let name = &rest[..end];
                if name.ends_with("_u") && !name.ends_with("_f32_u") {
                    names.push(name.to_string());
                }
            }
        }
    }
    names
}

fn missing(header: &str, list: &str) -> Vec<String> {
    header_names(header)
        .into_iter()
        .filter(|n| !list.contains(&format!("UDF({n}, {}, ", n.to_uppercase())))
        .collect()
}

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|error| panic!("read {path}: {error}"))
}

#[test]
fn every_uncertain_function_is_in_the_xll_list() {
    let header = read("capi/include/ricemath_mie_uncertain.h");
    let list = read("excel-xll/src/udf_list.h");
    assert_eq!(header_names(&header).len(), 18);
    assert_eq!(missing(&header, &list), Vec::<String>::new());
}

#[test]
fn a_list_without_one_function_fails_and_names_it() {
    let header = read("capi/include/ricemath_mie_uncertain.h");
    let list: String = read("excel-xll/src/udf_list.h")
        .lines()
        .filter(|l| !l.starts_with("UDF(rayleigh_q_back_u,"))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(
        missing(&header, &list),
        vec!["rayleigh_q_back_u".to_string()]
    );
}
