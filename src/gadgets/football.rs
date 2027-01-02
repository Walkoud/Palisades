use crate::core::theme;
use crate::icons::cache::texture_from_bytes;
use crate::net::football_api::{days_from_civil, FootballCmd};
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, Ui, Vec2};
use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug, Default)]
pub struct MatchInfo {
    pub id: String,
    pub league_slug: String,
    pub league: String,
    pub league_logo: String,
    pub league_logo_bytes: Vec<u8>,
    pub home: String,
    pub away: String,
    pub home_id: String,
    pub away_id: String,
    pub home_abbr: String,
    pub away_abbr: String,
    pub home_score: Option<String>,
    pub away_score: Option<String>,
    /// "pre" | "in" | "post"
    pub state: String,
    pub clock: String,
    pub status_detail: String,
    pub utc_secs: Option<i64>,
    pub home_logo: String,
    pub away_logo: String,
    pub home_logo_bytes: Vec<u8>,
    pub away_logo_bytes: Vec<u8>,
}

impl MatchInfo {
    pub fn is_live(&self) -> bool {
        self.state == "in"
    }
    pub fn is_finished(&self) -> bool {
        self.state == "post"
    }
    pub fn score_text(&self) -> Option<String> {
        match (&self.home_score, &self.away_score) {
            (Some(h), Some(a)) => Some(format!("{} - {}", h, a)),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct FootballConfig {
    pub leagues: Vec<String>,
    pub refresh_minutes: u32,
    pub max_matches: usize,
    pub show_crests: bool,
    /// Taille des écussons en px (0 = auto : 18 en classic, 28 en dark).
    pub logo_size: f32,
    pub finished_hours: i64,
    pub finished_position: String,
    pub finished_text_color: String,
    pub show_finished_header: bool,
    pub show_finished_dates: bool,
    pub card_theme: String,
    pub match_click_action: String,
    pub show_live_on_discord: bool,
    pub card_scale: f32,
    pub date_format: String,
    /// Affichage des noms d'équipes : "full" | "abbr" | "compact".
    pub team_name_format: String,
    pub today_color: String,
    pub today_font_size: f32,
    pub team_color: String,
    pub team_font_size: f32,
    pub score_color: String,
    pub score_font_size: f32,
    pub date_color: String,
    pub date_font_size: f32,
    pub league_color: String,
    pub league_font_size: f32,
    /// Couleur du direct (vide = rouge par défaut).
    pub live_color: String,
    /// Espacements personnalisables (px, multipliés par Card Size).
    pub row_gap: f32,
    pub card_gap: f32,
    pub line_gap: f32,
    pub vs_gap: f32,
    pub team_gap: f32,
    pub date_gap: f32,
}

impl Default for FootballConfig {
    fn default() -> Self {
        FootballConfig {
            leagues: vec![
                "eng.1".to_string(),
                "esp.1".to_string(),
                "ita.1".to_string(),
                "ger.1".to_string(),
                "fra.1".to_string(),
                "tur.1".to_string(),
            ],
            refresh_minutes: 10,
            max_matches: 8,
            show_crests: true,
            logo_size: 0.0,
            finished_hours: 24,
            finished_position: "top".to_string(),
            finished_text_color: "#808080".to_string(),
            show_finished_header: true,
            show_finished_dates: true,
            card_theme: "classic".to_string(),
            match_click_action: "details".to_string(),
            show_live_on_discord: true,
            card_scale: 1.0,
            // Defaut .NET (FootballSettings.DateFormat = "daynumeric") pour les
            // nouveaux utilisateurs sans favoris.
            date_format: "daynumeric".to_string(),
            team_name_format: "full".to_string(),
            today_color: String::new(),
            today_font_size: 0.0,
            team_color: String::new(),
            team_font_size: 0.0,
            score_color: String::new(),
            score_font_size: 0.0,
            date_color: String::new(),
            date_font_size: 0.0,
            league_color: String::new(),
            league_font_size: 0.0,
            live_color: String::new(),
            row_gap: 8.0,
            card_gap: 6.0,
            line_gap: 0.0,
            vs_gap: 0.0,
            team_gap: 4.0,
            date_gap: 4.0,
        }
    }
}

fn ci<'a>(v: &'a serde_json::Value, keys: &[&str]) -> Option<&'a serde_json::Value> {
    let obj = v.as_object()?;
    for k in keys {
        if let Some(x) = obj.get(*k) {
            return Some(x);
        }
    }
    for (ok, ov) in obj {
        for k in keys {
            if ok.eq_ignore_ascii_case(k) {
                return Some(ov);
            }
        }
    }
    None
}

fn ci_str(v: &serde_json::Value, keys: &[&str]) -> Option<String> {
    ci(v, keys).and_then(|x| x.as_str().map(|s| s.to_string()))
}

fn ci_f64(v: &serde_json::Value, keys: &[&str]) -> Option<f64> {
    ci(v, keys).and_then(|x| x.as_f64())
}

fn ci_bool(v: &serde_json::Value, keys: &[&str]) -> Option<bool> {
    ci(v, keys).and_then(|x| x.as_bool())
}

/// Normalise `custom` (objet ou chaîne JSON héritée du .NET) en objet JSON.
pub fn custom_object(custom: &serde_json::Value) -> serde_json::Value {
    if custom.is_object() {
        return custom.clone();
    }
    if let Some(s) = custom.as_str() {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(s.trim()) {
            if v.is_object() {
                return v;
            }
        }
    }
    serde_json::json!({})
}

/// (noms d'équipes favorites, slugs de ligues favorites) depuis custom.Teams.
pub fn teams_from_custom(custom: &serde_json::Value) -> (Vec<String>, Vec<String>) {
    let obj = custom_object(custom);
    let mut teams = Vec::new();
    let mut leagues = Vec::new();
    if let Some(arr) = ci(&obj, &["Teams", "teams"]).and_then(|v| v.as_array()) {
        for t in arr {
            let kind = ci_str(t, &["Kind", "kind"]).unwrap_or_else(|| "team".to_string());
            let name = ci_str(t, &["Name", "name"]).unwrap_or_default();
            let id = ci_str(t, &["Id", "id"]).unwrap_or_default();
            if kind.eq_ignore_ascii_case("league") {
                if !id.is_empty() && !leagues.iter().any(|l: &String| l.eq_ignore_ascii_case(&id)) {
                    leagues.push(id.to_lowercase());
                }
            } else if !name.is_empty() && !teams.iter().any(|n: &String| n.eq_ignore_ascii_case(&name)) {
                teams.push(name);
            }
        }
    }
    (teams, leagues)
}

/// Slugs de ligues déclarés dans `custom.Leagues` (liste d'abonnement du widget).
pub fn leagues_from_custom(custom: &serde_json::Value) -> Vec<String> {
    let obj = custom_object(custom);
    let mut list: Vec<String> = Vec::new();
    if let Some(arr) = ci(&obj, &["Leagues", "leagues"]).and_then(|v| v.as_array()) {
        for x in arr {
            if let Some(s) = x.as_str() {
                let s = s.trim().to_lowercase();
                if !s.is_empty() && !list.contains(&s) {
                    list.push(s);
                }
            }
        }
    }
    list
}

pub fn config_from_custom(
    custom: &serde_json::Value,
    legacy_card_style: &str,
    legacy_crests: bool,
    legacy_refresh_minutes: u32,
) -> FootballConfig {
    let obj = custom_object(custom);
    let mut cfg = FootballConfig::default();
    let list = leagues_from_custom(&obj);
    if !list.is_empty() {
        cfg.leagues = list;
    }
    if legacy_refresh_minutes > 0 {
        cfg.refresh_minutes = legacy_refresh_minutes;
    }
    if let Some(v) = ci_f64(&obj, &["RefreshMinutes", "refresh_minutes"]) {
        cfg.refresh_minutes = v.clamp(1.0, 60.0) as u32;
    }
    if let Some(v) = ci_f64(&obj, &["MaxMatches", "max_matches"]) {
        cfg.max_matches = v.clamp(1.0, 50.0) as usize;
    }
    if let Some(v) = ci_bool(&obj, &["ShowCrests", "show_crests"]) {
        cfg.show_crests = v;
    } else {
        cfg.show_crests = legacy_crests;
    }
    if let Some(v) = ci_f64(&obj, &["LogoSize", "logo_size"]) {
        cfg.logo_size = v.clamp(0.0, 64.0) as f32;
    }
    if let Some(v) = ci_f64(&obj, &["FinishedHours", "finished_hours"]) {
        cfg.finished_hours = v.clamp(0.0, 720.0) as i64;
    }
    if let Some(v) = ci_str(&obj, &["FinishedPosition", "finished_position"]) {
        cfg.finished_position = if v.eq_ignore_ascii_case("top") {
            "top".to_string()
        } else {
            "bottom".to_string()
        };
    }
    if let Some(v) = ci_str(&obj, &["FinishedTextColor", "finished_text_color"]) {
        cfg.finished_text_color = v;
    }
    if let Some(v) = ci_bool(&obj, &["ShowFinishedHeader", "show_finished_header"]) {
        cfg.show_finished_header = v;
    }
    if let Some(v) = ci_bool(&obj, &["ShowFinishedDates", "show_finished_dates"]) {
        cfg.show_finished_dates = v;
    }
    if let Some(v) = ci_str(&obj, &["CardTheme", "card_theme"]) {
        cfg.card_theme = if v.eq_ignore_ascii_case("dark") {
            "dark".to_string()
        } else {
            "classic".to_string()
        };
    } else if legacy_card_style.eq_ignore_ascii_case("cards") {
        cfg.card_theme = "dark".to_string();
    }
    if let Some(v) = ci_str(&obj, &["MatchClickAction", "match_click_action"]) {
        cfg.match_click_action = if v.eq_ignore_ascii_case("google") {
            "google".to_string()
        } else {
            "details".to_string()
        };
    }
    if let Some(v) = ci_bool(&obj, &["ShowLiveOnDiscord", "show_live_on_discord"]) {
        cfg.show_live_on_discord = v;
    }
    if let Some(v) = ci_f64(&obj, &["CardScale", "card_scale"]) {
        cfg.card_scale = if v <= 0.0 {
            1.0
        } else {
            v.clamp(0.5, 1.5) as f32
        };
    }
    if let Some(v) = ci_str(&obj, &["DateFormat", "date_format"]) {
        let f = v.to_lowercase();
        cfg.date_format = if f == "numeric" || f == "daynumeric" {
            f
        } else {
            "text".to_string()
        };
    }
    if let Some(v) = ci_str(&obj, &["TeamNameFormat", "team_name_format"]) {
        let f = v.trim().to_lowercase();
        cfg.team_name_format = if f == "abbr" || f == "compact" {
            f
        } else {
            "full".to_string()
        };
    }
    if let Some(v) = ci_str(&obj, &["TodayColor", "today_color"]) {
        cfg.today_color = v.trim().to_string();
    }
    if let Some(v) = ci_str(&obj, &["TeamColor", "team_color"]) {
        cfg.team_color = v.trim().to_string();
    }
    if let Some(v) = ci_str(&obj, &["ScoreColor", "score_color"]) {
        cfg.score_color = v.trim().to_string();
    }
    if let Some(v) = ci_str(&obj, &["DateColor", "date_color"]) {
        cfg.date_color = v.trim().to_string();
    }
    if let Some(v) = ci_str(&obj, &["LeagueColor", "league_color"]) {
        cfg.league_color = v.trim().to_string();
    }
    if let Some(v) = ci_f64(&obj, &["TodayFontSize", "today_font_size"]) {
        cfg.today_font_size = v.clamp(0.0, 48.0) as f32;
    }
    if let Some(v) = ci_f64(&obj, &["TeamFontSize", "team_font_size"]) {
        cfg.team_font_size = v.clamp(0.0, 48.0) as f32;
    }
    if let Some(v) = ci_f64(&obj, &["ScoreFontSize", "score_font_size"]) {
        cfg.score_font_size = v.clamp(0.0, 48.0) as f32;
    }
    if let Some(v) = ci_f64(&obj, &["DateFontSize", "date_font_size"]) {
        cfg.date_font_size = v.clamp(0.0, 48.0) as f32;
    }
    if let Some(v) = ci_f64(&obj, &["LeagueFontSize", "league_font_size"]) {
        cfg.league_font_size = v.clamp(0.0, 48.0) as f32;
    }
    if let Some(v) = ci_str(&obj, &["LiveColor", "live_color"]) {
        cfg.live_color = v.trim().to_string();
    }
    if let Some(v) = ci_f64(&obj, &["RowGap", "row_gap"]) {
        cfg.row_gap = v.clamp(-64.0, 64.0) as f32;
    }
    if let Some(v) = ci_f64(&obj, &["CardGap", "card_gap"]) {
        cfg.card_gap = v.clamp(-64.0, 64.0) as f32;
    }
    if let Some(v) = ci_f64(&obj, &["LineGap", "line_gap"]) {
        cfg.line_gap = v.clamp(-64.0, 64.0) as f32;
    }
    if let Some(v) = ci_f64(&obj, &["VsGap", "vs_gap"]) {
        cfg.vs_gap = v.clamp(-64.0, 64.0) as f32;
    }
    if let Some(v) = ci_f64(&obj, &["TeamGap", "team_gap"]) {
        cfg.team_gap = v.clamp(-32.0, 32.0) as f32;
    }
    if let Some(v) = ci_f64(&obj, &["DateGap", "date_gap"]) {
        cfg.date_gap = v.clamp(-40.0, 40.0) as f32;
    }
    cfg
}

pub struct FootballState {
    pub league: String,
    pub matches: Vec<MatchInfo>,
    pub status: String,
    pub loaded: bool,
    /// Requête ESPN en cours (anime le bouton actualiser).
    pub loading: bool,
    /// Durée minimale de rotation du bouton actualiser (même si la réponse
    /// arrive instantanément depuis le cache).
    pub spin_until: Option<Instant>,
    /// Équipes favorites (noms d'affichage ESPN), persistées dans Settings.
    pub favorites: Vec<String>,
    /// Fenêtre « Favorites… » ouverte (menu clic droit du widget).
    pub show_favorites: bool,
    /// Ligues favorites (slugs ESPN) ; vide = toutes les ligues.
    pub favorite_leagues: Vec<String>,
    /// Équipes connues (monde ESPN, chargées à l'ouverture des favoris).
    pub known_teams: Vec<FootballTeam>,
    /// Recherche dans la fenêtre Favorites.
    pub fav_search: String,
    /// Focus à donner au champ de recherche à la prochaine frame.
    pub fav_focus_pending: bool,
    /// Chargement des équipes en cours.
    pub fav_loading: bool,
    /// Filtre « Following only » de la fenêtre Favorites.
    pub fav_following_only: bool,
    /// Rect de la fenêtre Follow teams (pour ne pas dessiner sur l'overlay en la déplaçant).
    pub fav_rect: Option<Rect>,
    pub cfg: FootballConfig,
    // Filtres rapides (barres au survol).
    pub filter_finished_only: bool,
    pub filter_date: Option<String>,
    pub filter_league: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct FootballTeam {
    pub name: String,
    pub league_slug: String,
}

/// Ligues proposées dans la fenêtre Follow teams (comme CuratedLeagues du .NET).
pub const CURATED_LEAGUES: &[(&str, &str)] = &[
    ("eng.1", "Premier League"),
    ("eng.2", "Championship"),
    ("esp.1", "La Liga"),
    ("esp.2", "Segunda División"),
    ("ita.1", "Serie A"),
    ("ita.2", "Serie B"),
    ("ger.1", "Bundesliga"),
    ("ger.2", "2. Bundesliga"),
    ("fra.1", "Ligue 1"),
    ("ned.1", "Eredivisie"),
    ("por.1", "Liga Portugal"),
    ("sco.1", "Premiership (SCO)"),
    ("bel.1", "Pro League (BEL)"),
    ("aut.1", "Bundesliga (AUT)"),
    ("den.1", "Superliga (DEN)"),
    ("nor.1", "Eliteserien"),
    ("swe.1", "Allsvenskan"),
    ("tur.1", "Süper Lig (Türkiye)"),
    ("usa.1", "MLS"),
    ("mex.1", "Liga MX"),
    ("bra.1", "Serie A (BRA)"),
    ("arg.1", "Primera División (ARG)"),
    ("chn.1", "Super League (CHN)"),
    ("jpn.1", "J1 League"),
    ("aus.1", "A-League"),
    ("uefa.champions", "Champions League"),
    ("uefa.europa", "Europa League"),
    ("uefa.europa.conf", "Conference League"),
    ("uefa.nations", "Nations League"),
    ("fifa.world", "World Cup"),
    ("fifa.worldq.conmebol", "World Cup Qual. (CONMEBOL)"),
    ("conmebol.america", "Copa América"),
    ("fifa.friendly", "Friendlies"),
    ("uefa.euro", "Euro"),
    ("fifa.cwc", "Club World Cup"),
    ("eng.fa", "FA Cup"),
    ("esp.copa_del_rey", "Copa del Rey"),
    ("ita.coppa_italia", "Coppa Italia"),
];

impl Default for FootballState {
    fn default() -> Self {
        FootballState {
            league: "eng.1".to_string(),
            matches: Vec::new(),
            status: String::new(),
            loaded: false,
            loading: false,
            spin_until: None,
            favorites: Vec::new(),
            show_favorites: false,
            favorite_leagues: Vec::new(),
            known_teams: Vec::new(),
            fav_search: String::new(),
            fav_focus_pending: false,
            fav_loading: false,
            fav_following_only: false,
            fav_rect: None,
            cfg: FootballConfig::default(),
            filter_finished_only: false,
            filter_date: None,
            filter_league: None,
        }
    }
}

// ---------- date / heure locale ----------

#[derive(Clone, Copy, Debug)]
struct LocalTime {
    y: i64,
    m: i64,
    d: i64,
    hh: i64,
    mm: i64,
    wd: usize,
}

const DAY_SHORT: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const DAY_LONG: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];
const MONTH_LONG: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const MONTH_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn local_offset_secs() -> i64 {
    let now_utc = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let lt = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    let local_as_utc = days_from_civil(lt.wYear as i64, lt.wMonth as i64, lt.wDay as i64)
        * 86400
        + lt.wHour as i64 * 3600
        + lt.wMinute as i64 * 60
        + lt.wSecond as i64;
    local_as_utc - now_utc
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn local_time(utc_secs: i64) -> LocalTime {
    let secs = utc_secs + local_offset_secs();
    let days = secs.div_euclid(86400);
    let sod = secs.rem_euclid(86400);
    let (y, m, d) = civil_from_days(days);
    LocalTime {
        y,
        m,
        d,
        hh: sod / 3600,
        mm: (sod % 3600) / 60,
        wd: (days + 4).rem_euclid(7) as usize,
    }
}

fn date_key(lt: LocalTime) -> String {
    format!("{:04}-{:02}-{:02}", lt.y, lt.m, lt.d)
}

fn today_key() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    date_key(local_time(now))
}

fn day_offset_key(secs: i64, days_offset: i64) -> String {
    // Date locale décalée de N jours (pour Yesterday/Tomorrow).
    let t = local_time(secs);
    let day_num = days_from_civil(t.y, t.m, t.d) + days_offset;
    let (y, m, d) = civil_from_days(day_num);
    format!("{:04}-{:02}-{:02}", y, m, d)
}

fn format_short_date(lt: LocalTime, today: &str, cfg: &FootballConfig) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let k = date_key(lt);
    let hm = format!("{:02}:{:02}", lt.hh, lt.mm);
    if k == today {
        return crate::i18n::tr_fmt("Today {}", &[hm.clone()]);
    }
    if k == day_offset_key(now, 1) {
        return crate::i18n::tr_fmt("Tomorrow {}", &[hm.clone()]);
    }
    if k == day_offset_key(now, -1) {
        return crate::i18n::tr_fmt("Yesterday {}", &[hm.clone()]);
    }
    match cfg.date_format.as_str() {
        "numeric" => format!("{:02}/{:02}/{:02}", lt.d, lt.m, lt.y % 100),
        "daynumeric" => format!(
            "{} {:02}/{:02}/{:02}",
            DAY_SHORT[lt.wd],
            lt.d,
            lt.m,
            lt.y % 100
        ),
        _ => format!("{} {}", MONTH_SHORT[(lt.m - 1).clamp(0, 11) as usize], lt.d),
    }
}

fn format_band_date(lt: LocalTime, cfg: &FootballConfig) -> String {
    match cfg.date_format.as_str() {
        "numeric" => format!("{:02}/{:02}/{:04}", lt.d, lt.m, lt.y),
        "daynumeric" => format!("{} {:02}/{:02}/{:04}", DAY_SHORT[lt.wd], lt.d, lt.m, lt.y),
        _ => format!(
            "{} {} {}",
            DAY_LONG[lt.wd],
            lt.d,
            MONTH_LONG[(lt.m - 1).clamp(0, 11) as usize]
        ),
    }
}

fn match_date_key(m: &MatchInfo) -> Option<String> {
    m.utc_secs.map(|s| date_key(local_time(s)))
}

fn tri_code(name: &str, abbr: &str) -> String {
    if abbr.chars().count() == 3 {
        return abbr.to_uppercase();
    }
    let n = name.trim();
    if n.chars().count() <= 3 {
        return n.to_uppercase();
    }
    n.chars()
        .filter(|c| c.is_alphanumeric())
        .take(3)
        .collect::<String>()
        .to_uppercase()
}

fn trunc(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() > max {
        let mut out: String = chars.iter().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    } else {
        s.to_string()
    }
}

fn is_fav(favorites: &[String], team: &str, id: &str) -> bool {
    if !id.is_empty() && favorites.iter().any(|f| f == id) {
        return true;
    }
    favorites.iter().any(|f| f.eq_ignore_ascii_case(team))
}

fn is_league_fav(favorite_leagues: &[String], slug: &str) -> bool {
    !slug.is_empty()
        && favorite_leagues
            .iter()
            .any(|l| l.eq_ignore_ascii_case(slug))
}

fn toggle_fav(favorites: &mut Vec<String>, team: &str) {
    if team.is_empty() {
        return;
    }
    if let Some(pos) = favorites.iter().position(|f| f.eq_ignore_ascii_case(team)) {
        favorites.remove(pos);
    } else {
        favorites.push(team.to_string());
    }
}

fn toggle_league_fav(favorite_leagues: &mut Vec<String>, slug: &str) {
    if slug.is_empty() {
        return;
    }
    if let Some(pos) = favorite_leagues
        .iter()
        .position(|l| l.eq_ignore_ascii_case(slug))
    {
        favorite_leagues.remove(pos);
    } else {
        favorite_leagues.push(slug.to_lowercase());
    }
}

fn finished_color(cfg: &FootballConfig) -> Color32 {
    let c = cfg.finished_text_color.trim();
    if c.is_empty() {
        Color32::TRANSPARENT
    } else {
        theme::parse_color(c, 1.0)
    }
}

/// Couleur personnalisée optionnelle (chaîne vide = couleur du thème).
fn opt_color(hex: &str) -> Option<Color32> {
    let t = hex.trim();
    if t.is_empty() {
        None
    } else {
        let c = theme::parse_color(t, 1.0);
        if c == Color32::TRANSPARENT {
            None
        } else {
            Some(c)
        }
    }
}

/// Taille personnalisée (0 = taille par défaut).
fn opt_size(v: f32, default: f32) -> f32 {
    if v > 0.0 {
        v
    } else {
        default
    }
}

/// Nom d'équipe affiché selon le format configuré.
fn team_display_name(cfg: &FootballConfig, name: &str, abbr: &str) -> String {
    let n = if name.is_empty() { "?" } else { name };
    match cfg.team_name_format.as_str() {
        "abbr" => tri_code(n, abbr),
        "compact" => n
            .split_whitespace()
            .next()
            .unwrap_or(n)
            .to_string(),
        _ => n.to_string(),
    }
}

fn font_w(ui: &Ui, text: &str, font: FontId) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_string(), font, Color32::WHITE)
        .size()
        .x
}

fn crest_tex(
    ctx: &egui::Context,
    cache: &mut HashMap<String, egui::TextureHandle>,
    url: &str,
    bytes: &[u8],
) -> Option<egui::TextureHandle> {
    if url.is_empty() || bytes.is_empty() {
        return None;
    }
    texture_from_bytes(ctx, url, bytes, cache)
}

fn draw_crest(
    ui: &Ui,
    cache: &mut HashMap<String, egui::TextureHandle>,
    rect: Rect,
    url: &str,
    bytes: &[u8],
    abbr: &str,
    show_image: bool,
) {
    let p = ui.painter();
    if !abbr.is_empty() {
        p.text(
            rect.center(),
            Align2::CENTER_CENTER,
            abbr,
            FontId::proportional((rect.height() * 0.39).max(6.0)),
            Color32::from_rgba_unmultiplied(255, 255, 255, 0x80),
        );
    }
    if show_image {
        if let Some(t) = crest_tex(ui.ctx(), cache, url, bytes) {
            // Le bitmap masque le texte TLA de secours.
            ui.painter().image(
                t.id(),
                rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }
    }
}

#[derive(Default)]
struct FbActions {
    refresh: bool,
    toggle_team: Option<String>,
    toggle_league: Option<String>,
    open_url: Option<String>,
    set_finished_only: Option<bool>,
    set_date_filter: Option<Option<String>>,
    set_league_filter: Option<Option<String>>,
}

impl FootballState {
    pub fn refresh(&mut self, cmd: &Sender<FootballCmd>) {
        self.loading = true;
        self.spin_until = Some(Instant::now() + Duration::from_millis(700));
        self.status = "Loading...".to_string();
        let _ = cmd.send(FootballCmd::Refresh {
            leagues: self.cfg.leagues.clone(),
        });
    }

    /// Vrai tant que le bouton actualiser doit tourner (requête en cours ou
    /// durée minimale d'animation non écoulée).
    fn spinning(&self) -> bool {
        self.loading || self.spin_until.map_or(false, |t| Instant::now() < t)
    }

    pub fn draw(
        &mut self,
        ui: &mut Ui,
        cmd: &Sender<FootballCmd>,
        crest_cache: &mut HashMap<String, egui::TextureHandle>,
        cfg: &FootballConfig,
        show_filters: bool,
    ) {
        let full = ui.available_rect_before_wrap();
        let _ = ui.allocate_rect(full, Sense::hover());
        let rect = Rect::from_min_max(
            Pos2::new(full.left() + 10.0, full.top() + 8.0),
            Pos2::new(full.right() - 10.0, full.bottom() - 8.0),
        );
        if rect.width() < 40.0 || rect.height() < 40.0 {
            return;
        }
        const TEXT: Color32 = Color32::from_rgb(0xF0, 0xF0, 0xF0);
        let dim = Color32::from_rgba_unmultiplied(255, 255, 255, 0x80);
        let faint = Color32::from_rgba_unmultiplied(255, 255, 255, 0x50);
        let live_c = opt_color(&cfg.live_color).unwrap_or(Color32::from_rgb(0xFF, 0x5F, 0x56));
        let accent = Color32::from_rgb(0x7D, 0xD3, 0xFC);
        let semibold = FontId::new(13.0, egui::FontFamily::Name("semibold".into()));
        let mut actions = FbActions::default();

        let hovered = ui.rect_contains_pointer(full);
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let today = today_key();

        // -------- filtrage (favoris, rétention, filtres rapides) --------
        let all_indices: Vec<usize> = (0..self.matches.len()).collect();
        let base: Vec<usize> = all_indices
            .into_iter()
            .filter(|&i| {
                let m = &self.matches[i];
                // Favoris configurés : filtre équipes/ligues comme le .NET.
                if !self.favorites.is_empty() || !self.favorite_leagues.is_empty() {
                    let ok = is_league_fav(&self.favorite_leagues, &m.league_slug)
                        || is_fav(&self.favorites, &m.home, &m.home_id)
                        || is_fav(&self.favorites, &m.away, &m.away_id);
                    if !ok {
                        return false;
                    }
                }
                if m.is_finished() {
                    if cfg.finished_hours <= 0 {
                        return false;
                    }
                    if let Some(u) = m.utc_secs {
                        let end = u + 115 * 60;
                        if (now - end) as f64 / 3600.0 > cfg.finished_hours as f64 {
                            return false;
                        }
                    }
                }
                true
            })
            .collect();
        let mut filtered = base.clone();
        if self.filter_finished_only {
            filtered.retain(|&i| self.matches[i].is_finished());
        }
        if let Some(d) = &self.filter_date {
            filtered.retain(|&i| match_date_key(&self.matches[i]).as_deref() == Some(d.as_str()));
        }
        if let Some(l) = &self.filter_league {
            filtered.retain(|&i| self.matches[i].league_slug.eq_ignore_ascii_case(l));
        }
        let mut upcoming: Vec<usize> = filtered
            .iter()
            .copied()
            .filter(|&i| !self.matches[i].is_finished())
            .collect();
        upcoming.sort_by(|&a, &b| {
            let ma = &self.matches[a];
            let mb = &self.matches[b];
            let l = (!ma.is_live()).cmp(&(!mb.is_live()));
            if l != std::cmp::Ordering::Equal {
                return l;
            }
            ma.utc_secs.unwrap_or(i64::MAX).cmp(&mb.utc_secs.unwrap_or(i64::MAX))
        });
        let mut finished: Vec<usize> = filtered
            .iter()
            .copied()
            .filter(|&i| self.matches[i].is_finished())
            .collect();
        finished.sort_by(|&a, &b| {
            self.matches[b]
                .utc_secs
                .unwrap_or(0)
                .cmp(&self.matches[a].utc_secs.unwrap_or(0))
        });
        let ordered: Vec<usize> = if cfg.finished_position == "top" {
            finished.iter().chain(upcoming.iter()).copied().collect()
        } else {
            upcoming.iter().chain(finished.iter()).copied().collect()
        };
        let max_m = cfg.max_matches.max(1);
        let shown: Vec<usize> = ordered.into_iter().take(max_m).collect();
        let shown_up = shown
            .iter()
            .filter(|&&i| !self.matches[i].is_finished())
            .count();
        let shown_fin = shown.len() - shown_up;
        let live_count = shown
            .iter()
            .filter(|&&i| self.matches[i].is_live())
            .count();
        let show_header = cfg.show_finished_header && shown_fin > 0 && shown_up > 0;

        // -------- construction des puces de filtre (sur l'ensemble de base) --------
        let mut chips_date: Vec<Chip> = Vec::new();
        let mut chips_league: Vec<Chip> = Vec::new();
        let mut has_day_row = false;
        let mut has_league_row = false;
        if show_filters && hovered {
            let fin_total = base
                .iter()
                .filter(|&&i| self.matches[i].is_finished())
                .count();
            let mut days: Vec<String> = base
                .iter()
                .filter_map(|&i| match_date_key(&self.matches[i]))
                .collect();
            days.sort();
            days.dedup();
            days.truncate(8);
            let today_d = today.clone();
            let yest = day_offset_key(now, -1);
            let tomo = day_offset_key(now, 1);
            if fin_total > 0 {
                chips_date.push(Chip {
                    key: "__finished".to_string(),
                    label: crate::i18n::tr_fmt("Finished ({})", &[fin_total.to_string()]),
                    logo: String::new(),
                    active: self.filter_finished_only,
                });
            }
            for d in &days {
                // Reconstruit un LocalTime depuis la clé yyyy-MM-dd pour le label.
                let label = if d == &today_d {
                    "Today".to_string()
                } else if d == &yest {
                    "Yesterday".to_string()
                } else if d == &tomo {
                    "Tomorrow".to_string()
                } else {
                    let parts: Vec<i64> = d
                        .split('-')
                        .filter_map(|x| x.parse::<i64>().ok())
                        .collect();
                    if parts.len() == 3 {
                        let dn = days_from_civil(parts[0], parts[1], parts[2]);
                        let wd = (dn + 4).rem_euclid(7) as usize;
                        format!("{} {}", DAY_SHORT[wd], parts[2])
                    } else {
                        d.clone()
                    }
                };
                chips_date.push(Chip {
                    key: d.clone(),
                    label,
                    logo: String::new(),
                    active: self.filter_date.as_deref() == Some(d.as_str()),
                });
            }
            let mut leagues_seen: Vec<(String, String, String)> = Vec::new();
            for &i in &base {
                let m = &self.matches[i];
                let slug = m.league_slug.to_lowercase();
                if !leagues_seen.iter().any(|(s, _, _)| s == &slug) {
                    let name = if m.league.is_empty() {
                        slug.clone()
                    } else {
                        m.league.clone()
                    };
                    leagues_seen.push((slug, name, m.league_logo.clone()));
                }
            }
            leagues_seen.sort_by(|a, b| {
                let fa = is_league_fav(&self.favorite_leagues, &a.0);
                let fb = is_league_fav(&self.favorite_leagues, &b.0);
                fb.cmp(&fa).then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase()))
            });
            for (slug, name, logo) in &leagues_seen {
                chips_league.push(Chip {
                    key: slug.clone(),
                    label: name.clone(),
                    logo: logo.clone(),
                    active: self.filter_league.as_deref() == Some(slug.as_str()),
                });
            }
            has_day_row = days.len() > 1;
            has_league_row = leagues_seen.len() > 1;
            if !has_day_row {
                chips_date.clear();
            }
            if !has_league_row {
                chips_league.clear();
            }
        }
        // -------- géométrie --------
        let header_h = 26.0f32;
        let header_rect = Rect::from_min_size(rect.min, Vec2::new(rect.width(), header_h));
        let status_h = 16.0f32;
        // Les chips peuvent wrapper : on calcule les lignes réelles pour réserver
        // la hauteur du panneau de filtres avant de dimensionner la liste.
        let mut chip_layout_date: Vec<(Rect, usize)> = Vec::new();
        let mut chip_layout_league: Vec<(Rect, usize)> = Vec::new();
        let mut filt_h = 0.0f32;
        if has_day_row || has_league_row {
            let fw = rect.width();
            let mut y = 2.0f32;
            if has_day_row {
                let (pos, h) = layout_chips(ui, fw, &chips_date, y);
                chip_layout_date = pos;
                y = h + 2.0;
            }
            if has_league_row {
                let (pos, h) = layout_chips(ui, fw, &chips_league, y);
                chip_layout_league = pos;
                y = h + 2.0;
            }
            filt_h = y;
        }
        let status_y = rect.bottom() - status_h;
        let filter_y = status_y - filt_h;
        let list_rect = Rect::from_min_max(
            Pos2::new(rect.left(), header_rect.bottom() + 6.0),
            Pos2::new(rect.right(), filter_y.max(rect.top() + 30.0)),
        );

        // -------- header --------
        ui.scope_builder(egui::UiBuilder::new().max_rect(header_rect), |ui| {
            ui.set_clip_rect(header_rect.intersect(ui.clip_rect()));
            let p = ui.painter();
            p.text(
                Pos2::new(header_rect.left(), header_rect.center().y),
                Align2::LEFT_CENTER,
                "⚽ Football",
                semibold.clone(),
                TEXT,
            );
            // Label LIVE + bouton refresh 26x26.
            let refresh_rect = Rect::from_center_size(
                Pos2::new(header_rect.right() - 13.0, header_rect.center().y),
                Vec2::new(26.0, 26.0),
            );
            let r_ref = ui.interact(refresh_rect, ui.id().with("fb_refresh_btn"), Sense::click());
            let refresh_col = if r_ref.hovered() { TEXT } else { dim };
            if self.spinning() && !crate::core::anim::disabled() {
                // Rotation continue du glyphe tant que la requête ESPN tourne
                // (et au moins 700 ms après un clic pour que l'animation soit visible).
                ui.ctx().request_repaint();
                let angle = (ui.input(|i| i.time) as f32 * 6.0) % std::f32::consts::TAU;
                let gal = p.layout_no_wrap(
                    "⟳".to_string(),
                    FontId::proportional(14.0),
                    refresh_col,
                );
                let rv = egui::emath::Rot2::from_angle(angle) * gal.rect.center().to_vec2();
                let pos = refresh_rect.center() - rv;
                p.add(egui::Shape::Text(
                    egui::epaint::TextShape::new(pos, gal, refresh_col).with_angle(angle),
                ));
            } else {
                if self.spin_until.is_some() {
                    self.spin_until = None;
                }
                p.text(
                    refresh_rect.center(),
                    Align2::CENTER_CENTER,
                    "⟳",
                    FontId::proportional(14.0),
                    refresh_col,
                );
            }
            if r_ref.clicked() && !self.loading {
                actions.refresh = true;
                // Réveille immédiatement l'overlay pour démarrer la rotation.
                ui.ctx().request_repaint();
            }
            if r_ref.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if live_count > 0 {
                let live_txt = format!("● {} LIVE", live_count);
                p.text(
                    Pos2::new(refresh_rect.left() - 6.0, header_rect.center().y),
                    Align2::RIGHT_CENTER,
                    live_txt,
                    FontId::new(11.0, egui::FontFamily::Name("semibold".into())),
                    live_c,
                );
            }
        });

        // -------- zone scroll : matchs --------
        if list_rect.height() > 12.0 {
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(list_rect)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
                |ui| {
                    ui.set_width(list_rect.width());
                    ui.set_clip_rect(list_rect.intersect(ui.clip_rect()));
                    egui::ScrollArea::vertical()
                        .id_salt(("football_scroll", ui.id()))
                        .max_height(list_rect.height())
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(list_rect.width());
                            if shown.is_empty() {
                                return;
                            }
                            let dark = cfg.card_theme == "dark";
                            if dark {
                                let mut last_day: Option<String> = None;
                                let mut emitted_up = false;
                                let mut emitted_fin = false;
                                let parts: Vec<(bool, &Vec<usize>)> =
                                    if cfg.finished_position == "top" {
                                        vec![(true, &finished), (false, &upcoming)]
                                    } else {
                                        vec![(false, &upcoming), (true, &finished)]
                                    };
                                for (is_fin, list) in parts {
                                    let count = if is_fin { shown_fin } else { shown_up };
                                    if count == 0 {
                                        continue;
                                    }
                                    if show_header {
                                        let done = if is_fin { emitted_fin } else { emitted_up };
                                        if !done {
                                            if is_fin {
                                                emitted_fin = true;
                                            } else {
                                                emitted_up = true;
                                            }
                                            let text = if is_fin {
                                                crate::i18n::tr_fmt("Finished ({})", &[shown_fin.to_string()])
                                            } else {
                                                crate::i18n::tr_fmt("Upcoming ({})", &[shown_up.to_string()])
                                            };
                                            draw_section_header(ui, &text, accent);
                                        }
                                    }
                                    let take_n = count.min(list.len());
                                    for idx in list.iter().take(take_n) {
                                        let m = &self.matches[*idx];
                                        let day = match_date_key(m).unwrap_or_else(|| "?".to_string());
                                        if last_day.as_deref() != Some(day.as_str()) {
                                            last_day = Some(day);
                                            draw_date_band(ui, m, cfg, &today);
                                        }
                                        draw_dark_card(
                                            ui,
                                            m,
                                            cfg,
                                            &self.favorites,
                                            &self.favorite_leagues,
                                            crest_cache,
                                            &mut actions,
                                            &today,
                                        );
                                    }
                                }
                            } else {
                                let mut emitted_up = false;
                                let mut emitted_fin = false;
                                let parts: Vec<(bool, &Vec<usize>)> =
                                    if cfg.finished_position == "top" {
                                        vec![(true, &finished), (false, &upcoming)]
                                    } else {
                                        vec![(false, &upcoming), (true, &finished)]
                                    };
                                for (is_fin, list) in parts {
                                    let count = if is_fin { shown_fin } else { shown_up };
                                    if count == 0 {
                                        continue;
                                    }
                                    if show_header {
                                        let done = if is_fin { emitted_fin } else { emitted_up };
                                        if !done {
                                            if is_fin {
                                                emitted_fin = true;
                                            } else {
                                                emitted_up = true;
                                            }
                                            let text = if is_fin {
                                                crate::i18n::tr_fmt("Finished ({})", &[shown_fin.to_string()])
                                            } else {
                                                crate::i18n::tr_fmt("Upcoming ({})", &[shown_up.to_string()])
                                            };
                                            draw_section_header(ui, &text, accent);
                                        }
                                    }
                                    let take_n = count.min(list.len());
                                    for idx in list.iter().take(take_n) {
                                        let m = &self.matches[*idx];
                                        draw_classic_row(
                                            ui,
                                            m,
                                            cfg,
                                            &self.favorites,
                                            &self.favorite_leagues,
                                            crest_cache,
                                            &mut actions,
                                            &today,
                                            live_c,
                                        );
                                    }
                                }
                            }
                        });
                },
            );
        }

        // -------- statut (bas) --------
        let status_text = if !self.status.is_empty() {
            self.status.clone()
        } else if self.loaded && shown.is_empty() {
            "No live or upcoming matches right now.".to_string()
        } else {
            String::new()
        };
        if !status_text.is_empty() && status_y >= rect.top() {
            let sr = Rect::from_min_size(Pos2::new(rect.left(), status_y), Vec2::new(rect.width(), status_h));
            let gal = ui.painter().layout(
                status_text,
                FontId::proportional(10.0),
                faint,
                sr.width().max(20.0),
            );
            ui.painter().galley(Pos2::new(sr.left(), sr.top() + 4.0), gal, faint);
        }

        // -------- filtres rapides au survol --------
        if has_day_row || has_league_row {
            let filter_rect = Rect::from_min_size(
                Pos2::new(rect.left(), filter_y),
                Vec2::new(rect.width(), filt_h),
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(filter_rect), |ui| {
                ui.set_clip_rect(filter_rect.intersect(ui.clip_rect()));
                for (rects, chips, is_league) in [
                    (&chip_layout_date, &chips_date, false),
                    (&chip_layout_league, &chips_league, true),
                ] {
                    for (idx, (r, key)) in rects.iter().enumerate() {
                        let chip = &chips[*key];
                        let abs = Rect::from_min_size(
                            Pos2::new(filter_rect.left() + r.left(), filter_rect.top() + r.top()),
                            r.size(),
                        );
                        let resp = ui.interact(
                            abs,
                            ui.id().with(("fb_chip", &chip.key, idx)),
                            Sense::click(),
                        );
                        let bg = if chip.active {
                            Color32::from_rgba_unmultiplied(0x7D, 0xD3, 0xFC, 0x40)
                        } else {
                            Color32::from_rgb(0x1E, 0x1F, 0x22)
                        };
                        ui.painter().rect_filled(abs, CornerRadius::same(10), bg);
                        ui.painter().rect_stroke(
                            abs,
                            CornerRadius::same(10),
                            Stroke::new(
                                1.0,
                                if chip.active {
                                    accent
                                } else {
                                    Color32::from_rgba_unmultiplied(255, 255, 255, 0x30)
                                },
                            ),
                            egui::StrokeKind::Inside,
                        );
                        let mut tx = abs.left() + 8.0;
                        if !chip.logo.is_empty() {
                            // Logo de ligue 12x12 si ses bytes sont connus.
                            if let Some(sample) = self
                                .matches
                                .iter()
                                .find(|m| m.league_slug.eq_ignore_ascii_case(&chip.key))
                            {
                                if let Some(t) = crest_tex(
                                    ui.ctx(),
                                    crest_cache,
                                    &sample.league_logo,
                                    &sample.league_logo_bytes,
                                ) {
                                    ui.painter().image(
                                        t.id(),
                                        Rect::from_center_size(
                                            Pos2::new(tx + 6.0, abs.center().y),
                                            Vec2::splat(12.0),
                                        ),
                                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                        Color32::WHITE,
                                    );
                                }
                            }
                            tx += 15.0;
                        }
                        ui.painter().text(
                            Pos2::new(tx, abs.center().y),
                            Align2::LEFT_CENTER,
                            &chip.label,
                            FontId::proportional(10.0),
                            if chip.active {
                                Color32::WHITE
                            } else {
                                Color32::from_rgb(0x8A, 0x8E, 0x96)
                            },
                        );
                        if resp.double_clicked() {
                            if is_league {
                                actions.set_league_filter = Some(None);
                            } else if chip.key == "__finished" {
                                actions.set_finished_only = Some(false);
                            } else {
                                actions.set_date_filter = Some(None);
                            }
                        } else if resp.clicked() {
                            if is_league {
                                actions.set_league_filter = Some(if chip.active {
                                    None
                                } else {
                                    Some(chip.key.clone())
                                });
                            } else if chip.key == "__finished" {
                                actions.set_finished_only = Some(!chip.active);
                            } else {
                                actions.set_date_filter = Some(if chip.active {
                                    None
                                } else {
                                    Some(chip.key.clone())
                                });
                            }
                        }
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                    }
                }
            });
        }

        // -------- applique actions --------
        if actions.refresh {
            self.refresh(cmd);
            ui.ctx().request_repaint();
        }
        if let Some(t) = actions.toggle_team.take() {
            toggle_fav(&mut self.favorites, &t);
        }
        if let Some(l) = actions.toggle_league.take() {
            toggle_league_fav(&mut self.favorite_leagues, &l);
        }
        if let Some(lo) = actions.open_url.take() {
            let _ = crate::platform::shell::launch(&lo);
        }
        if let Some(v) = actions.set_finished_only {
            self.filter_finished_only = v;
        }
        if let Some(v) = actions.set_date_filter {
            self.filter_date = v;
        }
        if let Some(v) = actions.set_league_filter {
            self.filter_league = v;
        }

        // -------- fenêtre Favorites… --------
        // La fenêtre Favorites est rendue dans son propre viewport
        // (draw_favorites_viewport) pour ne pas être rognée dans l'îlot.
    }

    /// Fenêtre "Follow teams" (viewport dédié, équivalent FootballTeamSearchWindow).
    pub fn draw_favorites_viewport(&mut self, ctx: &egui::Context, cmd: &Sender<FootballCmd>) {
        let mut open_win = true;
        let mut search = self.fav_search.clone();
        let mut favs = self.favorites.clone();
        let mut fav_leagues = self.favorite_leagues.clone();
        let mut focus_pending = self.fav_focus_pending;
        let mut following_only = self.fav_following_only;
        let mut refresh_clicked = false;
        let mut close_clicked = false;
        let mut teams: Vec<FootballTeam> = Vec::new();
        for t in &self.known_teams {
            push_team(&mut teams, &t.name, &t.league_slug);
        }
        for m in &self.matches {
            push_team(&mut teams, &m.home, &m.league_slug);
            push_team(&mut teams, &m.away, &m.league_slug);
        }
        for f in &favs {
            push_team(&mut teams, f, "");
        }
        teams.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        let loading = self.fav_loading;
        let screen = ctx.content_rect();
        let accent = Color32::from_rgb(0x7D, 0xD3, 0xFC);
        let hint_c = Color32::from_rgba_unmultiplied(255, 255, 255, 0x80);
        let win_resp = egui::Window::new(crate::i18n::tr("Follow teams"))
            .collapsible(false)
            .resizable(false)
            .default_size([320.0, 420.0])
            .default_pos(Pos2::new(
                screen.center().x - 160.0,
                screen.center().y - 210.0,
            ))
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(0x1E, 0x1E, 0x1E))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(0x33, 0x33, 0x33)))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(egui::Margin::same(12)),
            )
            .open(&mut open_win)
            .show(ctx, |ui| {
                ui.set_width(296.0);
                ui.label(
                    egui::RichText::new(crate::i18n::tr("Search teams"))
                        .size(14.0)
                        .strong()
                        .color(Color32::WHITE),
                );
                ui.add_space(4.0);
                let te = egui::Frame::new()
                    .fill(Color32::from_rgb(0x2D, 0x2D, 0x2D))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(0x44, 0x44, 0x44)))
                    .corner_radius(CornerRadius::same(2))
                    .inner_margin(egui::Margin::symmetric(6, 4))
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut search)
                                .frame(egui::Frame::NONE)
                                .hint_text(&crate::i18n::tr("Search teams..."))
                                .desired_width(f32::INFINITY)
                                .text_color(Color32::WHITE)
                                .font(FontId::proportional(13.0)),
                        )
                    })
                    .inner;
                if focus_pending {
                    te.request_focus();
                    focus_pending = false;
                }
                ui.add_space(4.0);
                if fav_check_row(ui, following_only, "Following only") {
                    following_only = !following_only;
                }
                ui.add_space(2.0);
                let q = search_norm(&search);
                let mut shown_teams = 0usize;
                egui::ScrollArea::vertical()
                    .id_salt("fb_fav_scroll")
                    .max_height(250.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            egui::RichText::new(crate::i18n::tr("Leagues (follow = all its matches)"))
                                .size(11.0)
                                .strong()
                                .color(accent),
                        );
                        for (slug, name) in CURATED_LEAGUES {
                            if !q.is_empty()
                                && !search_norm(name).contains(&q)
                                && !slug.to_lowercase().contains(&q)
                            {
                                continue;
                            }
                            let checked = is_league_fav(&fav_leagues, slug);
                            if following_only && !checked {
                                continue;
                            }
                            if fav_check_row(ui, checked, name) {
                                toggle_league_fav(&mut fav_leagues, slug);
                            }
                        }
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(crate::i18n::tr("Teams"))
                                .size(11.0)
                                .strong()
                                .color(accent),
                        );
                        for t in &teams {
                            if !q.is_empty()
                                && !search_norm(&t.name).contains(&q)
                                && !fr_alias_match(&t.name, &q)
                            {
                                continue;
                            }
                            let checked = favs.iter().any(|f| f.eq_ignore_ascii_case(&t.name));
                            if following_only && !checked {
                                continue;
                            }
                            shown_teams += 1;
                            if shown_teams > 60 {
                                break;
                            }
                            if fav_check_row(ui, checked, &t.name) {
                                toggle_fav(&mut favs, &t.name);
                            }
                        }
                        if shown_teams == 0 {
                            let msg = if following_only && q.is_empty() {
                                "No followed teams yet."
                            } else if q.is_empty() {
                                "No teams loaded yet - refresh the widget first."
                            } else {
                                "No match. Try another spelling."
                            };
                            ui.label(egui::RichText::new(msg).size(11.0).color(hint_c));
                        }
                    });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let status = if loading {
                        crate::i18n::tr("Loading teams...")
                    } else {
                        crate::i18n::tr_fmt("{} teams worldwide.", &[teams.len().to_string()])
                    };
                    ui.label(egui::RichText::new(status).size(10.0).color(hint_c));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button(crate::i18n::tr("Refresh")).clicked() {
                            refresh_clicked = true;
                        }
                    });
                });
                ui.add_space(6.0);
                let close_btn = egui::Button::new(
                    egui::RichText::new(crate::i18n::tr("Close")).color(Color32::WHITE),
                )
                .fill(Color32::from_rgb(0x3B, 0x82, 0xF6))
                .stroke(Stroke::NONE)
                .corner_radius(CornerRadius::same(4));
                if ui
                    .add_sized([ui.available_width(), 28.0], close_btn)
                    .clicked()
                {
                    close_clicked = true;
                }
            });
        self.fav_search = search;
        self.favorites = favs;
        self.favorite_leagues = fav_leagues;
        self.fav_focus_pending = focus_pending;
        self.fav_following_only = following_only;
        self.fav_rect = win_resp.map(|r| r.response.rect);
        if refresh_clicked {
            self.fav_loading = true;
            self.refresh(cmd);
            let leagues: Vec<String> = CURATED_LEAGUES.iter().map(|(s, _)| s.to_string()).collect();
            let _ = cmd.send(FootballCmd::FetchTeams { leagues });
        }
        if !open_win || close_clicked {
            self.show_favorites = false;
            self.fav_rect = None;
        }
    }
}

fn push_team(teams: &mut Vec<FootballTeam>, name: &str, slug: &str) {
    if name.is_empty() {
        return;
    }
    if !teams.iter().any(|t| t.name.eq_ignore_ascii_case(name)) {
        teams.push(FootballTeam {
            name: name.to_string(),
            league_slug: slug.to_string(),
        });
    }
}

/// Minuscule + accents retirés ("Türkiye" -> "turkiye"), comme SearchNorm du .NET.
fn search_norm(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.trim().to_lowercase().chars() {
        match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => out.push('a'),
            'æ' => out.push_str("ae"),
            'ç' => out.push('c'),
            'è' | 'é' | 'ê' | 'ë' => out.push('e'),
            'ì' | 'í' | 'î' | 'ï' => out.push('i'),
            'ñ' => out.push('n'),
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' => out.push('o'),
            'œ' => out.push_str("oe"),
            'ù' | 'ú' | 'û' | 'ü' => out.push('u'),
            'ý' | 'ÿ' => out.push('y'),
            'ß' => out.push_str("ss"),
            _ => out.push(c),
        }
    }
    out
}

/// Exonymes français -> noms ESPN (équipes nationales).
fn fr_alias_match(espn_name: &str, q: &str) -> bool {
    const ALIASES: &[(&str, &str)] = &[
        ("angleterre", "england"),
        ("espagne", "spain"),
        ("allemagne", "germany"),
        ("italie", "italy"),
        ("pays-bas", "netherlands"),
        ("pays bas", "netherlands"),
        ("hollande", "netherlands"),
        ("belgique", "belgium"),
        ("suisse", "switzerland"),
        ("pologne", "poland"),
        ("croatie", "croatia"),
        ("serbie", "serbia"),
        ("turquie", "turkiye"),
        ("turc", "turkiye"),
        ("grece", "greece"),
        ("suede", "sweden"),
        ("norvege", "norway"),
        ("danemark", "denmark"),
        ("autriche", "austria"),
        ("ecosse", "scotland"),
        ("galles", "wales"),
        ("pays de galles", "wales"),
        ("irlande", "ireland"),
        ("roumanie", "romania"),
        ("hongrie", "hungary"),
        ("tchequie", "czechia"),
        ("armenie", "armenia"),
        ("azerbaidjan", "azerbaijan"),
        ("bielorussie", "belarus"),
        ("chypre", "cyprus"),
        ("georgie", "georgia"),
        ("moldavie", "moldova"),
        ("macedoine", "macedonia"),
        ("montenegro", "montenegro"),
    ];
    if q.is_empty() || espn_name.is_empty() {
        return false;
    }
    let norm = search_norm(espn_name);
    for (fr, en) in ALIASES {
        if (q.contains(fr) || q.contains(en)) && norm.contains(en) {
            return true;
        }
    }
    false
}

/// Ligne à cocher style .NET (case 14 px, texte blanc 12 px).
fn fav_check_row(ui: &mut Ui, checked: bool, label: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), 22.0),
        Sense::click(),
    );
    let p = ui.painter();
    let bx = Rect::from_min_size(
        Pos2::new(rect.left() + 1.0, rect.center().y - 7.0),
        Vec2::splat(14.0),
    );
    if checked {
        p.rect_filled(bx, CornerRadius::same(3), Color32::from_rgb(0x3B, 0x82, 0xF6));
        let s = Stroke::new(1.8, Color32::WHITE);
        p.line_segment(
            [
                Pos2::new(bx.left() + 3.0, bx.center().y),
                Pos2::new(bx.left() + 6.0, bx.bottom() - 4.0),
            ],
            s,
        );
        p.line_segment(
            [
                Pos2::new(bx.left() + 6.0, bx.bottom() - 4.0),
                Pos2::new(bx.right() - 3.0, bx.top() + 4.0),
            ],
            s,
        );
    } else {
        p.rect_stroke(
            bx,
            CornerRadius::same(3),
            Stroke::new(1.0, Color32::from_rgb(0x66, 0x66, 0x66)),
            egui::StrokeKind::Inside,
        );
    }
    p.text(
        Pos2::new(rect.left() + 22.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(12.0),
        Color32::WHITE,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

struct Chip {
    key: String,
    label: String,
    logo: String,
    active: bool,
}

fn layout_chips(
    ui: &Ui,
    width: f32,
    chips: &[Chip],
    start_y: f32,
) -> (Vec<(Rect, usize)>, f32) {
    let mut out = Vec::new();
    let mut x = 0.0f32;
    let mut y = start_y;
    let h = 22.0f32;
    let gap = 4.0f32;
    for (i, c) in chips.iter().enumerate() {
        let tw = font_w(ui, &c.label, FontId::proportional(10.0));
        let icon = if c.logo.is_empty() { 0.0 } else { 15.0 };
        let w = 8.0 + icon + tw + 8.0;
        if x + w > width && x > 0.0 {
            x = 0.0;
            y += h + gap;
        }
        out.push((Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h)), i));
        x += w + gap;
    }
    (out, y + h)
}

fn draw_section_header(ui: &mut Ui, text: &str, accent: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.0), Sense::hover());
    ui.painter().text(
        Pos2::new(rect.left() + 2.0, rect.top() + 9.0),
        Align2::LEFT_CENTER,
        text,
        FontId::new(11.0, egui::FontFamily::Name("semibold".into())),
        accent,
    );
}

fn draw_date_band(ui: &mut Ui, m: &MatchInfo, cfg: &FootballConfig, today: &str) {
    let dark_date = Color32::from_rgb(0x8A, 0x8E, 0x96);
    let (text, is_today) = match m.utc_secs {
        None => ("-".to_string(), false),
        Some(s) => {
            let lt = local_time(s);
            let k = date_key(lt);
            if &k == today {
                ("Today".to_string(), true)
            } else if k == day_offset_key(s, 1) {
                ("Tomorrow".to_string(), true)
            } else if k == day_offset_key(s, -1) {
                ("Yesterday".to_string(), true)
            } else {
                (format_band_date(lt, cfg), false)
            }
        }
    };
    let fs = if is_today {
        opt_size(cfg.today_font_size, 12.0)
    } else {
        opt_size(cfg.date_font_size, 12.0)
    };
    let color = if is_today {
        opt_color(&cfg.today_color).unwrap_or(dark_date)
    } else {
        opt_color(&cfg.date_color).unwrap_or(dark_date)
    };
    let row_h = 24.0f32.max(fs + 10.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), row_h), Sense::hover());
    ui.painter().text(
        Pos2::new(rect.left() + 2.0, rect.top() + row_h * 0.5),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(fs),
        color,
    );
    let _ = ui.allocate_space(Vec2::new(0.0, 0.0));
    // marge basse (4) + haut (6) : le bandeau complet fait ~28 px ; on a déjà 24.
    ui.add_space(cfg.date_gap.clamp(-40.0, 40.0));
}

#[allow(clippy::too_many_arguments)]
fn draw_classic_row(
    ui: &mut Ui,
    m: &MatchInfo,
    cfg: &FootballConfig,
    favorites: &[String],
    favorite_leagues: &[String],
    crest_cache: &mut HashMap<String, egui::TextureHandle>,
    actions: &mut FbActions,
    today: &str,
    live_c: Color32,
) {
    let s = cfg.card_scale.clamp(0.5, 1.5);
    let row_gap = cfg.row_gap.clamp(-64.0, 64.0) * s;
    let line_gap = cfg.line_gap.clamp(-64.0, 64.0) * s;
    let vs_gap = cfg.vs_gap.clamp(-64.0, 64.0) * s;
    let team_gap = cfg.team_gap.clamp(-32.0, 32.0) * s;
    let crest_sz = if cfg.logo_size > 0.0 {
        cfg.logo_size.clamp(6.0, 96.0) * s
    } else {
        18.0 * s
    };
    let extra = (crest_sz - 18.0 * s).max(0.0);
    let row_h = (46.0 * s + extra + line_gap).max(24.0 * s);
    let alloc_h = (row_h + row_gap).max(1.0);
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), alloc_h),
        Sense::hover(),
    );
    let row = Rect::from_min_size(rect.min, Vec2::new(rect.width(), row_h));
    let p = ui.painter().clone();
    let text_c = Color32::from_rgb(0xF0, 0xF0, 0xF0);
    let dim = Color32::from_rgba_unmultiplied(255, 255, 255, 0x80);
    let faint = Color32::from_rgba_unmultiplied(255, 255, 255, 0x50);
    let live = opt_color(&cfg.live_color).unwrap_or(live_c);
    let accent = Color32::from_rgb(0x7D, 0xD3, 0xFC);
    let fin_brush = if m.is_finished() {
        let c = finished_color(cfg);
        if c == Color32::TRANSPARENT {
            None
        } else {
            Some(c)
        }
    } else {
        None
    };
    let top_y = row.top() + 7.0 * s;
    let date_fs = opt_size(cfg.date_font_size, 10.0);
    let today_fs = opt_size(cfg.today_font_size, 10.0);
    // Statut (gauche).
    if m.is_live() {
        let clock = if m.clock.is_empty() { "LIVE" } else { &m.clock };
        p.text(
            Pos2::new(row.left(), top_y),
            Align2::LEFT_CENTER,
            format!("● {}", clock),
            FontId::new(date_fs * s, egui::FontFamily::Name("semibold".into())),
            live,
        );
    } else if m.is_finished() {
        let label = if cfg.show_finished_dates {
            if let Some(u) = m.utc_secs {
                format!("{} · FT", format_short_date(local_time(u), today, cfg))
            } else {
                "FT".to_string()
            }
        } else {
            "FT".to_string()
        };
        p.text(
            Pos2::new(row.left(), top_y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(date_fs * s),
            fin_brush.unwrap_or(faint),
        );
    } else {
        let mut when_is_today = false;
        let when = if let Some(u) = m.utc_secs {
            let lt = local_time(u);
            let k = date_key(lt);
            let hm = format!("{:02}:{:02}", lt.hh, lt.mm);
            if k == today {
                when_is_today = true;
                format!("Today {}", hm)
            } else if k == day_offset_key(u, 1) {
                when_is_today = true;
                format!("Tomorrow {}", hm)
            } else if k == day_offset_key(u, -1) {
                when_is_today = true;
                format!("Yesterday {}", hm)
            } else {
                match cfg.date_format.as_str() {
                    "numeric" => format!("{:02}/{:02}/{:02} {}", lt.d, lt.m, lt.y % 100, hm),
                    "daynumeric" => format!(
                        "{} {:02}/{:02}/{:02} {}",
                        DAY_SHORT[lt.wd],
                        lt.d,
                        lt.m,
                        lt.y % 100,
                        hm
                    ),
                    _ => format!("{} {}", DAY_SHORT[lt.wd], hm),
                }
            }
        } else {
            "—".to_string()
        };
        let when_fs = if when_is_today { today_fs } else { date_fs };
        let when_col = if when_is_today {
            opt_color(&cfg.today_color).unwrap_or(dim)
        } else {
            opt_color(&cfg.date_color).unwrap_or(dim)
        };
        p.text(
            Pos2::new(row.left(), top_y),
            Align2::LEFT_CENTER,
            when,
            FontId::proportional(when_fs * s),
            when_col,
        );
    }
    // Ligue (droite) : ★ + logo 12 + nom 9.
    let league_fav = is_league_fav(favorite_leagues, &m.league_slug);
    let lname = if m.league.is_empty() {
        m.league_slug.as_str()
    } else {
        m.league.as_str()
    };
    let star_txt = if league_fav { "★ " } else { "☆ " };
    let star_f = FontId::proportional(opt_size(cfg.league_font_size, 9.0) * s);
    let name_f = FontId::proportional(opt_size(cfg.league_font_size, 9.0) * s);
    let sw = font_w(ui, star_txt, star_f.clone());
    let nw = font_w(ui, lname, name_f.clone());
    let has_llogo = !m.league_logo.is_empty() && !m.league_logo_bytes.is_empty();
    let lig_w = sw + if has_llogo { 15.0 * s } else { 0.0 } + nw;
    let lig_rect = Rect::from_min_size(
        Pos2::new(row.right() - lig_w, row.top() + 1.0 * s),
        Vec2::new(lig_w, 16.0 * s),
    );
    let r_lig = ui.interact(
        lig_rect,
        ui.id().with(("fb_row_league", &m.league_slug, &m.id)),
        Sense::click(),
    );
    let mut lx = lig_rect.left();
    p.text(
        Pos2::new(lx, lig_rect.center().y),
        Align2::LEFT_CENTER,
        star_txt,
        star_f,
        if league_fav { accent } else { faint },
    );
    lx += sw;
    if has_llogo {
        if let Some(t) = crest_tex(ui.ctx(), crest_cache, &m.league_logo, &m.league_logo_bytes) {
            p.image(
                t.id(),
                Rect::from_center_size(Pos2::new(lx + 6.0 * s, lig_rect.center().y), Vec2::splat(12.0 * s)),
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        lx += 15.0 * s;
    }
    p.text(
        Pos2::new(lx, lig_rect.center().y),
        Align2::LEFT_CENTER,
        lname,
        name_f,
        opt_color(&cfg.league_color).unwrap_or(faint),
    );
    if r_lig.clicked() {
        actions.toggle_league = Some(m.league_slug.clone());
    }
    if r_lig.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    // Ligne équipes : home (aligné à droite) | score | away (aligné à gauche).
    let score_txt = if (m.is_live() || m.is_finished()) && m.score_text().is_some() {
        m.score_text().unwrap()
    } else {
        "vs".to_string()
    };
    let score_font = FontId::new(
        opt_size(cfg.score_font_size, 13.0) * s,
        egui::FontFamily::Name("semibold".into()),
    );
    let score_w = font_w(ui, &score_txt, score_font.clone());
    let mid_y = (row.top() + 30.0 * s + extra * 0.5 + line_gap)
        .clamp(row.top() + 12.0 * s, (row.bottom() - 8.0 * s).max(row.top() + 12.0 * s));
    let score_rect = Rect::from_center_size(
        Pos2::new(row.center().x, mid_y),
        Vec2::new(score_w + 16.0 * s, 22.0 * s),
    );
    let r_score = ui.interact(
        score_rect,
        ui.id().with(("fb_row_score", &m.id)),
        Sense::click(),
    );
    let score_col = if m.is_live() {
        live
    } else if let Some(sc) = opt_color(&cfg.score_color) {
        sc
    } else if let Some(fc) = fin_brush {
        fc
    } else {
        text_c
    };
    p.text(
        score_rect.center(),
        Align2::CENTER_CENTER,
        &score_txt,
        score_font,
        score_col,
    );
    if r_score.clicked() {
        open_match(m, cfg, actions);
    }
    if r_score.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let mid_gap = score_w * 0.5 + 16.0 * s + vs_gap;
    let home_fav = is_fav(favorites, &m.home, &m.home_id);
    let away_fav = is_fav(favorites, &m.away, &m.away_id);
    // On ne peut pas emprunter `crest_cache` dans deux closures simultanément :
    // on peint les blocs directement ici.
    let draw_block = |ui: &mut Ui,
                      team_name: &str,
                      abbr: &str,
                      logo: &str,
                      bytes: &[u8],
                      fav: bool,
                      align_right: bool,
                      crest_cache: &mut HashMap<String, egui::TextureHandle>,
                      actions: &mut FbActions,
                      id_key: &str| {
        let name = if team_name.is_empty() { "?" } else { team_name };
        let shown = team_display_name(cfg, name, abbr);
        let name_short = trunc(&shown, 16);
        let name_f = FontId::proportional(opt_size(cfg.team_font_size, 12.0) * s);
        let star_txt = if fav { "★ " } else { "☆ " };
        let star_f = FontId::proportional(11.0 * s);
        let sw = font_w(ui, star_txt, star_f.clone());
        let nw = font_w(ui, &name_short, name_f.clone());
        let crest_w = crest_sz;
        let total = sw + crest_w + team_gap + nw;
        let (start_x, cream_x) = if align_right {
            ((row.center().x - mid_gap - total).max(row.left()),
             row.center().x - mid_gap - nw - team_gap - crest_w * 0.5)
        } else {
            (row.center().x + mid_gap, row.center().x + mid_gap + sw + crest_w * 0.5)
        };
        let block_rect = Rect::from_min_size(
            Pos2::new(start_x, mid_y - 11.0 * s),
            Vec2::new(total.max(10.0), 22.0 * s),
        );
        let r_block = ui.interact(
            block_rect,
            ui.id().with(("fb_team", id_key, &m.id)),
            Sense::click(),
        );
        let star_rect = Rect::from_min_size(block_rect.min, Vec2::new(sw.max(10.0), 22.0 * s));
        let p = ui.painter();
        let name_col = opt_color(&cfg.team_color).unwrap_or_else(|| fin_brush.unwrap_or(text_c));
        if align_right {
            p.text(
                Pos2::new(row.center().x - mid_gap, mid_y),
                Align2::RIGHT_CENTER,
                &name_short,
                name_f,
                name_col,
            );
            draw_crest(
                ui,
                crest_cache,
                Rect::from_center_size(Pos2::new(cream_x, mid_y), Vec2::splat(crest_sz)),
                logo,
                bytes,
                abbr,
                cfg.show_crests,
            );
            p.text(
                Pos2::new(start_x, mid_y),
                Align2::LEFT_CENTER,
                star_txt,
                star_f.clone(),
                if fav { accent } else { faint },
            );
        } else {
            p.text(
                Pos2::new(start_x, mid_y),
                Align2::LEFT_CENTER,
                star_txt,
                star_f.clone(),
                if fav { accent } else { faint },
            );
            draw_crest(
                ui,
                crest_cache,
                Rect::from_center_size(Pos2::new(cream_x, mid_y), Vec2::splat(crest_sz)),
                logo,
                bytes,
                abbr,
                cfg.show_crests,
            );
            p.text(
                Pos2::new(start_x + sw + crest_sz + team_gap, mid_y),
                Align2::LEFT_CENTER,
                &name_short,
                name_f,
                name_col,
            );
        }
        if r_block.clicked() {
            if let Some(pp) = r_block.interact_pointer_pos() {
                if star_rect.contains(pp) {
                    actions.toggle_team = Some(team_name.to_string());
                } else {
                    open_google_team(team_name, actions);
                }
            }
        }
        if r_block.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    };
    {
        // Les deux blocs sont peints séquentiellement (pas de double borrow).
        draw_block(
            ui,
            &m.home,
            &m.home_abbr,
            &m.home_logo,
            &m.home_logo_bytes,
            home_fav,
            true,
            crest_cache,
            actions,
            "h",
        );
        draw_block(
            ui,
            &m.away,
            &m.away_abbr,
            &m.away_logo,
            &m.away_logo_bytes,
            away_fav,
            false,
            crest_cache,
            actions,
            "a",
        );
    }
}

fn open_match(m: &MatchInfo, cfg: &FootballConfig, actions: &mut FbActions) {
    if cfg.match_click_action == "google" {
        let q = format!("{} vs {}", m.home, m.away);
        let enc = crate::net::radio_browser::percent_encode(&q);
        actions.open_url = Some(format!("https://www.google.com/search?q={}", enc));
    } else if !m.id.is_empty() && m.id.chars().all(|c| c.is_ascii_digit()) {
        actions.open_url = Some(format!(
            "https://www.espn.com/soccer/match/_/gameId/{}",
            m.id
        ));
    }
}

fn open_google_team(name: &str, actions: &mut FbActions) {
    let enc = crate::net::radio_browser::percent_encode(name);
    actions.open_url = Some(format!("https://www.google.com/search?q={}", enc));
}

#[allow(clippy::too_many_arguments)]
fn draw_dark_card(
    ui: &mut Ui,
    m: &MatchInfo,
    cfg: &FootballConfig,
    favorites: &[String],
    favorite_leagues: &[String],
    crest_cache: &mut HashMap<String, egui::TextureHandle>,
    actions: &mut FbActions,
    today: &str,
) {
    let s = cfg.card_scale.clamp(0.5, 1.5);
    let card_gap = cfg.card_gap.clamp(-64.0, 64.0) * s;
    let line_gap = cfg.line_gap.clamp(-64.0, 64.0) * s;
    let vs_gap = cfg.vs_gap.clamp(-64.0, 64.0) * s;
    let team_gap = cfg.team_gap.clamp(-32.0, 32.0) * s;
    let crest_sz = if cfg.logo_size > 0.0 {
        cfg.logo_size.clamp(6.0, 96.0) * s
    } else {
        28.0 * s
    };
    let extra = (crest_sz - 28.0 * s).max(0.0);
    let card_h = (96.0 * s + extra + line_gap).max(48.0 * s);
    let h = (card_h + card_gap).max(1.0);
    let (outer, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
    let card = Rect::from_min_size(outer.min, Vec2::new(outer.width(), card_h));
    let p = ui.painter().clone();
    let dark_card = Color32::from_rgb(0x18, 0x19, 0x1C);
    let dark_date = Color32::from_rgb(0x8A, 0x8E, 0x96);
    let white = Color32::WHITE;
    let live = opt_color(&cfg.live_color).unwrap_or(Color32::from_rgb(0xFF, 0x5F, 0x56));
    let accent = Color32::from_rgb(0x7D, 0xD3, 0xFC);
    let fin_brush = if m.is_finished() {
        let c = finished_color(cfg);
        if c == Color32::TRANSPARENT {
            None
        } else {
            Some(c)
        }
    } else {
        None
    };
    p.rect_filled(card, CornerRadius::same(8), dark_card);
    let pad_x = 10.0 * s;
    let pad_top = 8.0 * s;
    let center_w = 64.0 * s + 20.0 * s + vs_gap;
    let col_w = ((card.width() - pad_x * 2.0 - center_w) * 0.5).max(40.0);
    let home_cx = card.left() + pad_x + col_w * 0.5;
    let away_cx = card.right() - pad_x - col_w * 0.5;
    let cx = card.center().x;
    // Watermark ballon.
    let ball_a = (0.08 * 255.0) as u8;
    p.text(
        Pos2::new(cx, card.top() + pad_top + 32.0 * s),
        Align2::CENTER_CENTER,
        "⚽",
        FontId::proportional(34.0 * s),
        Color32::from_rgba_unmultiplied(255, 255, 255, ball_a),
    );

    let draw_team = |ui: &mut Ui,
                     team_name: &str,
                     abbr: &str,
                     logo: &str,
                     bytes: &[u8],
                     fav: bool,
                     cx_team: f32,
                     crest_cache: &mut HashMap<String, egui::TextureHandle>,
                     actions: &mut FbActions,
                     id_key: &str| {
        let mut y = card.top() + pad_top;
        if cfg.show_crests && !logo.is_empty() {
            draw_crest(
                ui,
                crest_cache,
                Rect::from_center_size(
                    Pos2::new(cx_team, y + crest_sz * 0.5),
                    Vec2::splat(crest_sz),
                ),
                logo,
                bytes,
                "",
                true,
            );
            y += crest_sz + team_gap;
        }
        let shown = team_display_name(cfg, team_name, abbr);
        let is_abbr_fmt = cfg.team_name_format == "abbr";
        let disp = if is_abbr_fmt { shown } else { trunc(&shown, 14) };
        let team_fs = if cfg.team_font_size > 0.0 {
            cfg.team_font_size
        } else if is_abbr_fmt {
            14.0
        } else {
            11.5
        };
        let team_col = opt_color(&cfg.team_color).unwrap_or_else(|| fin_brush.unwrap_or(white));
        ui.painter().text(
            Pos2::new(cx_team, y + 8.0 * s),
            Align2::CENTER_CENTER,
            disp,
            FontId::new(team_fs * s, egui::FontFamily::Name("semibold".into())),
            team_col,
        );
        y += 18.0 * s;
        let star_rect = Rect::from_center_size(
            Pos2::new(cx_team, y + 4.0 * s),
            Vec2::new(22.0 * s, 16.0 * s),
        );
        ui.painter().text(
            star_rect.center(),
            Align2::CENTER_CENTER,
            if fav { "★" } else { "☆" },
            FontId::proportional(9.0 * s),
            if fav { accent } else { dark_date },
        );
        let col_rect = Rect::from_min_size(
            Pos2::new(cx_team - col_w * 0.5, card.top() + pad_top),
            Vec2::new(col_w, (y + 14.0 * s).max(40.0 * s) - (card.top() + pad_top)),
        );
        let r_col = ui.interact(col_rect, ui.id().with(("fb_dark_team", id_key, &m.id)), Sense::click());
        if r_col.clicked() {
            if let Some(pp) = r_col.interact_pointer_pos() {
                if star_rect.contains(pp) {
                    actions.toggle_team = Some(team_name.to_string());
                } else {
                    open_google_team(team_name, actions);
                }
            }
        }
        if r_col.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    };

    let main_cy = (card.top() + pad_top + 30.0 * s + extra * 0.5 + line_gap * 0.35)
        .clamp(card.top() + pad_top + 12.0 * s, (card.bottom() - 8.0 * s).max(card.top() + pad_top + 12.0 * s));
    let home_fav = is_fav(favorites, &m.home, &m.home_id);
    let away_fav = is_fav(favorites, &m.away, &m.away_id);
    // Bloc centre.
    let center_rect = Rect::from_min_size(
        Pos2::new(cx - center_w * 0.5, card.top() + pad_top),
        Vec2::new(center_w, 80.0 * s + extra),
    );
    let r_center = ui.interact(
        center_rect,
        ui.id().with(("fb_dark_center", &m.id)),
        Sense::click(),
    );
    let main;
    let mut main_c = white;
    let mut sub = String::new();
    let mut sub_c = dark_date;
    if m.is_live() {
        main = m.score_text().unwrap_or_else(|| "LIVE".to_string());
        sub = if m.clock.is_empty() {
            "LIVE".to_string()
        } else {
            m.clock.clone()
        };
        sub_c = live;
    } else if m.is_finished() {
        main = m.score_text().unwrap_or_else(|| "FT".to_string());
        sub = "FT".to_string();
        if let Some(fc) = fin_brush {
            main_c = fc;
            sub_c = fc;
        }
    } else if let Some(u) = m.utc_secs {
        let lt = local_time(u);
        main = format!("{:02}:{:02}", lt.hh, lt.mm);
    } else {
        main = "—".to_string();
    }
    if let Some(sc) = opt_color(&cfg.score_color) {
        if !m.is_live() {
            main_c = sc;
        }
    }
    p.text(
        Pos2::new(cx, main_cy),
        Align2::CENTER_CENTER,
        &main,
        FontId::new(
            opt_size(cfg.score_font_size, 16.0) * s,
            egui::FontFamily::Name("semibold".into()),
        ),
        main_c,
    );
    if !sub.is_empty() {
        p.text(
            Pos2::new(cx, main_cy + 16.0 * s),
            Align2::CENTER_CENTER,
            format!("● {}", sub),
            FontId::new(9.0 * s, egui::FontFamily::Name("semibold".into())),
            sub_c,
        );
    }
    if r_center.clicked() {
        open_match(m, cfg, actions);
    }
    if r_center.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    draw_team(
        ui,
        &m.home,
        &m.home_abbr,
        &m.home_logo,
        &m.home_logo_bytes,
        home_fav,
        home_cx,
        crest_cache,
        actions,
        "h",
    );
    draw_team(
        ui,
        &m.away,
        &m.away_abbr,
        &m.away_logo,
        &m.away_logo_bytes,
        away_fav,
        away_cx,
        crest_cache,
        actions,
        "a",
    );

    // Footer : ligue (centre) + date pour les matchs terminés.
    let fy = card.bottom() - 14.0 * s;
    let league_fav = is_league_fav(favorite_leagues, &m.league_slug);
    let lname = if m.league.is_empty() {
        m.league_slug.as_str()
    } else {
        m.league.as_str()
    };
    let star_txt = if league_fav { "★ " } else { "☆ " };
    let league_fs = opt_size(cfg.league_font_size, 9.0);
    let date_fs = opt_size(cfg.date_font_size, 9.0);
    let today_fs = opt_size(cfg.today_font_size, 9.0);
    let star_f = FontId::proportional((league_fs - 1.0).max(6.0) * s);
    let name_f = FontId::proportional(league_fs * s);
    let sw = font_w(ui, star_txt, star_f.clone());
    let nw = font_w(ui, lname, name_f.clone());
    let has_logo = !m.league_logo.is_empty() && !m.league_logo_bytes.is_empty();
    let lw = sw + if has_logo { 15.0 * s } else { 0.0 } + nw;
    let date_str = if m.is_finished() {
        m.utc_secs
            .map(|u| format_short_date(local_time(u), today, cfg))
            .unwrap_or_default()
    } else {
        String::new()
    };
    let date_is_today = date_str.starts_with("Today")
        || date_str.starts_with("Tomorrow")
        || date_str.starts_with("Yesterday");
    let date_font_sz = if date_is_today { today_fs } else { date_fs };
    let date_w = if date_str.is_empty() {
        0.0
    } else {
        font_w(ui, &date_str, FontId::proportional(date_font_sz * s))
    };
    let left_area_w = card.width() - pad_x * 2.0 - date_w;
    let lx_center = card.left() + pad_x + left_area_w * 0.5;
    let lig_rect = Rect::from_center_size(Pos2::new(lx_center, fy), Vec2::new(lw, 16.0 * s));
    let r_lig = ui.interact(
        lig_rect,
        ui.id().with(("fb_dark_league", &m.league_slug, &m.id)),
        Sense::click(),
    );
    let mut lx = lig_rect.left();
    p.text(
        Pos2::new(lx, fy),
        Align2::LEFT_CENTER,
        star_txt,
        star_f,
        if league_fav { accent } else { dark_date },
    );
    lx += sw;
    if has_logo {
        if let Some(t) = crest_tex(ui.ctx(), crest_cache, &m.league_logo, &m.league_logo_bytes) {
            p.image(
                t.id(),
                Rect::from_center_size(Pos2::new(lx + 6.0 * s, fy), Vec2::splat(12.0 * s)),
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        lx += 15.0 * s;
    }
    p.text(
        Pos2::new(lx, fy),
        Align2::LEFT_CENTER,
        lname,
        name_f,
        opt_color(&cfg.league_color).unwrap_or(dark_date),
    );
    if !date_str.is_empty() {
        let date_col = if date_is_today {
            opt_color(&cfg.today_color).unwrap_or(dark_date)
        } else {
            opt_color(&cfg.date_color).unwrap_or(dark_date)
        };
        p.text(
            Pos2::new(card.right() - pad_x, fy),
            Align2::RIGHT_CENTER,
            date_str,
            FontId::proportional(date_font_sz * s),
            date_col,
        );
    }
    if r_lig.clicked() {
        actions.toggle_league = Some(m.league_slug.clone());
    }
    if r_lig.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn favorites_search_normalizes_accents_and_aliases() {
        assert_eq!(search_norm("Türkiye"), "turkiye");
        assert_eq!(search_norm("Segunda División"), "segunda division");
        assert_eq!(search_norm("  Paris Saint-Germain "), "paris saint-germain");
        assert!(fr_alias_match("England", "angleterre"));
        assert!(fr_alias_match("Türkiye", "turquie"));
        assert!(!fr_alias_match("Arsenal", "espagne"));
        assert!(CURATED_LEAGUES.iter().any(|(s, _)| *s == "eng.1"));
    }

    #[test]
    fn new_user_football_defaults_match_dotnet() {
        let cfg = FootballConfig::default();
        assert_eq!(
            cfg.leagues,
            vec!["eng.1", "esp.1", "ita.1", "ger.1", "fra.1", "tur.1"]
        );
        assert_eq!(cfg.refresh_minutes, 10);
        assert_eq!(cfg.max_matches, 8);
        assert!(cfg.show_crests);
        assert_eq!(cfg.finished_hours, 24);
        assert_eq!(cfg.finished_position, "top");
        assert_eq!(cfg.finished_text_color, "#808080");
        assert!(cfg.show_finished_header);
        assert!(cfg.show_finished_dates);
        assert_eq!(cfg.card_theme, "classic");
        assert_eq!(cfg.match_click_action, "details");
        assert!(cfg.show_live_on_discord);
        assert_eq!(cfg.card_scale, 1.0);
        assert_eq!(cfg.date_format, "daynumeric");
        // Nouvel utilisateur sans favoris : custom vide -> mêmes défauts.
        let empty = serde_json::json!({});
        let from_empty = config_from_custom(&empty, "Default", true, 10);
        assert_eq!(from_empty.date_format, "daynumeric");
        assert_eq!(from_empty.leagues, cfg.leagues);
        let (teams, leagues) = teams_from_custom(&empty);
        assert!(teams.is_empty() && leagues.is_empty());
    }
}