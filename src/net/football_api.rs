use crate::gadgets::football::MatchInfo;
use serde_json::Value;
use std::sync::mpsc::{Receiver, Sender};
use std::time::Duration;

#[derive(Clone, Debug)]
pub enum FootballCmd {
    Refresh { league: String },
}

pub fn spawn_worker(
    cmd_rx: Receiver<FootballCmd>,
    ev_tx: Sender<Result<Vec<MatchInfo>, String>>,
) {
    std::thread::spawn(move || {
        while let Ok(cmd) = cmd_rx.recv() {
            match cmd {
                FootballCmd::Refresh { league } => {
                    let _ = ev_tx.send(fetch(&league));
                }
            }
        }
    });
}

pub fn fetch(league: &str) -> Result<Vec<MatchInfo>, String> {
    let slug = if league.trim().is_empty() { "eng.1" } else { league.trim() };
    let url = format!(
        "https://cdn.espn.com/core/soccer/scoreboard?league={}&xhr=1",
        slug
    );
    let body = ureq::get(&url)
        .set("User-Agent", "Mozilla/5.0 PalisadesRust/0.1")
        .timeout(Duration::from_secs(15))
        .call()
        .map_err(|e| e.to_string())?
        .into_string()
        .map_err(|e| e.to_string())?;
    let root: Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    let data = root.get("content").and_then(|c| c.get("sbData")).unwrap_or(&root);
    let mut out = Vec::new();
    if let Some(events) = data.get("events").and_then(|v| v.as_array()) {
        for event in events {
            if let Some(m) = parse_event(event, slug) {
                out.push(m);
            }
            if out.len() >= 30 {
                break;
            }
        }
    }
    let mut out = out;
    for m in out.iter_mut() {
        if !m.home_logo.is_empty() { m.home_logo_bytes = download_image(&m.home_logo); }
        if !m.away_logo.is_empty() { m.away_logo_bytes = download_image(&m.away_logo); }
    }
    Ok(out)
}

fn download_image(url: &str) -> Vec<u8> {
    use std::io::Read;
    let Ok(resp) = ureq::get(url).timeout(Duration::from_secs(5)).call() else { return Vec::new() };
    let mut buf = Vec::new();
    let _ = resp.into_reader().take(300_000).read_to_end(&mut buf);
    buf
}

fn score_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else {
                n.to_string()
            }
        }
        Value::Object(_) => v
            .get("displayValue")
            .or_else(|| v.get("value"))
            .map(score_str)
            .unwrap_or_else(|| "-".to_string()),
        _ => "-".to_string(),
    }
}

fn team_field(team: &Value, keys: &[&str]) -> String {
    for k in keys {
        if let Some(s) = team.get(*k).and_then(|v| v.as_str()) {
            if !s.is_empty() {
                return s.to_string();
            }
        }
    }
    String::new()
}

fn parse_event(event: &Value, slug: &str) -> Option<MatchInfo> {
    let comp = event.get("competitions")?.get(0)?;
    let competitors = comp.get("competitors")?.as_array()?;
    let mut home = String::new();
    let mut away = String::new();
    let mut home_score = "-".to_string();
    let mut away_score = "-".to_string();
    let mut home_logo = String::new();
    let mut away_logo = String::new();
    for c in competitors {
        let side = c.get("homeAway").and_then(|v| v.as_str()).unwrap_or("");
        let team = c.get("team");
        let (name_v, logo_v, score_v) = match team {
            Some(t) => (
                team_field(t, &["displayName", "shortDisplayName", "name"]),
                team_field(t, &["logo", "href"]),
                c.get("score").cloned().unwrap_or(Value::Null),
            ),
            None => (String::new(), String::new(), Value::Null),
        };
        if side == "home" {
            home = name_v;
            home_logo = logo_v;
            home_score = score_str(&score_v);
        } else if side == "away" {
            away = name_v;
            away_logo = logo_v;
            away_score = score_str(&score_v);
        }
    }
    if home.is_empty() && away.is_empty() {
        return None;
    }
    let status_type = comp.get("status").and_then(|s| s.get("type"));
    let status = status_type
        .and_then(|t| t.get("shortDetail").or_else(|| t.get("detail")))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let clock = comp
        .get("status")
        .and_then(|s| s.get("displayClock"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let league_name = event
        .get("leagues")
        .and_then(|v| v.get(0))
        .and_then(|l| l.get("name"))
        .and_then(|v| v.as_str())
        .unwrap_or(slug)
        .to_string();
    Some(MatchInfo {
        league: league_name,
        home,
        away,
        home_score,
        away_score,
        status,
        detail: clock,
        home_logo,
        away_logo,
        home_logo_bytes: Vec::new(),
        away_logo_bytes: Vec::new(),
    })
}