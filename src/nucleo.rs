//! Core: bridge indicators (vibration, load, inspection age) -> status + alerts.
use crate::json::escape;

#[derive(Clone, Debug)]
pub struct Bridge {
    pub name: String,
    pub span_m: f64,
    pub vibration_mm_s: f64,
    pub load_pct: f64,
    pub inspection_days_ago: f64,
}

#[derive(Clone, Debug)]
pub struct Report {
    pub name: String,
    pub span_m: f64,
    pub vibration_mm_s: f64,
    pub load_pct: f64,
    pub inspection_days_ago: f64,
    pub status: &'static str, // normal|attention|alert|critical
    pub severity: u8,
}

#[derive(Clone, Debug)]
pub struct Summary {
    pub count: usize,
    pub mean_vibration_mm_s: f64,
    pub max_load_pct: f64,
    pub alert_count: usize,
    pub worst: String,
    pub reports: Vec<Report>,
}

/// Status from the worst of the three indicators (illustrative thresholds).
pub fn status(vibration: f64, load: f64, inspection_days: f64) -> (&'static str, u8) {
    if vibration >= 7.0 || load >= 95.0 || inspection_days > 730.0 {
        ("critical", 3)
    } else if vibration >= 4.5 || load >= 85.0 || inspection_days > 365.0 {
        ("alert", 2)
    } else if vibration >= 2.5 || load >= 70.0 || inspection_days > 180.0 {
        ("attention", 1)
    } else {
        ("normal", 0)
    }
}

pub fn demo_bridges() -> Vec<Bridge> {
    let b = |name: &str, span_m, vibration_mm_s, load_pct, inspection_days_ago| Bridge {
        name: name.into(), span_m, vibration_mm_s, load_pct, inspection_days_ago,
    };
    vec![
        b("Ponte Aurora", 420.0, 7.8, 96.0, 820.0),
        b("Ponte do Farol", 260.0, 4.9, 88.0, 410.0),
        b("Ponte Serra Azul", 180.0, 2.9, 74.0, 200.0),
        b("Ponte Jardim", 95.0, 1.4, 52.0, 90.0),
        b("Ponte do Porto", 310.0, 5.6, 91.0, 150.0),
    ]
}

pub fn analyze(bridges: &[Bridge]) -> Result<Summary, String> {
    if bridges.is_empty() {
        return Err("no bridges".into());
    }
    let mut reports = Vec::new();
    for b in bridges {
        if b.name.trim().is_empty() || b.span_m <= 0.0 || b.vibration_mm_s < 0.0
            || !(0.0..=150.0).contains(&b.load_pct) || b.inspection_days_ago < 0.0 {
            return Err(format!("invalid bridge: {}", b.name));
        }
        let (status, severity) = status(b.vibration_mm_s, b.load_pct, b.inspection_days_ago);
        reports.push(Report {
            name: b.name.clone(), span_m: b.span_m, vibration_mm_s: b.vibration_mm_s,
            load_pct: b.load_pct, inspection_days_ago: b.inspection_days_ago, status, severity,
        });
    }
    reports.sort_by(|a, b| b.severity.cmp(&a.severity)
        .then(b.vibration_mm_s.partial_cmp(&a.vibration_mm_s).unwrap()));
    let n = reports.len() as f64;
    Ok(Summary {
        count: reports.len(),
        mean_vibration_mm_s: (reports.iter().map(|r| r.vibration_mm_s).sum::<f64>() / n * 100.0).round() / 100.0,
        max_load_pct: reports.iter().map(|r| r.load_pct).fold(0.0, f64::max),
        alert_count: reports.iter().filter(|r| r.severity > 0).count(),
        worst: reports[0].name.clone(),
        reports,
    })
}

pub fn summary_json(s: &Summary) -> String {
    let rows: Vec<String> = s.reports.iter().map(|r| format!(
        "{{\"name\":\"{}\",\"span_m\":{},\"vibration_mm_s\":{},\"load_pct\":{},\"inspection_days_ago\":{},\"status\":\"{}\",\"severity\":{}}}",
        escape(&r.name), r.span_m, r.vibration_mm_s, r.load_pct, r.inspection_days_ago, r.status, r.severity
    )).collect();
    format!(
        "{{\"agent\":\"ara1075\",\"date\":\"2026-12-17\",\"count\":{},\"mean_vibration_mm_s\":{},\"max_load_pct\":{},\"alert_count\":{},\"worst\":\"{}\",\"reports\":[{}]}}",
        s.count, s.mean_vibration_mm_s, s.max_load_pct, s.alert_count, escape(&s.worst), rows.join(",")
    )
}
