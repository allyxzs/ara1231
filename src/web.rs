pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1231</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;background:radial-gradient(900px 500px at 85% -10%,#a8c3a033,transparent),#14201a;color:#f4f6f8;min-height:100vh}
.wrap{max-width:1180px;margin:0 auto;padding:28px 20px 40px}header{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start;justify-content:space-between}
h1{font-size:clamp(28px,4.5vw,46px);margin:6px 0 8px;line-height:1.05}.sub{color:#c7ced6;max-width:680px;line-height:1.5;margin:0}
.badge{display:inline-block;padding:5px 12px;border:1px solid #a8c3a0;color:#a8c3a0;border-radius:999px;font-size:12px;letter-spacing:.12em;text-transform:uppercase}
.langs{display:flex;gap:6px;flex-wrap:wrap}.langs button{background:rgba(255,255,255,.06);color:#e8edf2;border:1px solid rgba(255,255,255,.18);padding:8px 14px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button[aria-pressed="true"]{background:#a8c3a0;color:#10131a;border-color:#a8c3a0}
.grid{display:grid;grid-template-columns:1fr 1fr;gap:18px;margin-top:24px}@media(max-width:820px){.grid{grid-template-columns:1fr}}
.card{background:rgba(255,255,255,.055);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:20px;backdrop-filter:blur(10px);box-shadow:0 18px 40px rgba(0,0,0,.35);min-width:0}
textarea{width:100%;min-height:230px;background:rgba(0,0,0,.35);color:#eaf2f8;border:1px solid rgba(255,255,255,.16);border-radius:14px;padding:14px;font-family:ui-monospace,monospace;font-size:13px;resize:vertical}
.btns{display:flex;gap:10px;flex-wrap:wrap;margin-top:14px}button.act{background:#a8c3a0;color:#10131a;border:0;padding:12px 20px;border-radius:999px;font-weight:800;cursor:pointer}
button.ghost{background:transparent;color:#a8c3a0;border:1px solid #a8c3a0;padding:12px 20px;border-radius:999px;font-weight:700;cursor:pointer}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px}.metric{background:rgba(0,0,0,.28);border-radius:16px;padding:16px;min-width:0}
.metric b{display:block;font-size:clamp(24px,3.4vw,38px);color:#a8c3a0;overflow-wrap:anywhere}.metric span{color:#c7ced6;font-size:13px}
pre{white-space:pre-wrap;overflow-wrap:anywhere;background:rgba(0,0,0,.32);border-radius:14px;padding:14px;font-size:12.5px;max-height:340px;overflow:auto}
.note{color:#aeb8c2;line-height:1.55}footer{color:#8b96a3;margin-top:22px;font-size:13px;line-height:1.6}
</style></head><body><div class="wrap">
<header><div><span class="badge" data-i18n="badge"></span><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs" aria-label="Language / Idioma"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<section class="card" style="margin-top:22px"><strong data-i18n="hero"></strong><div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(190px,1fr));gap:12px;margin-top:14px">
<div style="border-left:5px solid #a8c3a0;background:rgba(0,0,0,.25);border-radius:12px;padding:14px"><b style="font-size:26px;color:#a8c3a0">1</b><br>Find bottleneck · Gargalo · Cuello</div>
<div style="border-left:5px solid #a8c3a0aa;background:rgba(0,0,0,.25);border-radius:12px;padding:14px"><b style="font-size:26px;color:#a8c3a0">2</b><br>Pareto of causes · Causas</div>
<div style="border-left:5px solid #a8c3a066;background:rgba(0,0,0,.25);border-radius:12px;padding:14px"><b style="font-size:26px;color:#a8c3a0">3</b><br>Prioritized actions · Ações · Acciones</div></div></section>
<main class="grid">
<section class="card"><h2 data-i18n="input"></h2><textarea id="inp" spellcheck="false"></textarea>
<div class="btns"><button class="act" id="run" data-i18n="run"></button><button class="ghost" id="demo" data-i18n="demo"></button></div>
<p class="note" data-i18n="note"></p></section>
<section class="card"><h2 data-i18n="results"></h2><div class="metrics">
<div class="metric"><b id="v1">—</b><span data-i18n="m1"></span></div><div class="metric"><b id="v2">—</b><span data-i18n="m2"></span></div>
<div class="metric"><b id="v3">—</b><span data-i18n="m3"></span></div><div class="metric"><b id="v4">—</b><span data-i18n="m4"></span></div></div>
<p id="status" class="note" data-i18n="waiting"></p><pre id="out"></pre></section></main>
<footer><span data-i18n="footer"></span> · 127.0.0.1:12310</footer></div>
<script>
const I18N={"en": {"title": "ARA 1231 · Factory Quality Consultant", "subtitle": "Diagnose factory quality bottlenecks and get prioritized improvement suggestions from station times, capacity and defect causes (Pareto).", "badge": "ARA 12xx · Quality diagnosis", "input": "Line data (JSON)", "run": "Run diagnosis", "demo": "Load demo", "results": "Diagnosis at a glance", "waiting": "The offline demo runs automatically.", "done": "Diagnosis complete.", "error": "Could not diagnose", "m1": "Bottleneck lead time (min)", "m2": "Top cause share %", "m3": "Stations over capacity", "m4": "Recommendations", "note": "Heuristic guidance from the numbers you provide — validate on the floor before changing the process; it is not an engineering or safety sign-off.", "footer": "Local and private · no cloud, no telemetry", "hero": "Diagnostic steps"}, "pt": {"title": "ARA 1231 · Consultor de Qualidade de Fábrica", "subtitle": "Diagnostique gargalos de qualidade de fábrica e receba sugestões de melhoria priorizadas a partir de tempos, capacidade e causas de defeitos (Pareto).", "badge": "ARA 12xx · Diagnóstico de qualidade", "input": "Dados da linha (JSON)", "run": "Rodar diagnóstico", "demo": "Carregar demo", "results": "Diagnóstico em resumo", "waiting": "A demo offline roda automaticamente.", "done": "Diagnóstico concluído.", "error": "Não foi possível diagnosticar", "m1": "Lead time do gargalo (min)", "m2": "Maior causa %", "m3": "Estações acima da capacidade", "m4": "Recomendações", "note": "Orientação heurística a partir dos números informados — valide no chão de fábrica antes de mudar o processo; não é aprovação de engenharia ou segurança.", "footer": "Local e privado · sem nuvem, sem telemetria", "hero": "Etapas do diagnóstico"}, "es": {"title": "ARA 1231 · Consultor de Calidad de Fábrica", "subtitle": "Diagnostica cuellos de botella de calidad de fábrica y recibe sugerencias de mejora priorizadas desde tiempos, capacidad y causas de defectos (Pareto).", "badge": "ARA 12xx · Diagnóstico de calidad", "input": "Datos de la línea (JSON)", "run": "Ejecutar diagnóstico", "demo": "Cargar demo", "results": "Diagnóstico en resumen", "waiting": "La demo sin conexión se ejecuta automáticamente.", "done": "Diagnóstico completado.", "error": "No se pudo diagnosticar", "m1": "Lead time del cuello (min)", "m2": "Causa principal %", "m3": "Estaciones sobre capacidad", "m4": "Recomendaciones", "note": "Orientación heurística desde los números que aportes: valida en planta antes de cambiar el proceso; no es aprobación de ingeniería ni de seguridad.", "footer": "Local y privado · sin nube, sin telemetría", "hero": "Pasos del diagnóstico"}};
const DEMO_INPUT={"stations": [{"name": "Cutting", "cycleMinutes": 4, "waitMinutes": 2, "defectsPer1000": 6, "capacityPerDay": 900, "demandPerDay": 720}, {"name": "Welding", "cycleMinutes": 9, "waitMinutes": 14, "defectsPer1000": 18, "capacityPerDay": 520, "demandPerDay": 720}, {"name": "Painting", "cycleMinutes": 7, "waitMinutes": 5, "defectsPer1000": 11, "capacityPerDay": 640, "demandPerDay": 720}, {"name": "Assembly", "cycleMinutes": 6, "waitMinutes": 3, "defectsPer1000": 4, "capacityPerDay": 800, "demandPerDay": 720}], "causes": [{"cause": "Misalignment", "count": 46}, {"cause": "Porosity", "count": 28}, {"cause": "Scratches", "count": 15}, {"cause": "Missing parts", "count": 7}, {"cause": "Other", "count": 4}]};
const KEY="ara1231-lang";let lang=localStorage.getItem(KEY)||"en";if(!I18N[lang])lang="en";
const $=id=>document.getElementById(id);
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;document.title=I18N[lang].title;
document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
document.querySelectorAll("[data-lang]").forEach(b=>b.setAttribute("aria-pressed",String(b.dataset.lang===lang)));}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem(KEY,lang);apply();});
function fmt(v){return typeof v==="number"?v.toLocaleString(lang==="en"?"en-US":lang==="pt"?"pt-BR":"es-ES",{maximumFractionDigits:2}):String(v);}
async function run(){try{const body=JSON.parse($("inp").value);
const r=await fetch("/api/diagnose",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});
const data=await r.json();if(!r.ok)throw new Error(data.error||r.status);
(data.metrics||[]).forEach((v,i)=>$("v"+(i+1)).textContent=fmt(v));
$("status").textContent=I18N[lang].done;$("out").textContent=JSON.stringify(data,null,2);
}catch(e){$("status").textContent=I18N[lang].error+": "+e.message;}}
$("run").onclick=run;$("demo").onclick=()=>{$("inp").value=JSON.stringify(DEMO_INPUT,null,2);run();};
$("inp").value=JSON.stringify(DEMO_INPUT,null,2);apply();run();
</script></body></html>"##;
