//! Trilingual page for ARA 1075 (EN default, PT, ES).
pub const PAGE: &str = r###"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1075 — Bridge Monitor</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 12% -10%,#123a63,transparent),radial-gradient(820px 520px at 112% 112%,#0a2a4a,transparent),#070d16;color:#eef6ff}
.wrap{max-width:1180px;margin:auto;padding:22px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#d7e9f7;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#6cb2ff,#38bdf8);color:#081018}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px}.sub{color:#a9c2d8;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.35);margin-top:18px}
.grid{display:grid;grid-template-columns:minmax(300px,1.25fr) minmax(260px,1fr);gap:18px}
@media(max-width:840px){.grid{grid-template-columns:1fr}}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(140px,1fr));gap:14px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:16px}
.kpi b{font-size:32px;display:block;overflow-wrap:anywhere}.kpi span{color:#a9c2d8;font-size:12px;text-transform:uppercase;letter-spacing:.08em}
.big{font-size:clamp(42px,7vw,68px);font-weight:800;line-height:1}
.row{display:flex;flex-wrap:wrap;gap:10px;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;border-left:6px solid #6cb2ff;cursor:pointer}
.row.sel{outline:2px solid #6cb2ff}
.row.critical,.row.avoid{border-left-color:#ff5a5a}.row.alert,.row.caution{border-left-color:#ffb340}
.row.attention{border-left-color:#facc15}.row.normal,.row.proceed{border-left-color:#34d399}
.bar{height:12px;border-radius:99px;background:rgba(255,255,255,.15);overflow:hidden;margin-top:8px}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#6cb2ff,#38bdf8)}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#050b13;color:#eef6ff;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,#6cb2ff,#38bdf8);color:#081018;cursor:pointer;margin-top:12px}
.note{color:#93aec4;font-size:14px;line-height:1.55;margin-top:16px}
ul.check{list-style:none;padding:0}ul.check li{padding:10px 14px;margin-top:8px;border-radius:14px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.1)}
ul.check li:before{content:"✓ ";color:#6cb2ff;font-weight:800}
.steps{display:grid;grid-template-columns:repeat(auto-fit,minmax(180px,1fr));gap:14px}
.step{border-radius:22px;padding:18px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12)}
.step .n{width:44px;height:44px;border-radius:50%;display:grid;place-items:center;font-weight:800;font-size:20px;background:linear-gradient(135deg,#6cb2ff,#38bdf8);color:#081018}
.matrix{display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:14px}
.risk{border-radius:22px;padding:18px;background:rgba(255,255,255,.06);border:2px solid #666}
.risk.red{border-color:#ff5a5a}.risk.amber{border-color:#ffb340}.risk.green{border-color:#34d399}
.risk b{font-size:40px;display:block;margin-top:6px}
svg.hero{width:100%;height:auto;display:block}
.chips{display:flex;flex-wrap:wrap;gap:8px}.chip{border:1px solid rgba(255,255,255,.2);background:rgba(255,255,255,.07);color:#eef6ff;border-radius:999px;padding:8px 14px;cursor:pointer;font-weight:700}
.chip.on{background:linear-gradient(90deg,#6cb2ff,#38bdf8);color:#081018;border-color:transparent}
</style></head>
<body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1075</strong></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="grid">
<section class="card"><h2 data-i18n="hero"></h2>
<svg class="hero" viewBox="0 0 640 300" role="img" aria-label="bridge span">
<line x1="170" y1="40" x2="170" y2="250" stroke="#6cb2ff" stroke-width="12"/>
<line x1="470" y1="40" x2="470" y2="250" stroke="#6cb2ff" stroke-width="12"/>
<g stroke="#38bdf8" stroke-width="2" opacity="0.8">
<line x1="170" y1="45" x2="40" y2="200"/><line x1="170" y1="45" x2="110" y2="200"/><line x1="170" y1="45" x2="240" y2="200"/><line x1="170" y1="45" x2="320" y2="200"/>
<line x1="470" y1="45" x2="600" y2="200"/><line x1="470" y1="45" x2="530" y2="200"/><line x1="470" y1="45" x2="400" y2="200"/><line x1="470" y1="45" x2="320" y2="200"/></g>
<line x1="20" y1="200" x2="620" y2="200" stroke="#ffffff" stroke-width="10"/>
<path d="M60 262 q30 -16 60 0 t60 0 t60 0 t60 0 t60 0 t60 0 t60 0 t60 0 t60 0" fill="none" stroke="#38bdf8" stroke-width="5"/>
<g id="sensors"></g></svg>
<div class="big"><span id="worstval">–</span></div>
<p><span data-i18n="worst"></span>: <strong id="worst">–</strong></p></section>
<section class="card"><h2 data-i18n="indicators"></h2><div class="kpis">
<div class="kpi"><span data-i18n="bridges"></span><b id="k-count">–</b></div>
<div class="kpi"><span data-i18n="meanvib"></span><b id="k-vib">–</b></div>
<div class="kpi"><span data-i18n="maxload"></span><b id="k-load">–</b></div>
<div class="kpi"><span data-i18n="alerts"></span><b id="k-alerts">–</b></div></div>
<h2 data-i18n="alertlist"></h2><div id="rows"></div></section></div>
<section class="card"><h2 data-i18n="tryit"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button>
<p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={"en":{"title":"Bridge Monitor","subtitle":"A local span-monitoring panel: vibration, load and inspection age per bridge, with alerts — private and offline.","hero":"Schematic span","indicators":"Indicators","bridges":"Bridges","meanvib":"Mean vibration mm/s","maxload":"Max load %","alerts":"Active alerts","alertlist":"Bridges by severity","worst":"Worst bridge","tryit":"Analyze your bridges","tryhint":"Paste JSON like the example ({\"bridges\":[...]}) and analyze locally.","analyze":"Analyze","limits":"Honest limits: a local organizer of indicators you provide. It does not replace structural inspection by qualified engineers or official bridge-monitoring programs; if you suspect a real risk, contact the responsible authority.","normal":"normal","attention":"attention","alert":"alert","critical":"critical","vibration":"vibration","load":"load","inspection":"inspection","days":"d ago","span":"span","ok":"Analysis updated.","err":"Invalid JSON or bridges."},"pt":{"title":"Monitor de Pontes","subtitle":"Painel local de monitoramento de vãos: vibração, carga e idade da inspeção por ponte, com alertas — privado e offline.","hero":"Vão esquemático","indicators":"Indicadores","bridges":"Pontes","meanvib":"Vibração média mm/s","maxload":"Carga máxima %","alerts":"Alertas ativos","alertlist":"Pontes por gravidade","worst":"Ponte mais crítica","tryit":"Analise suas pontes","tryhint":"Cole JSON como o exemplo ({\"bridges\":[...]}) e analise localmente.","analyze":"Analisar","limits":"Limites honestos: organizador local dos indicadores que você fornece. Não substitui inspeção estrutural por engenheiros qualificados nem programas oficiais de monitoramento de pontes; se suspeitar de risco real, contate o órgão responsável.","normal":"normal","attention":"atenção","alert":"alerta","critical":"crítico","vibration":"vibração","load":"carga","inspection":"inspeção","days":"d atrás","span":"vão","ok":"Análise atualizada.","err":"JSON ou pontes inválidas."},"es":{"title":"Monitor de Puentes","subtitle":"Panel local de monitoreo de vanos: vibración, carga y edad de la inspección por puente, con alertas — privado y sin conexión.","hero":"Vano esquemático","indicators":"Indicadores","bridges":"Puentes","meanvib":"Vibración media mm/s","maxload":"Carga máxima %","alerts":"Alertas activas","alertlist":"Puentes por gravedad","worst":"Puente más crítico","tryit":"Analiza tus puentes","tryhint":"Pega JSON como el ejemplo ({\"bridges\":[...]}) y analiza localmente.","analyze":"Analizar","limits":"Límites honestos: organizador local de los indicadores que aportas. No sustituye la inspección estructural por ingenieros calificados ni los programas oficiales de monitoreo de puentes; si sospechas un riesgo real, contacta al organismo responsable.","normal":"normal","attention":"atención","alert":"alerta","critical":"crítico","vibration":"vibración","load":"carga","inspection":"inspección","days":"d atrás","span":"vano","ok":"Análisis actualizado.","err":"JSON o puentes no válidos."}};
let lang=localStorage.getItem("ara1075-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const d=data,t=I18N[lang];
 const col={critical:"#ff5a5a",alert:"#ffb340",attention:"#facc15",normal:"#34d399"};
 document.getElementById("worst").textContent=d.worst;
 const w=d.reports[0];
 document.getElementById("worstval").textContent=w.vibration_mm_s.toFixed(1)+" mm/s";
 document.getElementById("k-count").textContent=d.count;
 document.getElementById("k-vib").textContent=d.mean_vibration_mm_s.toFixed(2);
 document.getElementById("k-load").textContent=d.max_load_pct.toFixed(0);
 document.getElementById("k-alerts").textContent=d.alert_count;
 document.getElementById("sensors").innerHTML=d.reports.map((r,i)=>{
  const x=90+i*(460/Math.max(1,d.reports.length-1||1));
  return '<circle cx="'+x+'" cy="200" r="13" fill="'+col[r.status]+'" stroke="#fff" stroke-width="3"><title>'+r.name+'</title></circle>';}).join("");
 document.getElementById("rows").innerHTML=d.reports.map(r=>
  '<div class="row '+r.status+'"><strong>'+r.name+'</strong><span>'+t.span+' '+r.span_m+' m · '+t.vibration+' '+r.vibration_mm_s.toFixed(1)+' mm/s · '+t.load+' '+r.load_pct.toFixed(0)+'% · '+t.inspection+' '+r.inspection_days_ago+t.days+' · <b>'+t[r.status]+'</b></span></div>').join("");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1075-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/analyze",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({"bridges": [{"name": "Ponte Aurora", "span_m": 420, "vibration_mm_s": 7.8, "load_pct": 96, "inspection_days_ago": 820}]},null,2);
apply();
</script></body></html>"###;
