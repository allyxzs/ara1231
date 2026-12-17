//! Minimal JSON parser/serializer (std only, zero crates).
use std::collections::BTreeMap;
#[derive(Debug, Clone, PartialEq)]
pub enum Json { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Json>), Obj(BTreeMap<String, Json>) }
impl Json {
    pub fn get(&self, k: &str) -> Option<&Json> { if let Json::Obj(m) = self { m.get(k) } else { None } }
    pub fn as_f64(&self) -> Option<f64> { if let Json::Num(v) = self { Some(*v) } else { None } }
    pub fn as_str(&self) -> Option<&str> { if let Json::Str(s) = self { Some(s) } else { None } }
    pub fn as_arr(&self) -> Option<&Vec<Json>> { if let Json::Arr(a) = self { Some(a) } else { None } }
    pub fn to_string_pretty(&self) -> String { let mut s = String::new(); self.write(&mut s, 0); s }
    fn write(&self, out: &mut String, indent: usize) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Json::Num(v) => { if v.fract() == 0.0 && v.abs() < 1e15 { out.push_str(&format!("{}", *v as i64)); } else { out.push_str(&format!("{:.4}", v).trim_end_matches('0').trim_end_matches('.')); } }
            Json::Str(s) => out.push_str(&escape(s)),
            Json::Arr(a) => { if a.is_empty() { out.push_str("[]"); return; } out.push_str("[\n");
                for (i, v) in a.iter().enumerate() { out.push_str(&"  ".repeat(indent + 1)); v.write(out, indent + 1); if i + 1 < a.len() { out.push(','); } out.push('\n'); }
                out.push_str(&"  ".repeat(indent)); out.push(']'); }
            Json::Obj(m) => { if m.is_empty() { out.push_str("{}"); return; } out.push_str("{\n");
                for (i, (k, v)) in m.iter().enumerate() { out.push_str(&"  ".repeat(indent + 1)); out.push_str(&escape(k)); out.push_str(": "); v.write(out, indent + 1); if i + 1 < m.len() { out.push(','); } out.push('\n'); }
                out.push_str(&"  ".repeat(indent)); out.push('}'); }
        }
    }
}
pub fn escape(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() { match c { '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"), '\n' => o.push_str("\\n"), '\r' => o.push_str("\\r"), '\t' => o.push_str("\\t"), c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)), c => o.push(c) } }
    o.push('"'); o
}
pub fn obj(pairs: Vec<(&str, Json)>) -> Json { Json::Obj(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect()) }
pub fn parse(text: &str) -> Result<Json, String> {
    let b: Vec<char> = text.chars().collect(); let mut i = 0usize;
    let v = value(&b, &mut i)?; ws(&b, &mut i);
    if i != b.len() { return Err("trailing characters in JSON".into()); }
    Ok(v)
}
fn ws(b: &[char], i: &mut usize) { while *i < b.len() && b[*i].is_whitespace() { *i += 1; } }
fn value(b: &[char], i: &mut usize) -> Result<Json, String> {
    ws(b, i); if *i >= b.len() { return Err("unexpected end of JSON".into()); }
    match b[*i] {
        '{' => { *i += 1; let mut m = BTreeMap::new(); ws(b, i);
            if *i < b.len() && b[*i] == '}' { *i += 1; return Ok(Json::Obj(m)); }
            loop { ws(b, i); let k = match value(b, i)? { Json::Str(s) => s, _ => return Err("object key must be string".into()) };
                ws(b, i); if *i >= b.len() || b[*i] != ':' { return Err("expected :".into()); } *i += 1;
                let v = value(b, i)?; m.insert(k, v); ws(b, i);
                if *i < b.len() && b[*i] == ',' { *i += 1; continue; }
                if *i < b.len() && b[*i] == '}' { *i += 1; break; }
                return Err("expected , or }".into()); }
            Ok(Json::Obj(m)) }
        '[' => { *i += 1; let mut a = Vec::new(); ws(b, i);
            if *i < b.len() && b[*i] == ']' { *i += 1; return Ok(Json::Arr(a)); }
            loop { a.push(value(b, i)?); ws(b, i);
                if *i < b.len() && b[*i] == ',' { *i += 1; continue; }
                if *i < b.len() && b[*i] == ']' { *i += 1; break; }
                return Err("expected , or ]".into()); }
            Ok(Json::Arr(a)) }
        '"' => Ok(Json::Str(string(b, i)?)),
        't' => lit(b, i, "true", Json::Bool(true)),
        'f' => lit(b, i, "false", Json::Bool(false)),
        'n' => lit(b, i, "null", Json::Null),
        _ => number(b, i),
    }
}
fn lit(b: &[char], i: &mut usize, word: &str, v: Json) -> Result<Json, String> {
    for c in word.chars() { if *i >= b.len() || b[*i] != c { return Err("invalid literal".into()); } *i += 1; }
    Ok(v)
}
fn string(b: &[char], i: &mut usize) -> Result<String, String> {
    *i += 1; let mut s = String::new();
    while *i < b.len() { let c = b[*i]; *i += 1;
        match c { '"' => return Ok(s), '\\' => { if *i >= b.len() { break; } let e = b[*i]; *i += 1;
            match e { '"' => s.push('"'), '\\' => s.push('\\'), '/' => s.push('/'), 'n' => s.push('\n'), 'r' => s.push('\r'), 't' => s.push('\t'), 'b' => s.push('\u{0008}'), 'f' => s.push('\u{000c}'),
                'u' => { if *i + 4 > b.len() { return Err("bad \\u".into()); }
                    let hex: String = b[*i..*i + 4].iter().collect(); *i += 4;
                    let code = u32::from_str_radix(&hex, 16).map_err(|_| "bad \\u")?;
                    s.push(char::from_u32(code).unwrap_or('\u{fffd}')); }
                _ => return Err("bad escape".into()) } }
            c => s.push(c) } }
    Err("unterminated string".into())
}
fn number(b: &[char], i: &mut usize) -> Result<Json, String> {
    let start = *i;
    while *i < b.len() && (b[*i].is_ascii_digit() || "-+.eE".contains(b[*i])) { *i += 1; }
    if start == *i { return Err("invalid JSON value".into()); }
    let s: String = b[start..*i].iter().collect();
    s.parse::<f64>().map(Json::Num).map_err(|_| "invalid number".to_string())
}
