use crate::json::{obj, parse, fmt_num, Value};
pub const AGENT: &str = "ara1835";
pub const NUM: u32 = 1835;
pub const NAME: &str = "Senior Travel Planner";
pub const PORT: u16 = 18350;
pub const ACCENT: &str = "#cbd5e1";
pub const DATE: &str = "2026-12-18";
pub const DEMO_JSON: &str = r#"{"start": "09:30", "restEveryMin": 90, "maxStairs": 10, "items": [{"name": "Hotel breakfast and lobby", "travelMin": 5, "stayMin": 40, "stairs": 0, "seating": true, "shade": true}, {"name": "Garden museum", "travelMin": 15, "stayMin": 60, "stairs": 6, "seating": true, "shade": true}, {"name": "Old town viewpoint", "travelMin": 20, "stayMin": 25, "stairs": 34, "seating": false, "shade": false}, {"name": "Lunch at the quiet café", "travelMin": 12, "stayMin": 70, "stairs": 0, "seating": true, "shade": true}, {"name": "River promenade", "travelMin": 10, "stayMin": 45, "stairs": 2, "seating": true, "shade": false}, {"name": "Hotel lounge rest", "travelMin": 14, "stayMin": 60, "stairs": 0, "seating": true, "shade": true}], "meds": ["13:00", "19:00"]}"#;

pub fn clock(s: &str) -> f64 {
    let p: Vec<&str> = s.split(':').collect();
    if p.len() == 2 { p[0].parse::<f64>().unwrap_or(0.0) * 60.0 + p[1].parse::<f64>().unwrap_or(0.0) } else { 0.0 }
}
pub fn fmt_clock(mins: f64) -> String {
    let m = ((mins.round() as i64) % 1440 + 1440) % 1440;
    format!("{:02}:{:02}", m / 60, m % 60)
}
pub fn clamp(x: f64) -> f64 { x.max(0.0).min(100.0) }
pub fn round1(x: f64) -> f64 { (x * 10.0).round() / 10.0 }

pub struct Stop { pub name: String, pub arrive: f64, pub depart: f64, pub score: f64, pub note: String }
pub struct Plan {
    pub start: f64, pub finish: f64, pub score: f64,
    pub summary: Vec<String>, pub stops: Vec<Stop>,
    pub alerts: Vec<(String, String)>, pub recs: Vec<String>,
}
impl Plan {
    pub fn to_value(&self) -> Value {
        obj(vec![
            ("agent", Value::Str(AGENT.into())),
            ("start", Value::Str(fmt_clock(self.start))),
            ("finish", Value::Str(fmt_clock(self.finish))),
            ("totalMin", Value::Num((self.finish - self.start).round())),
            ("score", Value::Num(round1(self.score))),
            ("summary", Value::Arr(self.summary.iter().enumerate().map(|(i, v)| obj(vec![
                ("k", Value::Str(format!("sum{}", i + 1))), ("value", Value::Str(v.clone()))])).collect())),
            ("items", Value::Arr(self.stops.iter().map(|s| obj(vec![
                ("name", Value::Str(s.name.clone())), ("arrive", Value::Str(fmt_clock(s.arrive))),
                ("depart", Value::Str(fmt_clock(s.depart))), ("score", Value::Num(round1(s.score))),
                ("note", Value::Str(s.note.clone()))])).collect())),
            ("alerts", Value::Arr(self.alerts.iter().map(|(c, it)| obj(vec![
                ("code", Value::Str(c.clone())), ("item", Value::Str(it.clone()))])).collect())),
            ("recommendations", Value::Arr(self.recs.iter().map(|r| Value::Str(r.clone())).collect())),
        ])
    }
    pub fn demo_text(&self) -> String {
        let mut o = format!("ARA {} {} — demo (fictional data) ({})\nScore: {}/100 · Finish {} · Total {} min\n",
            NUM, NAME, DATE, fmt_num(round1(self.score)), fmt_clock(self.finish), (self.finish - self.start).round() as i64);
        o.push_str(&format!("Summary: {} · {}\nStops:\n", self.summary[0], self.summary[1]));
        for s in &self.stops {
            o.push_str(&format!("  {}→{} {} (score {}) {}\n", fmt_clock(s.arrive), fmt_clock(s.depart), s.name, fmt_num(round1(s.score)), s.note));
        }
        if self.alerts.is_empty() { o.push_str("Alerts: none\n"); }
        else { for (c, it) in &self.alerts { o.push_str(&format!("Alert: {} — {}\n", c, it)); } }
        o.push_str(&format!("Recommendations: {}\n", self.recs.join(", ")));
        o
    }
}
pub fn demo_input() -> Value { parse(DEMO_JSON).expect("demo json") }
pub fn demo_plan() -> Plan { plan(&demo_input()).expect("demo plan") }

pub fn plan(input: &Value) -> Result<Plan, String> {
    let start = clock(&input.s("start"));
    let rest_every = input.f("restEveryMin", 90.0);
    let max_stairs = input.f("maxStairs", 10.0);
    let meds: Vec<f64> = input.arr("meds").iter().filter_map(|v| if let Value::Str(s) = v { Some(clock(s)) } else { None }).collect();
    let med_labels: Vec<String> = input.arr("meds").iter().filter_map(|v| if let Value::Str(s) = v { Some(s.clone()) } else { None }).collect();
    let items = input.arr("items");
    if items.is_empty() { return Err("items must not be empty".into()); }
    let (mut t, mut since_rest, mut rests) = (start, 0.0, 0.0);
    let (mut stops, mut alerts) = (Vec::new(), Vec::new());
    let (mut med_hits, mut rest_hits, mut stair_hits, mut seat_hits) = (0.0, 0.0, 0.0, 0.0);
    for it in &items {
        let name = it.s("name");
        let leg_start = t;
        let arrive = t + it.f("travelMin", 0.0);
        since_rest += it.f("travelMin", 0.0);
        if meds.iter().any(|m| *m > leg_start && *m < arrive) {
            alerts.push(("med_during_travel".into(), name.clone())); med_hits += 1.0;
        }
        let stairs = it.f("stairs", 0.0);
        if stairs > max_stairs { alerts.push(("many_stairs".into(), name.clone())); stair_hits += 1.0; }
        if !it.b("seating") { alerts.push(("no_seating".into(), name.clone())); seat_hits += 1.0; }
        let depart = arrive + it.f("stayMin", 0.0);
        if it.f("stayMin", 0.0) >= 20.0 && it.b("seating") { rests += 1.0; since_rest = 0.0; }
        else { since_rest += it.f("stayMin", 0.0); }
        if since_rest > rest_every { alerts.push(("rest_overdue".into(), name.clone())); rest_hits += 1.0; }
        let score = clamp(100.0 - if stairs > max_stairs { 35.0 } else { stairs * 1.5 }
            - if it.b("seating") { 0.0 } else { 20.0 } - if it.b("shade") { 0.0 } else { 8.0 });
        let note = format!("{:.0} stairs · {} · {}", stairs,
            if it.b("seating") { "seating" } else { "no seating" },
            if it.b("shade") { "shade" } else { "no shade" });
        stops.push(Stop { name, arrive, depart, score: score.max(5.0), note });
        t = depart;
    }
    let score = clamp(100.0 - 18.0 * med_hits - 15.0 * rest_hits - 12.0 * stair_hits - 8.0 * seat_hits);
    let mut recs: Vec<String> = Vec::new();
    if med_hits > 0.0 { recs.push("carry_meds".into()); }
    if rest_hits > 0.0 { recs.push("plan_rests".into()); }
    if stair_hits > 0.0 { recs.push("skip_stairs".into()); }
    recs.push("book_assistance".into());
    Ok(Plan { start, finish: t, score,
        summary: vec![if med_labels.is_empty() { "—".into() } else { med_labels.join(", ") }, format!("{:.0}", rests)],
        stops, alerts, recs })
}
