// Trilingual dictionaries: identical key sets in en/pt/es (tested).
pub const EN: &[(&str, &str)] = &[
    ("alert_many_stairs", "More stairs than your maximum"),
    ("alert_med_during_travel", "Medication time falls during a travel leg"),
    ("alert_no_seating", "No seating at this stop"),
    ("alert_rest_overdue", "Too long without a proper rest"),
    ("alerts", "Alerts"),
    ("arrive", "arrive"),
    ("depart", "leave"),
    ("detailHint", "Tap a stop in the hero to inspect it."),
    ("error", "Could not plan. Check the values and try again."),
    ("fP1", "Rest at least every (minutes)"),
    ("fP2", "Maximum stairs per stop"),
    ("fStart", "Start time"),
    ("finish", "Finish"),
    ("footer", "ARA 1835 · runs only on 127.0.0.1 · no account, no telemetry, no external network."),
    ("hero", "Quiet lounge chairs"),
    ("limits", "Honest limits: this planner only schedules the medication times and limits you enter; it is not medical advice and does not replace your doctor, pharmacist or travel assistance services. Confirm accessibility with each venue."),
    ("loadDemo", "Reload demo plan"),
    ("loading", "Loading demo plan…"),
    ("minutes", "min"),
    ("noAlerts", "No alerts in this plan."),
    ("planBtn", "Plan it"),
    ("planHint", "Adjust the settings and re-plan the demo stops. Nothing leaves this machine."),
    ("planTitle", "Re-plan with your settings"),
    ("rec_book_assistance", "Book station/airport assistance in advance."),
    ("rec_carry_meds", "Carry medication in hand luggage, not in checked bags."),
    ("rec_plan_rests", "Plan seated rests before the longest stretch."),
    ("rec_skip_stairs", "Skip or replace stops above your stair maximum."),
    ("recommendations", "Recommended next steps"),
    ("result", "Result"),
    ("score", "Plan score"),
    ("stops", "Stops"),
    ("subtitle", "Comfortable pacing planner: rest intervals, medication times, stairs and seating stop by stop."),
    ("sum1", "Medication times"),
    ("sum2", "Seated rests"),
    ("timeline", "Timeline"),
    ("title", "Senior Travel Planner"),
    ("totalTime", "Total time"),
];
pub const PT: &[(&str, &str)] = &[
    ("alert_many_stairs", "Mais degraus que o seu máximo"),
    ("alert_med_during_travel", "Horário de remédio cai durante um trecho"),
    ("alert_no_seating", "Sem assentos nesta parada"),
    ("alert_rest_overdue", "Tempo demais sem descanso de verdade"),
    ("alerts", "Alertas"),
    ("arrive", "chega"),
    ("depart", "sai"),
    ("detailHint", "Toque numa parada no destaque para inspecionar."),
    ("error", "Não foi possível planejar. Confira os valores e tente de novo."),
    ("fP1", "Descanso pelo menos a cada (minutos)"),
    ("fP2", "Máximo de degraus por parada"),
    ("fStart", "Horário de início"),
    ("finish", "Termina"),
    ("footer", "ARA 1835 · roda só em 127.0.0.1 · sem conta, sem telemetria, sem rede externa."),
    ("hero", "Poltronas da sala de estar tranquila"),
    ("limits", "Limites honestos: este planejador só agenda os horários de remédio e limites que você informa; não é conselho médico e não substitui seu médico, farmacêutico ou serviços de assistência em viagem. Confirme a acessibilidade em cada local."),
    ("loadDemo", "Recarregar plano demo"),
    ("loading", "Carregando plano demo…"),
    ("minutes", "min"),
    ("noAlerts", "Nenhum alerta neste plano."),
    ("planBtn", "Planejar"),
    ("planHint", "Ajuste os valores e repleneje as paradas demo. Nada sai desta máquina."),
    ("planTitle", "Replanejar com seus ajustes"),
    ("rec_book_assistance", "Reserve assistência em estação/aeroporto com antecedência."),
    ("rec_carry_meds", "Leve os remédios na bagagem de mão, não na despachada."),
    ("rec_plan_rests", "Planeje descansos sentado antes do trecho mais longo."),
    ("rec_skip_stairs", "Pule ou troque paradas acima do seu máximo de degraus."),
    ("recommendations", "Próximos passos recomendados"),
    ("result", "Resultado"),
    ("score", "Nota do plano"),
    ("stops", "Paradas"),
    ("subtitle", "Planejador de ritmo confortável: intervalos de descanso, horários de remédio, escadas e assentos parada a parada."),
    ("sum1", "Horários de remédio"),
    ("sum2", "Descansos sentado"),
    ("timeline", "Linha do tempo"),
    ("title", "Viagem Sênior Planejada"),
    ("totalTime", "Tempo total"),
];
pub const ES: &[(&str, &str)] = &[
    ("alert_many_stairs", "Más escalones que tu máximo"),
    ("alert_med_during_travel", "La hora de medicación cae durante un tramo"),
    ("alert_no_seating", "Sin asientos en esta parada"),
    ("alert_rest_overdue", "Demasiado tiempo sin un descanso de verdad"),
    ("alerts", "Alertas"),
    ("arrive", "llega"),
    ("depart", "sale"),
    ("detailHint", "Toca una parada en el destacado para inspeccionarla."),
    ("error", "No se pudo planificar. Revisa los valores e inténtalo de nuevo."),
    ("fP1", "Descanso al menos cada (minutos)"),
    ("fP2", "Máximo de escalones por parada"),
    ("fStart", "Hora de inicio"),
    ("finish", "Termina"),
    ("footer", "ARA 1835 · funciona solo en 127.0.0.1 · sin cuenta, sin telemetría, sin red externa."),
    ("hero", "Sillones de la sala tranquila"),
    ("limits", "Límites honestos: este planificador solo agenda los horarios de medicación y límites que introduces; no es consejo médico y no reemplaza a tu médico, farmacéutico ni servicios de asistencia en viaje. Confirma la accesibilidad en cada lugar."),
    ("loadDemo", "Recargar plan demo"),
    ("loading", "Cargando plan demo…"),
    ("minutes", "min"),
    ("noAlerts", "Sin alertas en este plan."),
    ("planBtn", "Planificar"),
    ("planHint", "Ajusta los valores y replanifica las paradas demo. Nada sale de esta máquina."),
    ("planTitle", "Replanificar con tus ajustes"),
    ("rec_book_assistance", "Reserva asistencia en estación/aeropuerto con antelación."),
    ("rec_carry_meds", "Lleva la medicación en el equipaje de mano, no en el facturado."),
    ("rec_plan_rests", "Planifica descansos sentado antes del tramo más largo."),
    ("rec_skip_stairs", "Omite o cambia paradas por encima de tu máximo de escalones."),
    ("recommendations", "Próximos pasos recomendados"),
    ("result", "Resultado"),
    ("score", "Nota del plan"),
    ("stops", "Paradas"),
    ("subtitle", "Planificador de ritmo cómodo: intervalos de descanso, horarios de medicación, escaleras y asientos parada a parada."),
    ("sum1", "Horas de medicación"),
    ("sum2", "Descansos sentado"),
    ("timeline", "Línea de tiempo"),
    ("title", "Viaje Sénior Planificado"),
    ("totalTime", "Tiempo total"),
];

pub fn dict_json() -> String {
    let one = |d: &[(&str, &str)]| format!("{{{}}}", d.iter()
        .map(|(k, v)| format!("\"{}\":\"{}\"", k, crate::json::escape(v))).collect::<Vec<_>>().join(","));
    format!("{{\"en\":{},\"pt\":{},\"es\":{}}}", one(EN), one(PT), one(ES))
}
pub fn page() -> String { PAGE.replace("__DICT__", &dict_json()) }

const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 1835</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,'Segoe UI',sans-serif;color:#f1f5f9;
background:radial-gradient(900px 480px at 85% -10%,#cbd5e133,transparent 60%),radial-gradient(700px 420px at -10% 110%,#cbd5e122,transparent 60%),#0b0f17;min-height:100vh}
.wrap{max-width:1180px;margin:0 auto;padding:26px 18px 44px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start;justify-content:space-between}
h1{margin:0;font-size:clamp(28px,4.4vw,46px);letter-spacing:-.02em}
.sub{color:#b6c2d4;max-width:720px;line-height:1.5;margin:8px 0 0}
.pill{display:inline-block;padding:5px 12px;border:1px solid #cbd5e1;color:#cbd5e1;border-radius:999px;font-size:13px;font-weight:700;letter-spacing:.06em;text-transform:uppercase}
.langs{display:flex;gap:6px;background:#ffffff12;border:1px solid #ffffff26;padding:5px;border-radius:999px;backdrop-filter:blur(10px)}
.langs button{border:0;background:transparent;color:#cbd5e1;padding:7px 16px;border-radius:999px;font-weight:800;cursor:pointer}
.langs button.on{background:#cbd5e1;color:#111827}
.hero{margin-top:20px;background:linear-gradient(145deg,#ffffff14,#ffffff06);border:1px solid #ffffff24;border-radius:26px;padding:18px;backdrop-filter:blur(14px);box-shadow:0 24px 60px #0008}
.heroSvg{width:100%;height:auto;display:block}
.chips{display:flex;flex-wrap:wrap;gap:8px;margin-top:12px}
.chip{border:1px solid #ffffff30;background:#0f172acc;color:#e2e8f0;border-radius:999px;padding:8px 14px;cursor:pointer;font-weight:650}
.chip.on{background:#cbd5e1;color:#111827;border-color:#cbd5e1}
.detail{margin-top:12px;color:#dbe7f5;line-height:1.55;min-height:24px}
.grid{display:grid;grid-template-columns:.9fr 1.1fr;gap:18px;margin-top:18px}
.card{background:linear-gradient(160deg,#ffffff12,#ffffff05);border:1px solid #ffffff22;border-radius:24px;padding:20px;backdrop-filter:blur(14px)}
.card h2{margin:0 0 14px;font-size:20px}
.big{font-size:76px;font-weight:900;line-height:1;color:#cbd5e1}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(130px,1fr));gap:12px;margin-top:16px}
.stat{background:#0f172a99;border:1px solid #ffffff1c;border-radius:16px;padding:12px}
.stat b{display:block;font-size:24px;margin-top:4px}.stat span{color:#9fb0c6;font-size:13px}
.stop{display:flex;flex-wrap:wrap;gap:8px;justify-content:space-between;padding:11px 0;border-bottom:1px solid #ffffff14}
.stop:last-child{border-bottom:0}.stop .when{color:#cbd5e1;font-weight:800;font-variant-numeric:tabular-nums}
.stop .note{color:#9fb0c6;width:100%;font-size:14px}
.alert{border-left:4px solid #cbd5e1;background:#ffffff0d;border-radius:10px;padding:10px 12px;margin:8px 0}
ul{margin:8px 0;padding-left:20px;line-height:1.6;color:#dbe7f5}
form{display:grid;gap:12px}.fld{display:grid;gap:6px;color:#cbd5e1;font-weight:650}
.fld input[type=number],.fld input[type=time]{background:#0f172a;border:1px solid #ffffff2e;color:#fff;border-radius:12px;padding:11px 12px;font-size:16px;width:100%}
.fld.check{display:flex;align-items:center;gap:10px}.fld.check input{width:20px;height:20px;accent-color:#cbd5e1}
.go{background:#cbd5e1;color:#111827;border:0;border-radius:999px;padding:13px 20px;font-weight:900;font-size:16px;cursor:pointer}
.ghost{background:transparent;color:#cbd5e1;border:1px solid #cbd5e1;border-radius:999px;padding:11px 18px;font-weight:800;cursor:pointer}
.limits{color:#9fb0c6;line-height:1.6}footer{color:#7d8da3;margin-top:22px;font-size:14px}
@media(max-width:820px){.grid{grid-template-columns:1fr}.big{font-size:58px}}
</style></head><body><div class="wrap">
<header><div><span class="pill" data-i18n="hero"></span><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<section class="hero"><svg viewBox="0 0 740 130" class="heroSvg" aria-hidden="true"><g transform="translate(30,30)"><path d="M14 78 V34 Q14 8 44 8 H62 Q92 8 92 34 V78" fill="#cbd5e1" opacity="0.95"/><rect x="2" y="62" width="102" height="26" rx="12" fill="#ffffff1f" stroke="#ffffff40"/><rect x="18" y="88" width="10" height="18" fill="#94a3b8"/><rect x="78" y="88" width="10" height="18" fill="#94a3b8"/><circle cx="53" cy="42" r="13" fill="#f8fafc" opacity=".9"/></g><g transform="translate(152,30)"><path d="M14 78 V34 Q14 8 44 8 H62 Q92 8 92 34 V78" fill="#cbd5e1" opacity="0.84"/><rect x="2" y="62" width="102" height="26" rx="12" fill="#ffffff1f" stroke="#ffffff40"/><rect x="18" y="88" width="10" height="18" fill="#94a3b8"/><rect x="78" y="88" width="10" height="18" fill="#94a3b8"/><circle cx="53" cy="42" r="13" fill="#f8fafc" opacity=".9"/></g><g transform="translate(274,30)"><path d="M14 78 V34 Q14 8 44 8 H62 Q92 8 92 34 V78" fill="#cbd5e1" opacity="0.73"/><rect x="2" y="62" width="102" height="26" rx="12" fill="#ffffff1f" stroke="#ffffff40"/><rect x="18" y="88" width="10" height="18" fill="#94a3b8"/><rect x="78" y="88" width="10" height="18" fill="#94a3b8"/><circle cx="53" cy="42" r="13" fill="#f8fafc" opacity=".9"/></g><g transform="translate(396,30)"><path d="M14 78 V34 Q14 8 44 8 H62 Q92 8 92 34 V78" fill="#cbd5e1" opacity="0.62"/><rect x="2" y="62" width="102" height="26" rx="12" fill="#ffffff1f" stroke="#ffffff40"/><rect x="18" y="88" width="10" height="18" fill="#94a3b8"/><rect x="78" y="88" width="10" height="18" fill="#94a3b8"/><circle cx="53" cy="42" r="13" fill="#f8fafc" opacity=".9"/></g><g transform="translate(518,30)"><path d="M14 78 V34 Q14 8 44 8 H62 Q92 8 92 34 V78" fill="#cbd5e1" opacity="0.51"/><rect x="2" y="62" width="102" height="26" rx="12" fill="#ffffff1f" stroke="#ffffff40"/><rect x="18" y="88" width="10" height="18" fill="#94a3b8"/><rect x="78" y="88" width="10" height="18" fill="#94a3b8"/><circle cx="53" cy="42" r="13" fill="#f8fafc" opacity=".9"/></g><g transform="translate(640,30)"><path d="M14 78 V34 Q14 8 44 8 H62 Q92 8 92 34 V78" fill="#cbd5e1" opacity="0.40"/><rect x="2" y="62" width="102" height="26" rx="12" fill="#ffffff1f" stroke="#ffffff40"/><rect x="18" y="88" width="10" height="18" fill="#94a3b8"/><rect x="78" y="88" width="10" height="18" fill="#94a3b8"/><circle cx="53" cy="42" r="13" fill="#f8fafc" opacity=".9"/></g><path d="M16 118 H724" stroke="#cbd5e1" stroke-width="3" opacity=".55"/></svg><div class="chips" id="chips"></div><p class="detail" id="detail"></p></section>
<div class="grid">
<section class="card"><h2 data-i18n="score"></h2><div class="big" id="score">–</div>
<div class="stats">
<div class="stat"><span data-i18n="finish"></span><b id="finish">–</b></div>
<div class="stat"><span data-i18n="totalTime"></span><b id="total">–</b></div>
<div class="stat"><span data-i18n="stops"></span><b id="count">–</b></div>
<div class="stat"><span data-i18n="sum1"></span><b id="sum1">–</b></div>
<div class="stat"><span data-i18n="sum2"></span><b id="sum2">–</b></div>
</div>
<h2 style="margin-top:22px" data-i18n="alerts"></h2><div id="alerts"></div>
<h2 style="margin-top:22px" data-i18n="recommendations"></h2><ul id="recs"></ul></section>
<section class="card"><h2 data-i18n="timeline"></h2><div id="stops"></div>
<h2 style="margin-top:24px" data-i18n="planTitle"></h2><p class="limits" data-i18n="planHint"></p>
<form id="form">
<label class="fld"><span data-i18n="fStart"></span><input id="in-start" type="time" value="09:30"></label>
<label class="fld"><span data-i18n="fP1"></span><input id="in-restEveryMin" type="number" value="90"></label><label class="fld"><span data-i18n="fP2"></span><input id="in-maxStairs" type="number" value="10"></label>
<button class="go" type="submit" data-i18n="planBtn"></button>
<button class="ghost" type="button" id="reload" data-i18n="loadDemo"></button>
<p class="detail" id="msg"></p></form></section>
</div>
<section class="card" style="margin-top:18px"><p class="limits" data-i18n="limits"></p></section>
<footer data-i18n="footer"></footer></div>
<script>
var DICIONARIOS = __DICT__;
var lang = localStorage.getItem('ara1835-lang') || 'en';
if (!DICIONARIOS[lang]) lang = 'en';
var demoInput = null, plan = null, selected = 0;
function t(k){ return DICIONARIOS[lang][k] || k; }
function applyLang(){
  document.documentElement.lang = lang === 'pt' ? 'pt-BR' : lang;
  document.title = 'ARA 1835 · ' + t('title');
  document.querySelectorAll('[data-i18n]').forEach(function(el){ el.textContent = t(el.getAttribute('data-i18n')); });
  document.querySelectorAll('.langs button').forEach(function(b){ b.classList.toggle('on', b.getAttribute('data-lang') === lang); });
  if (plan) render();
}
document.querySelectorAll('.langs button').forEach(function(b){
  b.addEventListener('click', function(){ lang = b.getAttribute('data-lang'); localStorage.setItem('ara1835-lang', lang); applyLang(); });
});
function esc(s){ return String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;'); }
function render(){
  document.getElementById('score').textContent = Math.round(plan.score);
  document.getElementById('finish').textContent = plan.finish;
  document.getElementById('total').textContent = plan.totalMin + ' ' + t('minutes');
  document.getElementById('count').textContent = plan.items.length;
  document.getElementById('sum1').textContent = plan.summary[0].value;
  document.getElementById('sum2').textContent = plan.summary[1].value;
  var chips = document.getElementById('chips'); chips.innerHTML = '';
  plan.items.forEach(function(it, i){
    var b = document.createElement('button'); b.className = 'chip' + (i === selected ? ' on' : '');
    b.textContent = (i + 1) + '. ' + it.name;
    b.addEventListener('click', function(){ selected = i; render(); });
    chips.appendChild(b);
  });
  var sel = plan.items[selected];
  document.getElementById('detail').textContent = sel ? (sel.name + ' · ' + t('arrive') + ' ' + sel.arrive + ' · ' + t('depart') + ' ' + sel.depart + (sel.note ? ' · ' + sel.note : '')) : t('detailHint');
  document.getElementById('stops').innerHTML = plan.items.map(function(it){
    return '<div class="stop"><span>' + esc(it.name) + '</span><span class="when">' + it.arrive + ' → ' + it.depart + '</span>' +
      (it.note ? '<span class="note">' + esc(it.note) + '</span>' : '') + '</div>';
  }).join('');
  document.getElementById('alerts').innerHTML = plan.alerts.length ? plan.alerts.map(function(al){
    return '<div class="alert"><strong>' + esc(t('alert_' + al.code)) + '</strong>' + (al.item ? ' — ' + esc(al.item) : '') + '</div>';
  }).join('') : '<p class="limits">' + esc(t('noAlerts')) + '</p>';
  document.getElementById('recs').innerHTML = plan.recommendations.map(function(r){ return '<li>' + esc(t('rec_' + r)) + '</li>'; }).join('');
}
function loadDemo(){
  document.getElementById('msg').textContent = t('loading');
  fetch('/api/demo').then(function(r){ return r.json(); }).then(function(d){
    demoInput = d.input; plan = d.plan; selected = 0;
    document.getElementById('msg').textContent = ''; render();
  }).catch(function(){ document.getElementById('msg').textContent = t('error'); });
}
document.getElementById('reload').addEventListener('click', loadDemo);
document.getElementById('form').addEventListener('submit', function(ev){
  ev.preventDefault(); if (!demoInput) return;
  var body = JSON.parse(JSON.stringify(demoInput));
  body.start = document.getElementById('in-start').value || body.start;
  body.restEveryMin = Number(document.getElementById('in-restEveryMin').value);
  body.maxStairs = Number(document.getElementById('in-maxStairs').value);
  fetch('/api/plan', {method:'POST', headers:{'Content-Type':'application/json'}, body: JSON.stringify(body)})
    .then(function(r){ if (!r.ok) throw new Error('bad'); return r.json(); })
    .then(function(d){ plan = d; selected = 0; document.getElementById('msg').textContent = t('result') + ': ' + Math.round(plan.score) + '/100'; render(); })
    .catch(function(){ document.getElementById('msg').textContent = t('error'); });
});
applyLang(); loadDemo();
</script></body></html>
"##;
