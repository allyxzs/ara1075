//! Minimal JSON helpers (no external crates): parse bridge objects, escape strings.
use crate::nucleo::Bridge;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    rest[..end].parse().ok()
}

/// Parse {"bridges":[{...}, ...]} (also accepts a bare array).
pub fn parse_bridges(input: &str) -> Result<Vec<Bridge>, String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => {
                if depth == 1 { start = Some(i); }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(name) = field_str(obj, "name") {
                            out.push(Bridge {
                                name,
                                span_m: field_num(obj, "span_m").ok_or("missing span_m")?,
                                vibration_mm_s: field_num(obj, "vibration_mm_s").ok_or("missing vibration_mm_s")?,
                                load_pct: field_num(obj, "load_pct").ok_or("missing load_pct")?,
                                inspection_days_ago: field_num(obj, "inspection_days_ago").ok_or("missing inspection_days_ago")?,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() {
        return Err("no bridges found".into());
    }
    Ok(out)
}
