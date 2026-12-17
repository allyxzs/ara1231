//! Diagnosis core: bottleneck, capacity pressure, Pareto of causes, recommendations.
use crate::json::{obj, Json};
pub const DEMO_JSON: &str = r#"{"stations": [{"name": "Cutting", "cycleMinutes": 4, "waitMinutes": 2, "defectsPer1000": 6, "capacityPerDay": 900, "demandPerDay": 720}, {"name": "Welding", "cycleMinutes": 9, "waitMinutes": 14, "defectsPer1000": 18, "capacityPerDay": 520, "demandPerDay": 720}, {"name": "Painting", "cycleMinutes": 7, "waitMinutes": 5, "defectsPer1000": 11, "capacityPerDay": 640, "demandPerDay": 720}, {"name": "Assembly", "cycleMinutes": 6, "waitMinutes": 3, "defectsPer1000": 4, "capacityPerDay": 800, "demandPerDay": 720}], "causes": [{"cause": "Misalignment", "count": 46}, {"cause": "Porosity", "count": 28}, {"cause": "Scratches", "count": 15}, {"cause": "Missing parts", "count": 7}, {"cause": "Other", "count": 4}]}"#;
fn r2(v: f64) -> f64 { (v * 100.0).round() / 100.0 }
fn num(o: &Json, k: &str) -> Result<f64, String> {
    let v = o.get(k).and_then(|x| x.as_f64()).ok_or_else(|| format!("missing/invalid {}", k))?;
    if v < 0.0 { return Err(format!("{} cannot be negative", k)); }
    Ok(v)
}
pub fn diagnose(input: &Json) -> Result<Json, String> {
    let stations = input.get("stations").and_then(|x| x.as_arr()).ok_or("expected stations array")?;
    if stations.is_empty() || stations.len() > 50 { return Err("expected 1..50 stations".into()); }
    let mut rows = Vec::new(); let mut recs: Vec<Json> = Vec::new();
    let mut bottleneck = String::new(); let mut worst_lead = -1.0f64; let mut over = 0usize;
    for st in stations {
        let name = st.get("name").and_then(|x| x.as_str()).unwrap_or("station").to_string();
        let cycle = num(st, "cycleMinutes")?; let wait = num(st, "waitMinutes")?;
        let defects = num(st, "defectsPer1000")?; let cap = num(st, "capacityPerDay")?; let demand = num(st, "demandPerDay")?;
        if cap <= 0.0 { return Err("capacityPerDay must be > 0".into()); }
        let lead = cycle + wait; let util = demand / cap * 100.0;
        if lead > worst_lead { worst_lead = lead; bottleneck = name.clone(); }
        if util > 100.0 { over += 1; recs.push(Json::Str(format!("{}: demand is {:.0}% of capacity — add capacity, overtime or rebalance work.", name, util))); }
        else if util > 90.0 { recs.push(Json::Str(format!("{}: at {:.0}% of capacity — protect it with buffer stock and preventive maintenance.", name, util))); }
        if wait > cycle && wait >= 5.0 { recs.push(Json::Str(format!("{}: waiting ({:.0} min) exceeds cycle ({:.0} min) — review flow, batch sizes and handoffs.", name, wait, cycle))); }
        if defects >= 15.0 { recs.push(Json::Str(format!("{}: {:.0} defects/1000 — add in-process checks or poka-yoke at the source.", name, defects))); }
        rows.push(obj(vec![("name", Json::Str(name)), ("leadMinutes", Json::Num(r2(lead))), ("utilizationPct", Json::Num(r2(util))), ("defectsPer1000", Json::Num(defects))]));
    }
    let mut causes: Vec<(String, f64)> = Vec::new();
    if let Some(cs) = input.get("causes").and_then(|x| x.as_arr()) {
        for c in cs { causes.push((c.get("cause").and_then(|x| x.as_str()).unwrap_or("cause").to_string(), num(c, "count")?)); }
    }
    causes.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let total: f64 = causes.iter().map(|c| c.1).sum();
    let mut cum = 0.0; let mut pareto = Vec::new(); let mut top_share = 0.0;
    for (i, (name, count)) in causes.iter().enumerate() {
        let share = if total > 0.0 { count / total * 100.0 } else { 0.0 }; cum += share;
        if i == 0 { top_share = share; }
        pareto.push(obj(vec![("cause", Json::Str(name.clone())), ("count", Json::Num(*count)), ("sharePct", Json::Num(r2(share))), ("cumulativePct", Json::Num(r2(cum)))]));
    }
    if top_share >= 40.0 { if let Some((name, _)) = causes.first() { recs.push(Json::Str(format!("Pareto: '{}' is {:.0}% of defects — attack this cause first.", name, top_share))); } }
    if recs.is_empty() { recs.push(Json::Str("No critical signal: keep monitoring cycle, wait and defects weekly.".into())); }
    let nrec = recs.len() as f64;
    Ok(obj(vec![("agent", Json::Str("ara1231".into())), ("referenceDate", Json::Str("2026-12-17".into())),
        ("bottleneck", Json::Str(bottleneck)), ("stations", Json::Arr(rows)), ("pareto", Json::Arr(pareto)),
        ("recommendations", Json::Arr(recs)), ("metrics", Json::Arr(vec![Json::Num(r2(worst_lead)), Json::Num(r2(top_share)), Json::Num(over as f64), Json::Num(nrec)]))]))
}
pub fn demo() -> Json { diagnose(&crate::json::parse(DEMO_JSON).expect("demo json")).expect("demo diagnosis") }
pub fn grafico_svg() -> String {
    let d = demo(); let pareto = d.get("pareto").and_then(|x| x.as_arr()).cloned().unwrap_or_default();
    let max = pareto.iter().filter_map(|p| p.get("count").and_then(|x| x.as_f64())).fold(1.0f64, f64::max);
    let mut bars = String::new(); let mut cum_pts = String::new();
    for (i, p) in pareto.iter().enumerate() {
        let count = p.get("count").and_then(|x| x.as_f64()).unwrap_or(0.0);
        let cum = p.get("cumulativePct").and_then(|x| x.as_f64()).unwrap_or(0.0);
        let name = p.get("cause").and_then(|x| x.as_str()).unwrap_or("");
        let x = 70 + i * 160; let h = (count / max * 220.0).round() as i64; let y = 330 - h;
        bars.push_str(&format!("<rect x=\"{}\" y=\"{}\" width=\"90\" height=\"{}\" rx=\"8\" fill=\"#a8c3a0\"/><text x=\"{}\" y=\"358\" fill=\"#c7ced6\" font-size=\"15\" text-anchor=\"middle\">{}</text><text x=\"{}\" y=\"{}\" fill=\"#f4f6f8\" font-size=\"16\" font-weight=\"bold\" text-anchor=\"middle\">{:.0}</text>\n", x, y, h, x + 45, name, x + 45, y - 10, count));
        cum_pts.push_str(&format!("{},{} ", x + 45, 330 - (cum / 100.0 * 220.0).round() as i64));
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"900\" height=\"400\" viewBox=\"0 0 900 400\"><rect width=\"900\" height=\"400\" fill=\"#14201a\"/><text x=\"40\" y=\"50\" fill=\"#f4f6f8\" font-size=\"26\" font-weight=\"bold\" font-family=\"sans-serif\">ARA 1231 · Pareto of defect causes</text>\n{}<polyline points=\"{}\" fill=\"none\" stroke=\"#ffffff\" stroke-width=\"3\"/>\n</svg>\n", bars, cum_pts.trim())
}
