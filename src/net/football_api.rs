use crate::gadgets::football::MatchInfo;
use serde_json::Value;
use std::collections::HashMap;
use std::io::Read;
use std::sync::mpsc::{Receiver, Sender};
use std::time::Duration;

#[derive(Clone, Debug, Default)]
pub struct TeamEntry {
    pub name: String,
    pub league_slug: String,
}

#[derive(Clone, Debug)]
pub enum FootballEvent {
    Matches(Result<Vec<MatchInfo>, String>),
    Teams(Vec<TeamEntry>),
}

#[derive(Clone, Debug)]
pub enum FootballCmd {
    Refresh { leagues: Vec<String> },
    FetchTeams { leagues: Vec<String> },
}

pub fn spawn_worker(
    cmd_rx: Receiver<FootballCmd>,
    ev_tx: Sender<FootballEvent>,
) {
    std::thread::spawn(move || {
        let mut cache: HashMap<String, Vec<u8>> = HashMap::new();
        let mut teams_cache: HashMap<String, Vec<TeamEntry>> = HashMap::new();
        let mut month_cache: HashMap<String, (std::time::Instant, Vec<MatchInfo>)> =
            HashMap::new();
        while let Ok(cmd) = cmd_rx.recv() {
            match cmd {
                FootballCmd::Refresh { leagues } => {
                    let res = fetch_leagues(&leagues, &mut cache, &mut month_cache);
                    let _ = ev_tx.send(FootballEvent::Matches(res));
                }
                FootballCmd::FetchTeams { leagues } => {
                    let mut wanted: Vec<String> = Vec::new();
                    for l in &leagues {
                        let slug = l.trim().to_lowercase();
                        if !slug.is_empty() && !wanted.contains(&slug) {
                            wanted.push(slug);
                        }
                    }
                    let missing: Vec<String> = wanted
                        .iter()
                        .filter(|s| !teams_cache.contains_key(*s))
                        .cloned()
                        .collect();
                    for chunk in missing.chunks(8) {
                        let fetched: Vec<(String, Vec<TeamEntry>)> = std::thread::scope(|scope| {
                            let handles: Vec<_> = chunk
                                .iter()
                                .map(|slug| {
                                    let slug = slug.clone();
                                    scope.spawn(move || {
                                        let teams = fetch_league_teams(&slug);
                                        (slug, teams)
                                    })
                                })
                                .collect();
                            handles.into_iter().filter_map(|h| h.join().ok()).collect()
                        });
                        for (slug, teams) in fetched {
                            // Même une ligue vide est mémorisée pour ne pas la
                            // redemander à chaque ouverture.
                            teams_cache.insert(slug, teams);
                        }
                    }
                    let mut all: Vec<TeamEntry> = Vec::new();
                    for slug in &wanted {
                        if let Some(list) = teams_cache.get(slug) {
                            for t in list {
                                if !all
                                    .iter()
                                    .any(|x: &TeamEntry| x.name.eq_ignore_ascii_case(&t.name))
                                {
                                    all.push(t.clone());
                                }
                            }
                        }
                    }
                    let _ = ev_tx.send(FootballEvent::Teams(all));
                }
            }
        }
    });
}

/// Toutes les équipes d'une ligue ESPN (endpoint site /teams, une requête).
fn fetch_league_teams(slug: &str) -> Vec<TeamEntry> {
    let url = format!(
        "https://site.api.espn.com/apis/site/v2/sports/soccer/{}/teams",
        slug
    );
    let Ok(resp) = ureq::get(&url)
        .set("User-Agent", "Mozilla/5.0 PalisadesRust/0.1")
        .timeout(Duration::from_secs(10))
        .call()
    else {
        return Vec::new();
    };
    let Ok(body) = resp.into_string() else {
        return Vec::new();
    };
    let Ok(root) = serde_json::from_str::<Value>(&body) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let teams = root
        .get("sports")
        .and_then(|v| v.get(0))
        .and_then(|v| v.get("leagues"))
        .and_then(|v| v.get(0))
        .and_then(|v| v.get("teams"))
        .and_then(|v| v.as_array());
    if let Some(arr) = teams {
        for entry in arr {
            let team = entry.get("team").unwrap_or(entry);
            let name = str_field(team, &["displayName", "shortDisplayName", "name"]);
            if !name.is_empty() {
                out.push(TeamEntry {
                    name,
                    league_slug: slug.to_string(),
                });
            }
        }
    }
    out
}

/// Cache des scoreboards mensuels (site.web.api, 12 h comme le .NET).
const MONTH_CACHE_TTL: Duration = Duration::from_secs(12 * 3600);

/// "YYYYMM" du mois local décalé de `delta` mois.
fn ym_offset(y: i64, mo: i64, delta: i64) -> String {
    let total = y * 12 + (mo - 1) + delta;
    let yy = total.div_euclid(12);
    let mm = total.rem_euclid(12) + 1;
    format!("{:04}{:02}", yy, mm)
}

pub fn fetch_leagues(
    leagues: &[String],
    cache: &mut HashMap<String, Vec<u8>>,
    month_cache: &mut HashMap<String, (std::time::Instant, Vec<MatchInfo>)>,
) -> Result<Vec<MatchInfo>, String> {
    let mut list: Vec<String> = leagues
        .iter()
        .map(|l| l.trim().to_lowercase())
        .filter(|l| !l.is_empty())
        .collect();
    if list.is_empty() {
        list.push("eng.1".to_string());
    }
    {
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        list.retain(|l| seen.insert(l.clone()));
    }
    // Le scoreboard CDN ne couvre qu'une fenêtre étroite (souvent la journée) :
    // on complète avec les mois web.api (mois précédent pour les matchs finis
    // récents, mois courant, +2 mois pour les matchs futurs), comme le .NET.
    let (y, mo, _, _, _, _, _) = crate::gadgets::clock::now_parts();
    let months: Vec<String> = [-1i64, 0, 1, 2]
        .iter()
        .map(|&d| ym_offset(y as i64, mo as i64, d))
        .collect();
    let mut month_data: HashMap<(String, String), Vec<MatchInfo>> = HashMap::new();
    let mut missing: Vec<(String, String)> = Vec::new();
    for slug in &list {
        for ym in &months {
            let key = format!("{}/{}", slug, ym);
            if let Some((at, ms)) = month_cache.get(&key) {
                if at.elapsed() < MONTH_CACHE_TTL {
                    month_data.insert((slug.clone(), ym.clone()), ms.clone());
                    continue;
                }
            }
            missing.push((slug.clone(), ym.clone()));
        }
    }
    if !missing.is_empty() {
        let fetched: Vec<((String, String), Vec<MatchInfo>)> = std::thread::scope(|scope| {
            let handles: Vec<_> = missing
                .iter()
                .map(|(slug, ym)| {
                    let slug = slug.clone();
                    let ym = ym.clone();
                    scope.spawn(move || fetch_month(&slug, &ym).map(|ms| ((slug, ym), ms)))
                })
                .collect();
            handles
                .into_iter()
                .filter_map(|h| h.join().ok().flatten())
                .collect()
        });
        for (key, ms) in fetched {
            let cache_key = format!("{}/{}", key.0, key.1);
            if month_cache.len() > 120 {
                month_cache.clear();
            }
            month_cache.insert(cache_key, (std::time::Instant::now(), ms.clone()));
            month_data.insert(key, ms);
        }
    }
    let mut all: Vec<MatchInfo> = Vec::new();
    let mut last_err: Option<String> = None;
    // Une ligue morte ne casse pas le widget : comme LoadLeagueAsync du .NET.
    std::thread::scope(|scope| {
        let handles: Vec<_> = list
            .iter()
            .map(|slug| {
                let slug = slug.clone();
                let months = months.clone();
                let month_data = &month_data;
                scope.spawn(move || {
                    let (mut ms, err) = match fetch_league(&slug) {
                        Ok(ms) => (ms, None),
                        Err(e) => (Vec::new(), Some(e)),
                    };
                    for ym in &months {
                        if let Some(extra) = month_data.get(&(slug.clone(), ym.clone())) {
                            ms.extend(extra.iter().cloned());
                        }
                    }
                    (ms, err)
                })
            })
            .collect();
        for h in handles {
            match h.join() {
                Ok((mut ms, err)) => {
                    if let Some(e) = err {
                        last_err = Some(e);
                    }
                    all.append(&mut ms);
                }
                Err(_) => last_err = Some("Football fetch panicked".to_string()),
            }
        }
    });
    if all.is_empty() {
        if let Some(e) = last_err {
            return Err(e);
        }
        return Ok(Vec::new());
    }
    // Déduplique par ligue/id (comme le .NET).
    let mut seen = std::collections::HashSet::new();
    all.retain(|m| seen.insert(format!("{}/{}", m.league_slug, m.id)));

    // Télécharge en parallèle les logos manquants (cache mémoire entre refreshs).
    let mut urls: Vec<String> = Vec::new();
    for m in &all {
        for u in [&m.home_logo, &m.away_logo, &m.league_logo] {
            if !u.is_empty() && !cache.contains_key(u) && !urls.contains(u) {
                urls.push(u.clone());
            }
        }
    }
    for chunk in urls.chunks(12) {
        let fetched: Vec<(String, Vec<u8>)> = std::thread::scope(|scope| {
            let handles: Vec<_> = chunk
                .iter()
                .map(|u| {
                    let u = u.clone();
                    scope.spawn(move || {
                        let b = download_image(&u);
                        (u, b)
                    })
                })
                .collect();
            handles
                .into_iter()
                .filter_map(|h| h.join().ok())
                .filter(|(_, b)| !b.is_empty())
                .collect()
        });
        for (u, b) in fetched {
            cache.insert(u, b);
        }
    }
    for m in all.iter_mut() {
        if let Some(b) = cache.get(&m.home_logo) {
            m.home_logo_bytes = b.clone();
        }
        if let Some(b) = cache.get(&m.away_logo) {
            m.away_logo_bytes = b.clone();
        }
        if let Some(b) = cache.get(&m.league_logo) {
            m.league_logo_bytes = b.clone();
        }
    }
    Ok(all)
}

fn fetch_league(slug: &str) -> Result<Vec<MatchInfo>, String> {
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
    let data = root
        .get("content")
        .and_then(|c| c.get("sbData"))
        .unwrap_or(&root);
    let league_obj = data
        .get("leagues")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first());
    let league_name = league_obj
        .and_then(|l| l.get("name"))
        .and_then(|v| v.as_str())
        .unwrap_or(slug)
        .to_string();
    let league_logo = league_obj
        .and_then(|l| l.get("logos"))
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        .and_then(|l| l.get("href"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let mut out = Vec::new();
    if let Some(events) = data.get("events").and_then(|v| v.as_array()) {
        for event in events {
            if let Some(m) = parse_event(event, slug, &league_name, &league_logo) {
                out.push(m);
            }
        }
    }
    Ok(out)
}

/// Scoreboard d'un mois via site.web.api (`?dates=YYYYMM`, non bloqué par
/// Akamai, contrairement à site.api). Renvoie None en cas d'échec pour ne pas
/// casser la base CDN ; les scores factices "0" des matchs à venir sont effacés.
fn fetch_month(slug: &str, yyyymm: &str) -> Option<Vec<MatchInfo>> {
    let url = format!(
        "https://site.web.api.espn.com/apis/site/v2/sports/soccer/{}/scoreboard?dates={}",
        slug, yyyymm
    );
    let body = ureq::get(&url)
        .set("User-Agent", "Mozilla/5.0 PalisadesRust/0.1")
        .timeout(Duration::from_secs(15))
        .call()
        .ok()?
        .into_string()
        .ok()?;
    parse_month_scoreboard(&body, slug)
}

/// Parse le JSON scoreboard mensuel web.api (events à la racine, `leagues[]`).
fn parse_month_scoreboard(body: &str, slug: &str) -> Option<Vec<MatchInfo>> {
    let root: Value = serde_json::from_str(body).ok()?;
    let league_obj = root
        .get("leagues")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first());
    let league_name = league_obj
        .and_then(|l| l.get("name"))
        .and_then(|v| v.as_str())
        .unwrap_or(slug)
        .to_string();
    let league_logo = league_obj
        .and_then(|l| l.get("logos"))
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        .and_then(|l| l.get("href"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let mut out = Vec::new();
    if let Some(events) = root.get("events").and_then(|v| v.as_array()) {
        for event in events {
            if let Some(mut m) = parse_event(event, slug, &league_name, &league_logo) {
                if m.state.eq_ignore_ascii_case("pre") {
                    m.home_score = None;
                    m.away_score = None;
                }
                out.push(m);
            }
        }
    }
    Some(out)
}

fn download_image(url: &str) -> Vec<u8> {
    if url.is_empty() {
        return Vec::new();
    }
    let Ok(resp) = ureq::get(url)
        .set("User-Agent", "Mozilla/5.0 PalisadesRust/0.1")
        .timeout(Duration::from_secs(5))
        .call()
    else {
        return Vec::new();
    };
    let mut buf = Vec::new();
    let _ = resp.into_reader().take(400_000).read_to_end(&mut buf);
    buf
}

fn score_opt(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => {
            let t = s.trim();
            if t.is_empty() || t == "-" {
                None
            } else {
                Some(t.to_string())
            }
        }
        Value::Number(n) => Some(n.to_string()),
        Value::Object(_) => v
            .get("displayValue")
            .or_else(|| v.get("value"))
            .and_then(score_opt),
        _ => None,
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

fn str_field(v: &Value, keys: &[&str]) -> String {
    for k in keys {
        if let Some(s) = v.get(*k).and_then(|x| x.as_str()) {
            if !s.is_empty() {
                return s.to_string();
            }
        }
    }
    String::new()
}

/// Convertit "YYYY-MM-DDTHH:MM[:SS][Z|±HH:MM]" en secondes Unix UTC.
pub fn parse_iso_utc(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() < 16 {
        return None;
    }
    let num = |a: usize, b2: usize| -> Option<i64> {
        std::str::from_utf8(&b[a..b2]).ok()?.parse::<i64>().ok()
    };
    let y = num(0, 4)?;
    let mo = num(5, 7)?;
    let d = num(8, 10)?;
    let hh = num(11, 13)?;
    let mi = num(14, 16)?;
    let mut sec = 0i64;
    let mut pos = 16usize;
    if b.get(pos) == Some(&b':') && b.len() >= pos + 3 {
        sec = num(pos + 1, pos + 3)?;
        pos += 3;
    }
    let mut offset = 0i64;
    let rest = &s[pos.min(s.len())..];
    if rest.starts_with('+') || rest.starts_with('-') {
        let sign = if rest.starts_with('-') { -1 } else { 1 };
        let rb = rest.as_bytes();
        let mut oh = 0i64;
        let mut om = 0i64;
        if rb.len() >= 6 && rb[3] == b':' {
            oh = std::str::from_utf8(&rb[1..3]).ok()?.parse().ok()?;
            om = std::str::from_utf8(&rb[4..6]).ok()?.parse().ok()?;
        } else if rb.len() >= 5 {
            oh = std::str::from_utf8(&rb[1..3]).ok()?.parse().ok()?;
            om = std::str::from_utf8(&rb[3..5]).ok()?.parse().ok()?;
        }
        offset = sign * (oh * 3600 + om * 60);
    }
    let days = days_from_civil(y, mo, d);
    Some(days * 86400 + hh * 3600 + mi * 60 + sec - offset)
}

/// Jours depuis 1970-01-01 (algorithme civil de Hinnant).
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn parse_event(
    event: &Value,
    slug: &str,
    league_name: &str,
    league_logo: &str,
) -> Option<MatchInfo> {
    let comp = event.get("competitions")?.get(0)?;
    let competitors = comp.get("competitors")?.as_array()?;
    let mut home = String::new();
    let mut away = String::new();
    let mut home_id = String::new();
    let mut away_id = String::new();
    let mut home_abbr = String::new();
    let mut away_abbr = String::new();
    let mut home_score = None;
    let mut away_score = None;
    let mut home_logo = String::new();
    let mut away_logo = String::new();
    for c in competitors {
        let side = c.get("homeAway").and_then(|v| v.as_str()).unwrap_or("");
        let team = c.get("team");
        let (name_v, id_v, abbr_v, logo_v) = match team {
            Some(t) => (
                team_field(t, &["displayName", "shortDisplayName", "name"]),
                str_field(t, &["id"]),
                team_field(t, &["abbreviation", "abbr"]),
                team_field(t, &["logo", "href"]),
            ),
            None => (String::new(), String::new(), String::new(), String::new()),
        };
        let score_v = c.get("score").map(score_opt).unwrap_or(None);
        if side == "home" {
            home = name_v;
            home_id = c
                .get("id")
                .and_then(|v| v.as_str().map(|s| s.to_string()))
                .filter(|s| !s.is_empty())
                .unwrap_or(id_v);
            home_abbr = abbr_v;
            home_logo = logo_v;
            home_score = score_v;
        } else if side == "away" {
            away = name_v;
            away_id = c
                .get("id")
                .and_then(|v| v.as_str().map(|s| s.to_string()))
                .filter(|s| !s.is_empty())
                .unwrap_or(id_v);
            away_abbr = abbr_v;
            away_logo = logo_v;
            away_score = score_v;
        }
    }
    if home.is_empty() && away.is_empty() {
        return None;
    }
    let status_obj = comp.get("status").or_else(|| event.get("status"));
    let type_obj = status_obj.and_then(|s| s.get("type"));
    let state = type_obj
        .and_then(|t| t.get("state"))
        .and_then(|v| v.as_str())
        .unwrap_or("pre")
        .to_string();
    let status_detail = type_obj
        .and_then(|t| t.get("shortDetail").or_else(|| t.get("detail")))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let clock = status_obj
        .and_then(|s| s.get("displayClock"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let id = event
        .get("id")
        .and_then(|v| v.as_str().map(|s| s.to_string()))
        .or_else(|| event.get("id").and_then(|v| v.as_u64().map(|n| n.to_string())))
        .unwrap_or_default();
    let date_str = event
        .get("date")
        .and_then(|v| v.as_str())
        .or_else(|| comp.get("date").and_then(|v| v.as_str()))
        .unwrap_or("");
    let utc_secs = parse_iso_utc(date_str);
    Some(MatchInfo {
        id,
        league_slug: slug.to_string(),
        league: league_name.to_string(),
        league_logo: league_logo.to_string(),
        league_logo_bytes: Vec::new(),
        home,
        away,
        home_id,
        away_id,
        home_abbr,
        away_abbr,
        home_score,
        away_score,
        state,
        clock,
        status_detail,
        utc_secs,
        home_logo,
        away_logo,
        home_logo_bytes: Vec::new(),
        away_logo_bytes: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn month_scoreboard_parses_past_and_future_and_clears_pre_scores() {
        let body = r#"{
            "leagues": [{"name": "English Premier League", "logos": [{"href": "https://x/l.png"}]}],
            "events": [
                {
                    "id": "1",
                    "date": "2026-12-18T20:00Z",
                    "competitions": [{
                        "date": "2026-12-18T20:00Z",
                        "status": {"type": {"state": "post", "shortDetail": "FT"}, "displayClock": "90'"},
                        "competitors": [
                            {"homeAway": "home", "score": "2", "team": {"id": "10", "displayName": "Home FC", "abbreviation": "HOM", "logo": "https://x/h.png"}},
                            {"homeAway": "away", "score": "1", "team": {"id": "11", "displayName": "Away FC", "abbreviation": "AWY", "logo": "https://x/a.png"}}
                        ]
                    }]
                },
                {
                    "id": "2",
                    "date": "2026-12-28T20:00Z",
                    "competitions": [{
                        "date": "2026-12-28T20:00Z",
                        "status": {"type": {"state": "pre", "shortDetail": "Scheduled"}, "displayClock": "0'"},
                        "competitors": [
                            {"homeAway": "home", "score": "0", "team": {"id": "12", "displayName": "Next FC", "abbreviation": "NXT"}},
                            {"homeAway": "away", "score": "0", "team": {"id": "13", "displayName": "Future FC", "abbreviation": "FUT"}}
                        ]
                    }]
                }
            ]
        }"#;
        let ms = parse_month_scoreboard(body, "eng.1").expect("payload valide");
        assert_eq!(ms.len(), 2);
        assert_eq!(ms[0].state, "post");
        assert_eq!(ms[0].home, "Home FC");
        assert_eq!(ms[0].home_score.as_deref(), Some("2"));
        assert_eq!(ms[0].league, "English Premier League");
        assert_eq!(ms[0].league_logo, "https://x/l.png");
        assert!(ms[0].utc_secs.is_some());
        assert_eq!(ms[1].state, "pre");
        assert_eq!(ms[1].home_score, None);
        assert_eq!(ms[1].away_score, None);
        assert_eq!(ms[1].home, "Next FC");
    }

    #[test]
    fn ym_offset_handles_year_boundaries() {
        assert_eq!(ym_offset(2026, 1, -1), "202512");
        assert_eq!(ym_offset(2026, 12, 2), "202702");
        assert_eq!(ym_offset(2026, 12, 0), "202612");
    }
}
