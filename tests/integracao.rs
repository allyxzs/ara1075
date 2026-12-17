use ara1075::grafico::chart_svg;
use ara1075::json::parse_bridges;
use ara1075::nucleo::{analyze, demo_bridges, status, summary_json, Bridge};
use ara1075::web::PAGE;

#[test]
fn demo_alerts() {
    let s = analyze(&demo_bridges()).unwrap();
    assert_eq!(s.count, 5);
    assert_eq!(s.worst, "Ponte Aurora");
    assert_eq!(s.alert_count, 4);
    assert_eq!(s.mean_vibration_mm_s, 4.52);
    assert_eq!(s.max_load_pct, 96.0);
    assert_eq!(s.reports[0].status, "critical");
    assert_eq!(s.reports[4].status, "normal");
}

#[test]
fn status_thresholds() {
    assert_eq!(status(7.0, 10.0, 10.0).0, "critical");
    assert_eq!(status(1.0, 95.0, 10.0).0, "critical");
    assert_eq!(status(1.0, 10.0, 731.0).0, "critical");
    assert_eq!(status(4.5, 10.0, 10.0).0, "alert");
    assert_eq!(status(2.5, 10.0, 10.0).0, "attention");
    assert_eq!(status(1.0, 50.0, 90.0).0, "normal");
}

#[test]
fn errors() {
    assert!(analyze(&[]).is_err());
    let bad = vec![Bridge { name: "x".into(), span_m: 10.0, vibration_mm_s: 1.0, load_pct: 200.0, inspection_days_ago: 1.0 }];
    assert!(analyze(&bad).is_err());
    assert!(parse_bridges("{}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/pontes.json").unwrap();
    let bridges = parse_bridges(&raw).unwrap();
    assert_eq!(bridges.len(), 5);
    let s = analyze(&bridges).unwrap();
    assert!(summary_json(&s).contains("\"worst\":\"Ponte Aurora\""));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_bridges()), chart_svg(&demo_bridges()));
    assert!(chart_svg(&demo_bridges()).contains("Ponte Aurora"));
}

#[test]
fn trilingual_page() {
    for needle in ["\"en\":{", "\"pt\":{", "\"es\":{", "localStorage", "ara1075-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    for key in ["title", "subtitle", "hero", "alertlist", "analyze", "limits", "critical"] {
        let n = PAGE.matches(&format!("\"{key}\":\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif", "127.0.0.1:10750"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
