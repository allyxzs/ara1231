use ara1231::json::{parse, Json};
use ara1231::nucleo::{demo, diagnose, grafico_svg};
use ara1231::web::PAGINA;
use std::collections::BTreeSet;
#[test]
fn demo_finds_welding_bottleneck() {
    let d = demo();
    assert_eq!(d.get("bottleneck").and_then(|x| x.as_str()), Some("Welding"));
    let m = d.get("metrics").and_then(|x| x.as_arr()).unwrap();
    assert_eq!(m[0].as_f64(), Some(23.0)); assert_eq!(m[2].as_f64(), Some(2.0));
}
#[test]
fn pareto_cumulative_ends_at_100() {
    let d = demo(); let p = d.get("pareto").and_then(|x| x.as_arr()).unwrap();
    assert_eq!(p.len(), 5);
    assert!((p[4].get("cumulativePct").and_then(|x| x.as_f64()).unwrap() - 100.0).abs() < 0.01);
    assert!(p[0].get("sharePct").and_then(|x| x.as_f64()).unwrap() > 40.0);
}
#[test]
fn recommendations_present() {
    let d = demo(); assert!(d.get("recommendations").and_then(|x| x.as_arr()).unwrap().len() >= 3);
}
#[test]
fn invalid_input_rejected() {
    assert!(diagnose(&parse("{\"stations\":[]}").unwrap()).is_err());
    assert!(parse("{not json").is_err());
}
#[test]
fn json_roundtrip() {
    let v = parse("{\"a\":[1,2.5,\"x\\u00e7\"],\"b\":true}").unwrap();
    let back = parse(&v.to_string_pretty()).unwrap();
    assert_eq!(v, back); let _ = Json::Null;
}
#[test]
fn grafico_deterministic() { assert_eq!(grafico_svg(), grafico_svg()); assert!(grafico_svg().contains("<svg")); }
fn keys_of(lang: &str) -> BTreeSet<String> {
    // Extract keys from the embedded I18N dictionary block for one language.
    let marker = format!("\"{}\": {{", lang);
    let start = PAGINA.find(&marker).unwrap_or_else(|| panic!("lang {}", lang)) + marker.len();
    let rest = &PAGINA[start..]; let end = rest.find("\n}").unwrap_or(rest.len());
    let block = &rest[..end];
    let mut keys = BTreeSet::new();
    for part in block.split("\": \"") {
        if let Some(k) = part.rsplit('"').next() { if !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric()) { keys.insert(k.to_string()); } }
    }
    keys
}
#[test]
fn i18n_key_parity_and_selector() {
    assert_eq!(keys_of("pt"), keys_of("en")); assert_eq!(keys_of("es"), keys_of("en"));
    assert!(keys_of("en").len() >= 15);
    for s in ["data-lang=\"pt\"", "data-lang=\"es\"", "localStorage.getItem", "||\"en\"", "document.documentElement.lang"] {
        assert!(PAGINA.contains(s), "missing {}", s);
    }
}
#[test]
fn readmes_exist_and_cross_link() {
    let en = std::fs::read_to_string("README.md").unwrap();
    assert!(en.contains("README.pt-BR.md") && en.contains("README.es.md"));
    assert!(std::fs::read_to_string("README.pt-BR.md").unwrap().len() > 800);
    assert!(std::fs::read_to_string("README.es.md").unwrap().len() > 800);
}
