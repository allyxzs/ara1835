use ara1835::{core, grafico, json, pagina, web};
use std::collections::BTreeSet;

#[test] fn demo_is_deterministic() {
    assert_eq!(core::demo_plan().demo_text(), core::demo_plan().demo_text());
    assert_eq!(core::demo_plan().stops.len(), 6);
}
#[test] fn demo_flags_stairs_and_seating() {
    let p = core::demo_plan();
    assert!(p.alerts.iter().any(|(c, i)| c == "many_stairs" && i == "Old town viewpoint"));
    assert!(p.alerts.iter().any(|(c, _)| c == "no_seating"));
    assert_eq!(p.summary[0], "13:00, 19:00");
}
#[test] fn med_during_travel_is_flagged() {
    let v = json::parse(r#"{"start":"12:50","restEveryMin":90,"maxStairs":10,"meds":["13:00"],"items":[
      {"name":"Bus","travelMin":30,"stayMin":30,"stairs":0,"seating":true,"shade":true}]}"#).unwrap();
    let p = core::plan(&v).unwrap();
    assert!(p.alerts.iter().any(|(c, _)| c == "med_during_travel"));
    assert!(p.recs.iter().any(|r| r == "carry_meds"));
}
#[test] fn rest_overdue_is_flagged() {
    let v = json::parse(r#"{"start":"09:00","restEveryMin":60,"maxStairs":10,"meds":[],"items":[
      {"name":"Walk","travelMin":50,"stayMin":30,"stairs":0,"seating":false,"shade":false}]}"#).unwrap();
    let p = core::plan(&v).unwrap();
    assert!(p.alerts.iter().any(|(c, _)| c == "rest_overdue"));
}
#[test] fn empty_items_rejected() {
    let v = json::parse(r#"{"start":"09:00","items":[]}"#).unwrap();
    assert!(core::plan(&v).is_err());
}
#[test] fn health_and_demo_api() {
    let (code, _, body) = web::handle("GET", "/api/health", "");
    assert_eq!(code, 200);
    assert!(body.contains("\"agente\":\"ara1835\"") && body.contains("18350"));
    let (code, _, body) = web::handle("GET", "/api/demo", "");
    assert_eq!(code, 200); assert!(body.contains("\"plan\""));
    let (code, _, _) = web::handle("POST", "/api/plan", "{bad json");
    assert_eq!(code, 400);
}
#[test] fn grafico_is_deterministic_svg() {
    let g = grafico::grafico(&core::demo_plan());
    assert_eq!(g, grafico::grafico(&core::demo_plan()));
    assert!(g.starts_with("<svg") && g.contains("#cbd5e1"));
}
#[test] fn trilingual_dictionaries_match() {
    let keys = |d: &'static [(&'static str, &'static str)]| d.iter().map(|(k, _)| *k).collect::<BTreeSet<_>>();
    assert_eq!(keys(pagina::EN), keys(pagina::PT));
    assert_eq!(keys(pagina::EN), keys(pagina::ES));
    let page = pagina::page();
    for needle in ["localStorage", "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(page.contains(needle), "page missing {}", needle);
    }
}
#[test] fn readmes_exist_and_link() {
    let root = env!("CARGO_MANIFEST_DIR");
    for (f, others) in [("README.md", ["README.pt-BR.md", "README.es.md"]),
                        ("README.pt-BR.md", ["README.md", "README.es.md"]),
                        ("README.es.md", ["README.md", "README.pt-BR.md"])] {
        let text = std::fs::read_to_string(format!("{}/{}", root, f)).expect(f);
        for o in others { assert!(text.contains(&format!("({})", o)), "{} missing link {}", f, o); }
    }
}
