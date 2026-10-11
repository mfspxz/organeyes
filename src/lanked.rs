//! Lanked: the sovereign professional-network graph.
//!
//! A personal CRM as a deterministic graph, living alongside OrganEyes as a
//! plugin module. It does NOT reuse the org-mapping node/edge schema, the
//! closed 26-relation vocabulary, or the four layers — Lanked is its own
//! domain with its own schema:
//!
//! - Nodes: `person:<slug>` and `org:<slug>` (orgs are company|community|project).
//! - Edges: six Lanked-local relations (knows, worked_with, collaborates_with,
//!   intro_via, employs, member_of), each with declared strength 1-5, a source
//!   note, and a created date.
//! - Interaction log: dated records of real contact with a person.
//! - Tie strength: a DOCUMENTED deterministic formula (docs/lanked.md)
//!   combining declared strength with interaction recency/frequency. No ML,
//!   no hidden heuristics.
//! - Warm path: BFS shortest person-to-person path over
//!   knows/intro_via/worked_with (undirected), deterministic tie-break by id.
//!
//! Privacy: the store is a local JSON file. This module NEVER makes network
//! calls. Rendered HTML is fully self-contained (no CDN, no fetches) so the
//! graph works offline — sovereign means sovereign.

use anyhow::{bail, Context, Result};
use clap::Subcommand;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::fs;
use std::path::PathBuf;

// ---------------------------------------------------------------------------
// Dates: validated YYYY-MM-DD, day arithmetic for recency.
// ---------------------------------------------------------------------------

/// A validated calendar date. Serializes as `"YYYY-MM-DD"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    y: i32,
    m: u32,
    d: u32,
}

impl Date {
    /// Parse `YYYY-MM-DD`, rejecting malformed input and impossible dates
    /// (including Feb 29 on non-leap years). Hand-rolled: no chrono dep.
    pub fn parse(s: &str) -> Result<Date> {
        let b = s.as_bytes();
        if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
            bail!("bad date '{s}': expected YYYY-MM-DD");
        }
        let num = |lo: usize, hi: usize| -> Result<i32> {
            let mut v: i32 = 0;
            for i in lo..hi {
                if !b[i].is_ascii_digit() {
                    bail!("bad date '{s}': expected YYYY-MM-DD");
                }
                v = v * 10 + (b[i] - b'0') as i32;
            }
            Ok(v)
        };
        let y = num(0, 4)?;
        let m = num(5, 7)?;
        let d = num(8, 10)?;
        if !(1..=12).contains(&m) {
            bail!("bad date '{s}': month out of range");
        }
        let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
        let dim = match m {
            2 if leap => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };
        if d < 1 || d > dim {
            bail!("bad date '{s}': day out of range for month");
        }
        Ok(Date {
            y,
            m: m as u32,
            d: d as u32,
        })
    }

    /// Days since 1970-01-01 (Howard Hinnant's days_from_civil).
    pub fn days(self) -> i64 {
        let y = if self.m <= 2 {
            self.y as i64 - 1
        } else {
            self.y as i64
        };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let mp = (self.m as i64 + 9) % 12;
        let doy = (153 * mp + 2) / 5 + self.d as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146097 + doe - 719468
    }

    /// Inverse of [`Date::days`]: civil date from days since 1970-01-01.
    pub fn from_days(z: i64) -> Date {
        let z = z + 719468;
        let era = if z >= 0 { z } else { z - 146096 } / 146097;
        let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        Date {
            y: (if m <= 2 { y + 1 } else { y }) as i32,
            m: m as u32,
            d: d as u32,
        }
    }

    /// Today's date in UTC, std-only.
    pub fn today_utc() -> Result<Date> {
        use std::time::{SystemTime, UNIX_EPOCH};
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .context("system clock before epoch")?
            .as_secs();
        Ok(Date::from_days(secs as i64 / 86_400))
    }
}

impl std::fmt::Display for Date {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.y, self.m, self.d)
    }
}

impl Serialize for Date {
    fn serialize<S: Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for Date {
    fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<Date, D::Error> {
        let raw = String::deserialize(d)?;
        Date::parse(&raw).map_err(serde::de::Error::custom)
    }
}

// ---------------------------------------------------------------------------
// Identity: person:<slug> / org:<slug>, ASCII lowercase, immutable.
// ---------------------------------------------------------------------------

/// Validate a slug: 1-64 chars, ASCII lowercase alnum + `-`, no leading or
/// trailing dash.
pub fn validate_slug(slug: &str) -> Result<()> {
    if slug.is_empty() {
        bail!("slug must not be empty");
    }
    if slug.len() > 64 {
        bail!("slug '{slug}' too long (max 64 bytes)");
    }
    if !slug
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        bail!("slug '{slug}': only a-z, 0-9, '-' allowed");
    }
    if slug.starts_with('-') || slug.ends_with('-') {
        bail!("slug '{slug}': must not start or end with '-'");
    }
    Ok(())
}

/// Build a node id `<prefix>:<slug>`; total max 96 bytes (matches the
/// OrganEyes id convention without reusing its schema).
pub fn node_id(prefix: &str, slug: &str) -> Result<String> {
    validate_slug(slug)?;
    let id = format!("{prefix}:{slug}");
    if id.len() > 96 {
        bail!("node id '{id}' exceeds 96 bytes");
    }
    Ok(id)
}

/// Best-effort slug from a display name: lowercase, runs of non-alphanumeric
/// become a single `-`, non-ASCII dropped. Returns "" if nothing survives.
pub fn slugify(name: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = true; // trims leading separators
    for c in name.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
            prev_dash = false;
        } else if !prev_dash {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

// ---------------------------------------------------------------------------
// Domain model.
// ---------------------------------------------------------------------------

/// Org sub-kind. Lanked-local; unrelated to OrganEyes layers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OrgKind {
    Company,
    Community,
    Project,
}

impl OrgKind {
    pub fn parse(s: &str) -> Result<OrgKind> {
        match s.to_ascii_lowercase().as_str() {
            "company" => Ok(OrgKind::Company),
            "community" => Ok(OrgKind::Community),
            "project" => Ok(OrgKind::Project),
            other => bail!("bad org kind '{other}': company|community|project"),
        }
    }
}

/// The six Lanked-local relations. Closed for v1; deliberately separate from
/// the OrganEyes 26-relation vocabulary (different domain, different schema).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rel {
    Knows,
    WorkedWith,
    CollaboratesWith,
    IntroVia,
    Employs,
    MemberOf,
}

impl Rel {
    pub fn parse(s: &str) -> Result<Rel> {
        match s {
            "knows" => Ok(Rel::Knows),
            "worked_with" => Ok(Rel::WorkedWith),
            "collaborates_with" => Ok(Rel::CollaboratesWith),
            "intro_via" => Ok(Rel::IntroVia),
            "employs" => Ok(Rel::Employs),
            "member_of" => Ok(Rel::MemberOf),
            other => bail!(
                "bad relation '{other}': knows|worked_with|collaborates_with|intro_via|employs|member_of"
            ),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Rel::Knows => "knows",
            Rel::WorkedWith => "worked_with",
            Rel::CollaboratesWith => "collaborates_with",
            Rel::IntroVia => "intro_via",
            Rel::Employs => "employs",
            Rel::MemberOf => "member_of",
        }
    }

    /// Endpoint-kind contract (direction is significant):
    /// - knows / worked_with / collaborates_with / intro_via: person -> person
    /// - employs: org -> person
    /// - member_of: person -> org
    pub fn check_endpoints(self, from: &str, to: &str) -> Result<()> {
        let is_person = |id: &str| id.starts_with("person:");
        let is_org = |id: &str| id.starts_with("org:");
        let ok = match self {
            Rel::Knows | Rel::WorkedWith | Rel::CollaboratesWith | Rel::IntroVia => {
                is_person(from) && is_person(to)
            }
            Rel::Employs => is_org(from) && is_person(to),
            Rel::MemberOf => is_person(from) && is_org(to),
        };
        if !ok {
            bail!(
                "relation '{}' cannot connect '{from}' -> '{to}' (endpoint-kind contract violated)",
                self.as_str()
            );
        }
        Ok(())
    }
}

/// Interaction kinds for the contact log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InteractionKind {
    Call,
    Met,
    Message,
    Email,
    Intro,
}

impl InteractionKind {
    pub fn parse(s: &str) -> Result<InteractionKind> {
        match s {
            "call" => Ok(InteractionKind::Call),
            "met" => Ok(InteractionKind::Met),
            "message" => Ok(InteractionKind::Message),
            "email" => Ok(InteractionKind::Email),
            "intro" => Ok(InteractionKind::Intro),
            other => bail!("bad interaction kind '{other}': call|met|message|email|intro"),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            InteractionKind::Call => "call",
            InteractionKind::Met => "met",
            InteractionKind::Message => "message",
            InteractionKind::Email => "email",
            InteractionKind::Intro => "intro",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    /// "person" or "org"
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub org_kind: Option<OrgKind>,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LankedEdge {
    pub from: String,
    pub to: String,
    pub rel: Rel,
    /// Declared strength 1..=5 (the operator's own assessment).
    pub strength: u8,
    /// Source note: where this relationship came from (memory, intro, etc).
    #[serde(default)]
    pub note: String,
    /// Date the edge was first recorded. Immutable across upserts.
    pub created: Date,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Interaction {
    /// Must be a person:<slug> id.
    pub person_id: String,
    pub date: Date,
    pub kind: InteractionKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

/// The local store. BTreeMap keeps node order deterministic; edges and
/// interactions are kept in insertion order but canonicalized for digests.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct LankedDb {
    pub nodes: BTreeMap<String, Node>,
    #[serde(default)]
    pub edges: Vec<LankedEdge>,
    #[serde(default)]
    pub interactions: Vec<Interaction>,
}

pub fn load_db(path: &PathBuf) -> Result<LankedDb> {
    let text =
        fs::read_to_string(path).with_context(|| format!("reading lanked db {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("parsing lanked db {}", path.display()))
}

pub fn save_db(path: &PathBuf, db: &LankedDb) -> Result<()> {
    let text = serde_json::to_string_pretty(db)?;
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .with_context(|| format!("creating db dir {}", parent.display()))?;
        }
    }
    fs::write(path, text).with_context(|| format!("writing lanked db {}", path.display()))
}

// ---------------------------------------------------------------------------
// Mutations.
// ---------------------------------------------------------------------------

pub fn add_person(
    db: &mut LankedDb,
    slug: &str,
    name: &str,
    role: Option<String>,
    notes: Option<String>,
) -> Result<String> {
    let id = node_id("person", slug)?;
    if db.nodes.contains_key(&id) {
        bail!("node '{id}' already exists");
    }
    if name.trim().is_empty() {
        bail!("person name must not be empty");
    }
    db.nodes.insert(
        id.clone(),
        Node {
            id: id.clone(),
            kind: "person".to_string(),
            org_kind: None,
            label: name.trim().to_string(),
            role: role.map(|r| r.trim().to_string()).filter(|r| !r.is_empty()),
            notes: notes.map(|n| n.trim().to_string()).filter(|n| !n.is_empty()),
        },
    );
    Ok(id)
}

pub fn add_org(
    db: &mut LankedDb,
    slug: &str,
    name: &str,
    kind: OrgKind,
    notes: Option<String>,
) -> Result<String> {
    let id = node_id("org", slug)?;
    if db.nodes.contains_key(&id) {
        bail!("node '{id}' already exists");
    }
    if name.trim().is_empty() {
        bail!("org name must not be empty");
    }
    db.nodes.insert(
        id.clone(),
        Node {
            id: id.clone(),
            kind: "org".to_string(),
            org_kind: Some(kind),
            label: name.trim().to_string(),
            role: None,
            notes: notes.map(|n| n.trim().to_string()).filter(|n| !n.is_empty()),
        },
    );
    Ok(id)
}

/// Link two nodes. Upsert semantics: a second `link` on the same
/// (from, rel, to) triple updates strength/note and keeps the ORIGINAL
/// created date — one edge per triple, no duplicates.
pub fn link(
    db: &mut LankedDb,
    from: &str,
    to: &str,
    rel: Rel,
    strength: u8,
    note: &str,
    date: Date,
) -> Result<bool> {
    if !(1..=5).contains(&strength) {
        bail!("strength must be 1-5, got {strength}");
    }
    if db.nodes.get(from).is_none() {
        bail!("unknown node '{from}'");
    }
    if db.nodes.get(to).is_none() {
        bail!("unknown node '{to}'");
    }
    rel.check_endpoints(from, to)?;
    if let Some(e) = db
        .edges
        .iter_mut()
        .find(|e| e.from == from && e.to == to && e.rel == rel)
    {
        e.strength = strength;
        e.note = note.to_string();
        return Ok(false); // updated, not created
    }
    db.edges.push(LankedEdge {
        from: from.to_string(),
        to: to.to_string(),
        rel,
        strength,
        note: note.to_string(),
        created: date,
    });
    Ok(true)
}

pub fn log_interaction(
    db: &mut LankedDb,
    person_id: &str,
    date: Date,
    kind: InteractionKind,
    notes: Option<String>,
) -> Result<()> {
    match db.nodes.get(person_id) {
        Some(n) if n.kind == "person" => {}
        Some(_) => bail!("'{person_id}' is not a person node"),
        None => bail!("unknown node '{person_id}'"),
    }
    db.interactions.push(Interaction {
        person_id: person_id.to_string(),
        date,
        kind,
        notes: notes.map(|n| n.trim().to_string()).filter(|n| !n.is_empty()),
    });
    Ok(())
}

// ---------------------------------------------------------------------------
// Tie strength: the documented deterministic formula.
//
// effective_strength(edge, as_of) =
//     clamp(base + min(2.0, SUM boost_i), 0, 5), rounded to 2 decimals
// where
//     base    = edge.strength (declared 1..=5)
//     boost_i = for each interaction i with i.person_id == edge.from or
//               i.person_id == edge.to and i.date <= as_of:
//                 +0.50 if as_of - i.date <= 30 days
//                 +0.25 if as_of - i.date <= 90 days
//                 +0.10 if as_of - i.date <= 365 days
//                 +0.00 otherwise
//
// Rationale, stated plainly: declared strength is the operator's judgment;
// recent contact is evidence the tie is alive. Recency tiers are coarse on
// purpose — this is a personal-CRM heuristic, not a model. Interactions with
// either endpoint count because a warm tie is a property of the pair.
// Future-dated interactions (i.date > as_of) are ignored. The +2.0 cap keeps
// contact volume from overwhelming the declared assessment; the clamp keeps
// the 0-5 scale honest.
// ---------------------------------------------------------------------------

/// Effective tie strength of an edge as of a date. See formula above and
/// docs/lanked.md — the doc and this function must agree exactly.
pub fn effective_strength(db: &LankedDb, edge: &LankedEdge, as_of: &Date) -> f64 {
    let mut boost = 0.0f64;
    for ix in &db.interactions {
        if ix.person_id != edge.from && ix.person_id != edge.to {
            continue;
        }
        if ix.date > *as_of {
            continue;
        }
        let age = as_of.days() - ix.date.days();
        boost += if age <= 30 {
            0.50
        } else if age <= 90 {
            0.25
        } else if age <= 365 {
            0.10
        } else {
            0.0
        };
    }
    let total = (edge.strength as f64 + boost.min(2.0)).clamp(0.0, 5.0);
    (total * 100.0).round() / 100.0
}

/// Latest interaction for a person, if any.
pub fn last_interaction<'a>(db: &'a LankedDb, person_id: &str) -> Option<&'a Interaction> {
    db.interactions
        .iter()
        .filter(|ix| ix.person_id == person_id)
        .max_by_key(|ix| ix.date)
}

// ---------------------------------------------------------------------------
// Warm path: shortest person-to-person path (BFS, undirected) over
// knows / intro_via / worked_with. Deterministic: neighbors visited in
// sorted id order, so the returned path is stable for a given graph.
// ---------------------------------------------------------------------------

const WARM_RELS: [Rel; 3] = [Rel::Knows, Rel::IntroVia, Rel::WorkedWith];

/// Shortest warm-intro path between two people. Returns node ids from `from`
/// to `to`, or None if no path exists. Both endpoints must be person nodes;
/// traversal never leaves person nodes.
pub fn warm_path(db: &LankedDb, from: &str, to: &str) -> Result<Option<Vec<String>>> {
    for id in [from, to] {
        match db.nodes.get(id) {
            Some(n) if n.kind == "person" => {}
            Some(_) => bail!("'{id}' is not a person node"),
            None => bail!("unknown node '{id}'"),
        }
    }
    if from == to {
        return Ok(Some(vec![from.to_string()]));
    }
    // Undirected adjacency over warm rels, person nodes only.
    let mut adj: HashMap<&str, Vec<&str>> = HashMap::new();
    for e in &db.edges {
        if !WARM_RELS.contains(&e.rel) {
            continue;
        }
        let a_ok = db.nodes.get(e.from.as_str()).is_some_and(|n| n.kind == "person");
        let b_ok = db.nodes.get(e.to.as_str()).is_some_and(|n| n.kind == "person");
        if !a_ok || !b_ok {
            continue;
        }
        adj.entry(e.from.as_str()).or_default().push(e.to.as_str());
        adj.entry(e.to.as_str()).or_default().push(e.from.as_str());
    }
    for v in adj.values_mut() {
        v.sort_unstable();
        v.dedup();
    }
    // BFS.
    let mut prev: HashMap<String, String> = HashMap::new();
    let mut seen: HashSet<String> = HashSet::from([from.to_string()]);
    let mut q: VecDeque<String> = VecDeque::from([from.to_string()]);
    while let Some(cur) = q.pop_front() {
        if cur == to {
            let mut path = vec![to.to_string()];
            while let Some(p) = prev.get(path.last().unwrap().as_str()) {
                path.push(p.clone());
            }
            path.reverse();
            return Ok(Some(path));
        }
        if let Some(nbrs) = adj.get(cur.as_str()) {
            for n in nbrs {
                if seen.insert((*n).to_string()) {
                    prev.insert((*n).to_string(), cur.clone());
                    q.push_back((*n).to_string());
                }
            }
        }
    }
    Ok(None)
}

// ---------------------------------------------------------------------------
// Content digest (for the receipt envelope): canonical serialization of the
// whole db — nodes sorted by id, edges by (from, to, rel), interactions by
// (person_id, date, kind).
// ---------------------------------------------------------------------------

pub fn lanked_digest(db: &LankedDb) -> String {
    let mut out = String::from("lanked/1\n");
    for (id, n) in &db.nodes {
        out.push_str(&format!(
            "n|{id}|{}|{}|{}|{}\n",
            n.kind,
            n.org_kind
                .map(|k| format!("{k:?}"))
                .unwrap_or_default()
                .to_lowercase(),
            n.label,
            n.role.clone().unwrap_or_default(),
        ));
    }
    let mut edges: Vec<&LankedEdge> = db.edges.iter().collect();
    edges.sort_by(|a, b| {
        a.from
            .cmp(&b.from)
            .then(a.to.cmp(&b.to))
            .then(a.rel.cmp(&b.rel))
    });
    for e in edges {
        out.push_str(&format!(
            "e|{}|{}|{}|{}|{}|{}\n",
            e.from,
            e.to,
            e.rel.as_str(),
            e.strength,
            e.note,
            e.created
        ));
    }
    let mut ixs: Vec<&Interaction> = db.interactions.iter().collect();
    ixs.sort_by(|a, b| {
        a.person_id
            .cmp(&b.person_id)
            .then(a.date.cmp(&b.date))
            .then(a.kind.as_str().cmp(b.kind.as_str()))
    });
    for ix in ixs {
        out.push_str(&format!(
            "i|{}|{}|{}|{}\n",
            ix.person_id,
            ix.date,
            ix.kind.as_str(),
            ix.notes.clone().unwrap_or_default()
        ));
    }
    crate::digest::sha256_hex(&out)
}

/// Fixed-shape receipt envelope for a lanked render. Mirrors the board.rs
/// pattern: input digest, counts, timestamp, actor, code version. Unsigned
/// by design — no signature is claimed.
pub fn lanked_receipt(title: &str, actor: &str, db: &LankedDb) -> serde_json::Value {
    serde_json::json!({
        "envelope": "lanked-receipt/1",
        "title": title,
        "actor": actor,
        "timestamp": crate::digest::utc_now_iso().unwrap_or_default(),
        "code_version": crate::digest::CODE_VERSION,
        "input_graph_digest": lanked_digest(db),
        "node_count": db.nodes.len(),
        "edge_count": db.edges.len(),
        "interaction_count": db.interactions.len(),
    })
}

// ---------------------------------------------------------------------------
// Render: self-contained offline HTML (canvas force-directed layout, search,
// click-for-detail) + fixed-shape receipt envelope (<out>.receipt.json).
// No CDN, no external fetches, no network — sovereign means offline.
// ---------------------------------------------------------------------------

#[derive(Serialize)]
struct RenderTie {
    rel: String,
    other_id: String,
    other_label: String,
    strength: f64,
}

#[derive(Serialize)]
struct RenderIx {
    date: String,
    kind: String,
}

#[derive(Serialize)]
struct RenderNode {
    id: String,
    label: String,
    kind: String,
    org_kind: Option<String>,
    role: Option<String>,
    notes: Option<String>,
    orgs: Vec<String>,
    members: Vec<String>,
    ties: Vec<RenderTie>,
    last: Option<RenderIx>,
}

#[derive(Serialize)]
struct RenderEdge {
    from: String,
    to: String,
    rel: String,
    strength: f64,
    note: String,
}

fn esc_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Render the lanked db as a self-contained HTML page. `as_of` is the date
/// used for effective tie strengths shown in the view.
pub fn render_lanked(db: &LankedDb, title: &str, as_of: &Date) -> Result<String> {
    let label_of = |id: &str| {
        db.nodes
            .get(id)
            .map(|n| n.label.clone())
            .unwrap_or_else(|| id.to_string())
    };

    let mut rnodes: Vec<RenderNode> = vec![];
    let mut ids: Vec<&String> = db.nodes.keys().collect();
    ids.sort();
    for id in ids {
        let n = &db.nodes[id.as_str()];
        let mut orgs: Vec<String> = vec![];
        let mut members: Vec<String> = vec![];
        let mut ties: Vec<RenderTie> = vec![];
        for e in &db.edges {
            match e.rel {
                Rel::Employs if e.to == *id => {
                    orgs.push(format!("{} (employs)", label_of(&e.from)))
                }
                Rel::MemberOf if e.from == *id => {
                    orgs.push(format!("{} (member_of)", label_of(&e.to)))
                }
                Rel::Employs if e.from == *id => {
                    members.push(format!("{} (employs)", label_of(&e.to)))
                }
                Rel::MemberOf if e.to == *id => {
                    members.push(format!("{} (member_of)", label_of(&e.from)))
                }
                _ => {}
            }
            // person<->person ties (either direction)
            let other = if e.from == *id {
                Some(e.to.as_str())
            } else if e.to == *id {
                Some(e.from.as_str())
            } else {
                None
            };
            if let Some(o) = other {
                let o_is_person = db.nodes.get(o).is_some_and(|x| x.kind == "person");
                let self_is_person = n.kind == "person";
                if o_is_person && self_is_person && WARM_RELS.contains(&e.rel) {
                    ties.push(RenderTie {
                        rel: e.rel.as_str().to_string(),
                        other_id: o.to_string(),
                        other_label: label_of(o),
                        strength: effective_strength(db, e, as_of),
                    });
                }
            }
        }
        orgs.sort();
        members.sort();
        ties.sort_by(|a, b| {
            b.strength
                .partial_cmp(&a.strength)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.other_id.cmp(&b.other_id))
        });
        let last = last_interaction(db, id).map(|ix| RenderIx {
            date: ix.date.to_string(),
            kind: ix.kind.as_str().to_string(),
        });
        rnodes.push(RenderNode {
            id: id.clone(),
            label: n.label.clone(),
            kind: n.kind.clone(),
            org_kind: n.org_kind.map(|k| format!("{k:?}").to_lowercase()),
            role: n.role.clone(),
            notes: n.notes.clone(),
            orgs,
            members,
            ties,
            last,
        });
    }

    let mut redges: Vec<RenderEdge> = vec![];
    let mut edges: Vec<&LankedEdge> = db.edges.iter().collect();
    edges.sort_by(|a, b| {
        a.from
            .cmp(&b.from)
            .then(a.to.cmp(&b.to))
            .then(a.rel.cmp(&b.rel))
    });
    for e in edges {
        redges.push(RenderEdge {
            from: e.from.clone(),
            to: e.to.clone(),
            rel: e.rel.as_str().to_string(),
            strength: effective_strength(db, e, as_of),
            note: e.note.clone(),
        });
    }

    let payload = serde_json::json!({"nodes": rnodes, "edges": redges, "as_of": as_of.to_string()});
    // JSON is embedded in a <script> block: neutralize any literal "</".
    let data_js = serde_json::to_string(&payload)?.replace("</", "<\\/");

    let html = format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title_esc}</title>
<style>
body{{margin:0;background:#f4f1ea;font-family:sans-serif}}
.wrap{{padding:20px;max-width:1500px;margin:0 auto}}
h1{{margin:0 0 4px}}p.sub{{margin:0 0 12px;color:#555}}
.bar{{display:flex;gap:10px;align-items:center;margin:0 0 12px;flex-wrap:wrap}}
#q{{font-size:14px;padding:8px 12px;border:2px solid #333;border-radius:10px;width:280px}}
#matchinfo{{font-size:13px;color:#555}}
.stage{{position:relative}}
canvas{{background:#fffdf7;border:2px solid #333;border-radius:16px;max-width:100%;height:auto;cursor:grab}}
#panel{{position:absolute;top:12px;right:12px;width:320px;max-height:86%;overflow:auto;background:#fffdf7;
 border:2px solid #333;border-radius:14px;padding:14px 16px;display:none;font-size:13px;box-shadow:4px 4px 0 #3333}}
#panel h2{{margin:0 0 6px;font-size:17px}}
#panel .x{{float:right;cursor:pointer;font-weight:bold}}
#panel h3{{margin:10px 0 4px;font-size:12px;text-transform:uppercase;color:#666}}
#panel ul{{margin:4px 0;padding-left:18px}}
#panel li{{margin:2px 0}}
.legend{{margin:12px 0;font-size:12px;color:#444}}
.chip{{display:inline-block;width:22px;height:4px;vertical-align:middle;margin:0 4px 0 12px;border-radius:2px}}
code.dig{{font-size:11px;color:#555}}
</style>
</head>
<body>
<div class="wrap">
<h1>🔗 {title_esc}</h1>
<p class="sub">{nn} people/orgs · {ne} relationships · {ni} interactions · tie strengths as of {asof}.
Sovereign view: local file, no network, works offline. Drag nodes · click a node for its card · search to highlight.</p>
<div class="bar"><input id="q" type="text" placeholder="search people &amp; orgs…" autocomplete="off"><span id="matchinfo"></span></div>
<div class="stage"><canvas id="g"></canvas><div id="panel"></div></div>
<div class="legend" id="legend"></div>
<p class="sub"><code class="dig">lanked sha256: {digest}</code></p>
</div>
<script>
const DATA = {data_js};
const PALETTE = ["#5b8dd9","#d95b5b","#5bd98a","#d9a45b","#9a5bd9","#5bd9d0","#d95ba4","#8ad95b","#5b7bd9","#d97f5b"];
function relColor(rel){{let h=0xcbf29ce484222325n;for(const ch of rel){{h^=BigInt(ch.codePointAt(0));h=(h*0x100000001b3n)&0xFFFFFFFFFFFFFFFFn;}}return PALETTE[Number(h%BigInt(PALETTE.length))];}}
function esc(s){{return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;").replace(/>/g,"&gt;").replace(/"/g,"&quot;");}}
function trunc(s){{s=String(s);return s.length>26?s.slice(0,25)+"…":s;}}
const W=1400,H=900;
const cv=document.getElementById('g');cv.width=W;cv.height=H;
const ctx=cv.getContext('2d');
const byId={{}};DATA.nodes.forEach(n=>byId[n.id]=n);
const ids=DATA.nodes.map(n=>n.id).sort();
const pos={{}};
ids.forEach((id,i)=>{{const a=2*Math.PI*i/Math.max(ids.length,1);
  pos[id]={{x:W/2+Math.min(W,H)*0.36*Math.cos(a),y:H/2+Math.min(W,H)*0.36*Math.sin(a)}};}});
// Deterministic force layout: fixed iteration count, fixed constants.
for(let it=0;it<220;it++){{
  for(let i=0;i<ids.length;i++)for(let j=i+1;j<ids.length;j++){{
    const a=pos[ids[i]],b=pos[ids[j]];
    let dx=a.x-b.x,dy=a.y-b.y,d2=dx*dx+dy*dy;
    if(d2<1){{dx=1;dy=0;d2=1;}}
    const d=Math.sqrt(d2),f=5200/d2,ux=dx/d,uy=dy/d;
    a.x+=ux*f;a.y+=uy*f;b.x-=ux*f;b.y-=uy*f;
  }}
  for(const e of DATA.edges){{
    const a=pos[e.from],b=pos[e.to];if(!a||!b)continue;
    const dx=b.x-a.x,dy=b.y-a.y,d=Math.max(Math.hypot(dx,dy),1);
    const disp=0.02*(d-170),ux=dx/d,uy=dy/d;
    a.x+=ux*disp*0.5;a.y+=uy*disp*0.5;b.x-=ux*disp*0.5;b.y-=uy*disp*0.5;
  }}
  for(const id of ids){{const p=pos[id];
    p.x+=(W/2-p.x)*0.01;p.y+=(H/2-p.y)*0.01;
    p.x=Math.min(W-40,Math.max(40,p.x));p.y=Math.min(H-40,Math.max(40,p.y));}}
}}
let selected=null,dimmed=new Set(),dragNode=null,dragMoved=false;
function orgFill(n){{return {{company:"#5bd98a",community:"#d9a45b",project:"#9a5bd9"}}[n.org_kind]||"#888";}}
function draw(){{
  ctx.clearRect(0,0,W,H);
  const dim=id=>dimmed.has(id)?0.08:1;
  for(const e of DATA.edges){{
    const a=pos[e.from],b=pos[e.to];if(!a||!b)continue;
    ctx.globalAlpha=Math.min(dim(e.from),dim(e.to));
    ctx.strokeStyle=relColor(e.rel);ctx.lineWidth=0.8+e.strength;
    ctx.beginPath();ctx.moveTo(a.x,a.y);ctx.lineTo(b.x,b.y);ctx.stroke();
  }}
  ctx.globalAlpha=1;
  for(const id of ids){{
    const p=pos[id],n=byId[id];
    ctx.globalAlpha=dim(id);
    ctx.beginPath();ctx.arc(p.x,p.y,n.kind==="person"?13:16,0,7);
    ctx.fillStyle=n.kind==="person"?"#5b8dd9":orgFill(n);
    ctx.fill();ctx.lineWidth=id===selected?3:1.5;
    ctx.strokeStyle=id===selected?"#111":"#fff";ctx.stroke();
    ctx.fillStyle="#222";ctx.font="12px sans-serif";ctx.textAlign="center";
    ctx.fillText(trunc(n.label),p.x,p.y+32);
  }}
  ctx.globalAlpha=1;
}}
function showPanel(id){{
  const n=byId[id],panel=document.getElementById('panel');
  if(!n){{panel.style.display="none";return;}}
  let h='<span class="x" id="px">✕</span><h2>'+esc(n.label)+'</h2>';
  h+='<div>'+esc(n.kind)+(n.org_kind?' · '+esc(n.org_kind):'')+'</div>';
  if(n.role)h+='<div><b>'+esc(n.role)+'</b></div>';
  if(n.orgs.length){{h+='<h3>orgs</h3><ul>'+n.orgs.map(o=>'<li>'+esc(o)+'</li>').join('')+'</ul>';}}
  if(n.members.length){{h+='<h3>people</h3><ul>'+n.members.map(o=>'<li>'+esc(o)+'</li>').join('')+'</ul>';}}
  if(n.ties.length){{h+='<h3>ties (strength 0–5)</h3><ul>'+
    n.ties.map(t=>'<li>'+esc(t.rel)+' → '+esc(t.other_label)+' <b>'+t.strength.toFixed(2)+'</b></li>').join('')+'</ul>';}}
  if(n.last)h+='<h3>last interaction</h3><div>'+esc(n.last.kind)+' · '+esc(n.last.date)+'</div>';
  if(n.notes)h+='<h3>notes</h3><div>'+esc(n.notes)+'</div>';
  panel.innerHTML=h;panel.style.display="block";
  document.getElementById('px').onclick=()=>{{panel.style.display="none";selected=null;draw();}};
}}
function canvasPos(ev){{const r=cv.getBoundingClientRect();
  return {{x:(ev.clientX-r.left)*W/r.width,y:(ev.clientY-r.top)*H/r.height}};}}
function hit(p){{for(const id of ids){{const q=pos[id];
  if(Math.hypot(q.x-p.x,q.y-p.y)<18)return id;}}return null;}}
cv.addEventListener('mousedown',ev=>{{const p=canvasPos(ev),id=hit(p);
  if(id){{dragNode=id;dragMoved=false;cv.style.cursor='grabbing';}}}});
cv.addEventListener('mousemove',ev=>{{if(!dragNode)return;
  const p=canvasPos(ev),q=pos[dragNode];
  if(Math.hypot(q.x-p.x,q.y-p.y)>2)dragMoved=true;
  q.x=Math.min(W-40,Math.max(40,p.x));q.y=Math.min(H-40,Math.max(40,p.y));draw();}});
window.addEventListener('mouseup',()=>{{
  if(dragNode&&!dragMoved){{selected=dragNode;showPanel(dragNode);draw();}}
  dragNode=null;cv.style.cursor='grab';}});
document.getElementById('q').addEventListener('input',ev=>{{
  const q=ev.target.value.trim().toLowerCase(),mi=document.getElementById('matchinfo');
  dimmed.clear();
  if(q){{let m=0;for(const id of ids){{const n=byId[id];
    if(n.label.toLowerCase().includes(q)||id.includes(q))m++;else dimmed.add(id);}}
    mi.textContent=m+" match"+(m===1?"":"es");
  }}else mi.textContent="";
  draw();
}});
// legend
const rels=[...new Set(DATA.edges.map(e=>e.rel))].sort();
document.getElementById('legend').innerHTML='routes (thickness ∝ tie strength): '+
  rels.map(r=>'<span class="chip" style="background:'+relColor(r)+'"></span>'+esc(r)).join('');
draw();
</script>
</body>
</html>"##,
        title_esc = esc_html(title),
        nn = db.nodes.len(),
        ne = db.edges.len(),
        ni = db.interactions.len(),
        asof = as_of,
        digest = lanked_digest(db),
        data_js = data_js,
    );
    Ok(html)
}

// ---------------------------------------------------------------------------
// CLI.
// ---------------------------------------------------------------------------

#[derive(Subcommand)]
pub enum LankedCmd {
    /// Create an empty lanked db file.
    Init {
        #[arg(long)]
        db: PathBuf,
    },
    /// Add a person node.
    AddPerson {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        slug: String,
        #[arg(long)]
        name: String,
        #[arg(long)]
        role: Option<String>,
        #[arg(long)]
        notes: Option<String>,
    },
    /// Add an org node (kind: company|community|project).
    AddOrg {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        slug: String,
        #[arg(long)]
        name: String,
        #[arg(long)]
        kind: String,
        #[arg(long)]
        notes: Option<String>,
    },
    /// Link two nodes (upsert on the (from, rel, to) triple).
    Link {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        from: String,
        #[arg(long)]
        to: String,
        #[arg(long)]
        rel: String,
        /// Declared strength 1-5.
        #[arg(long)]
        strength: u8,
        #[arg(long, default_value = "")]
        note: String,
        /// Date first recorded (YYYY-MM-DD).
        #[arg(long)]
        date: String,
    },
    /// Append an interaction to the contact log.
    LogInteraction {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        person: String,
        #[arg(long)]
        date: String,
        /// call|met|message|email|intro
        #[arg(long)]
        kind: String,
        #[arg(long)]
        notes: Option<String>,
    },
    /// Seed person nodes from ~/memory/people/INDEX.md + person pages.
    /// Best-effort: unparseable lines/pages are skipped with a warning
    /// count; the import never fails because of one bad entry.
    ImportPeople {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        index: Option<String>,
    },
    /// Warm-intro path between two people (BFS over
    /// knows/intro_via/worked_with).
    Path {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        from: String,
        #[arg(long)]
        to: String,
    },
    /// Render the sovereign offline HTML view + <out>.receipt.json.
    Render {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value = "Lanked")]
        title: String,
        #[arg(long, default_value = "operator")]
        actor: String,
    },
}

fn expand_tilde(p: &str) -> PathBuf {
    if let Some(rest) = p.strip_prefix("~/") {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(rest);
        }
    }
    PathBuf::from(p)
}

fn default_people_index() -> PathBuf {
    match std::env::var("HOME") {
        Ok(h) => PathBuf::from(h).join("memory/people/INDEX.md"),
        Err(_) => PathBuf::from("memory/people/INDEX.md"),
    }
}

/// Parse one `key: value` line out of a page's YAML frontmatter block.
fn frontmatter_field(text: &str, key: &str) -> Option<String> {
    let mut in_fm = false;
    let mut seen_open = false;
    for line in text.lines() {
        let t = line.trim();
        if t == "---" {
            if !seen_open {
                seen_open = true;
                in_fm = true;
                continue;
            }
            break;
        }
        if in_fm {
            let prefix = format!("{key}:");
            if let Some(v) = t.strip_prefix(&prefix) {
                return Some(v.trim().to_string());
            }
        }
    }
    None
}

fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let kept: String = s.chars().take(max - 1).collect();
        format!("{kept}…")
    }
}

/// Seed person nodes from the people index. Returns (added, already_present,
/// warnings). Best-effort by design: one bad line or page never fails the run.
pub fn import_people(db: &mut LankedDb, index_path: &PathBuf) -> Result<(usize, usize, usize)> {
    let text = fs::read_to_string(index_path)
        .with_context(|| format!("reading people index {}", index_path.display()))?;
    let mut added = 0usize;
    let mut present = 0usize;
    let mut warnings = 0usize;
    for line in text.lines() {
        let line = line.trim();
        if !line.starts_with("- **") {
            continue;
        }
        let rest = &line[4..];
        let Some(end) = rest.find("**") else {
            warnings += 1;
            continue;
        };
        let name = rest[..end].trim();
        let after = &rest[end + 2..];
        let (Some(s), Some(e)) = (after.find('`'), after.rfind('`')) else {
            warnings += 1;
            continue;
        };
        if s >= e || name.is_empty() {
            warnings += 1;
            continue;
        }
        let page_path = expand_tilde(&after[s + 1..e]);
        let slug = slugify(name);
        if slug.is_empty() {
            warnings += 1;
            continue;
        }
        let id = match node_id("person", &slug) {
            Ok(id) => id,
            Err(_) => {
                warnings += 1;
                continue;
            }
        };
        if db.nodes.contains_key(&id) {
            present += 1;
            continue;
        }
        let (label, role, notes) = match fs::read_to_string(&page_path) {
            Ok(page) => {
                let label = frontmatter_field(&page, "display_name")
                    .filter(|v| !v.is_empty())
                    .unwrap_or_else(|| name.to_string());
                let role = frontmatter_field(&page, "role").filter(|v| !v.is_empty());
                let notes = frontmatter_field(&page, "summary")
                    .filter(|v| !v.is_empty())
                    .map(|v| truncate_chars(&v, 400));
                (label, role, notes)
            }
            Err(_) => {
                warnings += 1;
                (name.to_string(), None, None)
            }
        };
        match add_person(db, &slug, &label, role, notes) {
            Ok(_) => added += 1,
            Err(_) => warnings += 1,
        }
    }
    Ok((added, present, warnings))
}

pub fn run(cmd: LankedCmd) -> Result<()> {
    match cmd {
        LankedCmd::Init { db } => {
            if db.exists() {
                bail!("db {} already exists; refusing to overwrite", db.display());
            }
            save_db(&db, &LankedDb::default())?;
            println!("lanked db initialized: {}", db.display());
        }

        LankedCmd::AddPerson {
            db,
            slug,
            name,
            role,
            notes,
        } => {
            let mut dbv = load_db(&db)?;
            let id = add_person(&mut dbv, &slug, &name, role, notes)?;
            save_db(&db, &dbv)?;
            println!("added {id}");
        }

        LankedCmd::AddOrg {
            db,
            slug,
            name,
            kind,
            notes,
        } => {
            let mut dbv = load_db(&db)?;
            let k = OrgKind::parse(&kind)?;
            let id = add_org(&mut dbv, &slug, &name, k, notes)?;
            save_db(&db, &dbv)?;
            println!("added {id} ({})", format!("{k:?}").to_lowercase());
        }

        LankedCmd::Link {
            db,
            from,
            to,
            rel,
            strength,
            note,
            date,
        } => {
            let mut dbv = load_db(&db)?;
            let r = Rel::parse(&rel)?;
            let d = Date::parse(&date)?;
            let created = link(&mut dbv, &from, &to, r, strength, &note, d)?;
            save_db(&db, &dbv)?;
            println!(
                "{} {from} -[{}]-> {to} (strength {strength})",
                if created { "linked" } else { "updated" },
                r.as_str()
            );
        }

        LankedCmd::LogInteraction {
            db,
            person,
            date,
            kind,
            notes,
        } => {
            let mut dbv = load_db(&db)?;
            let d = Date::parse(&date)?;
            let k = InteractionKind::parse(&kind)?;
            log_interaction(&mut dbv, &person, d, k, notes)?;
            save_db(&db, &dbv)?;
            println!("logged {} {} {person}", k.as_str(), d);
        }

        LankedCmd::ImportPeople { db, index } => {
            let mut dbv = load_db(&db)?;
            let idx = index
                .map(|s| expand_tilde(&s))
                .unwrap_or_else(default_people_index);
            let (added, present, warnings) = import_people(&mut dbv, &idx)?;
            save_db(&db, &dbv)?;
            println!("imported {added} people ({present} already present, {warnings} warnings)");
        }

        LankedCmd::Path { db, from, to } => {
            let dbv = load_db(&db)?;
            match warm_path(&dbv, &from, &to)? {
                Some(path) => {
                    let names: Vec<String> = path
                        .iter()
                        .map(|id| {
                            dbv.nodes
                                .get(id.as_str())
                                .map(|n| n.label.clone())
                                .unwrap_or_else(|| id.clone())
                        })
                        .collect();
                    // annotate each hop with its relation
                    let mut hops: Vec<String> = vec![names[0].clone()];
                    for w in path.windows(2) {
                        let rel = dbv
                            .edges
                            .iter()
                            .find(|e| {
                                WARM_RELS.contains(&e.rel)
                                    && ((e.from == w[0] && e.to == w[1])
                                        || (e.from == w[1] && e.to == w[0]))
                            })
                            .map(|e| e.rel.as_str())
                            .unwrap_or("?");
                        hops.push(format!("-[{rel}]-> {}", names[hops.len()]));
                    }
                    println!("warm path ({} hops): {}", path.len() - 1, hops.join(" "));
                }
                None => println!("no warm path from {from} to {to}"),
            }
        }

        LankedCmd::Render { db, out, title, actor } => {
            let dbv = load_db(&db)?;
            let as_of = Date::today_utc()?;
            let html = render_lanked(&dbv, &title, &as_of)?;
            fs::write(&out, html).with_context(|| format!("writing {}", out.display()))?;
            let receipt = lanked_receipt(&title, &actor, &dbv);
            let receipt_path = format!("{}.receipt.json", out.display());
            fs::write(&receipt_path, serde_json::to_string_pretty(&receipt)?)
                .with_context(|| format!("writing receipt {receipt_path}"))?;
            println!(
                "lanked written: {} ({} nodes, {} edges, {} interactions) + receipt {}",
                out.display(),
                dbv.nodes.len(),
                dbv.edges.len(),
                dbv.interactions.len(),
                receipt_path
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write as _;

    fn d(y: i32, m: u32, dd: u32) -> Date {
        Date { y, m, d: dd }
    }

    fn days_ago(as_of: &Date, n: i64) -> Date {
        Date::from_days(as_of.days() - n)
    }

    fn person(db: &mut LankedDb, slug: &str, name: &str) -> String {
        add_person(db, slug, name, None, None).unwrap()
    }

    fn knows(db: &mut LankedDb, a: &str, b: &str) {
        link(
            db,
            a,
            b,
            Rel::Knows,
            3,
            "test",
            d(2026, 10, 1),
        )
        .unwrap();
    }

    #[test]
    fn slug_rules() {
        assert!(validate_slug("mark-badgerow").is_ok());
        assert!(validate_slug("a").is_ok());
        assert!(validate_slug("abc-123").is_ok());
        assert!(validate_slug("").is_err());
        assert!(validate_slug("Mark").is_err()); // uppercase
        assert!(validate_slug("mark badgerow").is_err()); // space
        assert!(validate_slug("mark_badgerow").is_err()); // underscore
        assert!(validate_slug("-mark").is_err()); // leading dash
        assert!(validate_slug("mark-").is_err()); // trailing dash
        assert!(validate_slug("märk").is_err()); // non-ascii
        assert!(validate_slug(&"a".repeat(64)).is_ok());
        assert!(validate_slug(&"a".repeat(65)).is_err());
        // id cap: prefix + colon + slug <= 96 bytes
        assert!(node_id("person", &"a".repeat(64)).is_ok());
        assert!(node_id("person", &"a".repeat(90)).is_err());
    }

    #[test]
    fn slugify_shapes_names() {
        assert_eq!(slugify("Mark Badgerow"), "mark-badgerow");
        assert_eq!(slugify("Evac 001 – Charlie Kilo (\"Charlie Kilo\")"), "evac-001-charlie-kilo-charlie-kilo");
        assert_eq!(slugify("  Jes  "), "jes");
        assert_eq!(slugify("---"), "");
        assert_eq!(slugify("ThreeJay"), "threejay");
    }

    #[test]
    fn date_parse_validates_calendar() {
        assert!(Date::parse("2026-10-10").is_ok());
        assert!(Date::parse("2024-02-29").is_ok()); // leap year
        assert!(Date::parse("2026-02-29").is_err()); // not a leap year
        assert!(Date::parse("2026-13-01").is_err());
        assert!(Date::parse("2026-00-10").is_err());
        assert!(Date::parse("2026-04-31").is_err());
        assert!(Date::parse("10/10/2026").is_err());
        assert!(Date::parse("2026-1-1").is_err());
        assert!(Date::parse("").is_err());
        // round-trip through days arithmetic
        let dt = Date::parse("2026-10-10").unwrap();
        assert_eq!(Date::from_days(dt.days()), dt);
    }

    #[test]
    fn rel_parse_rejects_foreign_vocab() {
        // the OrganEyes 26-relation vocabulary must not leak into Lanked
        assert!(Rel::parse("owns").is_err());
        assert!(Rel::parse("competes_with").is_err());
        assert_eq!(Rel::parse("knows").unwrap(), Rel::Knows);
        assert_eq!(Rel::parse("intro_via").unwrap(), Rel::IntroVia);
        assert!(Rel::parse("KNOWS").is_err()); // case-sensitive
    }

    #[test]
    fn link_endpoint_contracts() {
        let mut db = LankedDb::default();
        let a = person(&mut db, "a", "A");
        let b = person(&mut db, "b", "B");
        let o = add_org(&mut db, "acme", "Acme", OrgKind::Company, None).unwrap();
        // person<->person rels
        assert!(link(&mut db, &a, &b, Rel::Knows, 3, "", d(2026, 1, 1)).is_ok());
        assert!(link(&mut db, &a, &o, Rel::Knows, 3, "", d(2026, 1, 1)).is_err());
        // employs: org -> person only
        assert!(link(&mut db, &o, &a, Rel::Employs, 4, "", d(2026, 1, 1)).is_ok());
        assert!(link(&mut db, &a, &o, Rel::Employs, 4, "", d(2026, 1, 1)).is_err());
        // member_of: person -> org only
        assert!(link(&mut db, &a, &o, Rel::MemberOf, 2, "", d(2026, 1, 1)).is_ok());
        assert!(link(&mut db, &o, &a, Rel::MemberOf, 2, "", d(2026, 1, 1)).is_err());
        // strength bounds
        assert!(link(&mut db, &a, &b, Rel::WorkedWith, 0, "", d(2026, 1, 1)).is_err());
        assert!(link(&mut db, &a, &b, Rel::WorkedWith, 6, "", d(2026, 1, 1)).is_err());
        // unknown endpoints
        assert!(link(&mut db, "person:ghost", &b, Rel::Knows, 3, "", d(2026, 1, 1)).is_err());
    }

    #[test]
    fn link_upsert_keeps_original_created_date() {
        let mut db = LankedDb::default();
        let a = person(&mut db, "a", "A");
        let b = person(&mut db, "b", "B");
        assert!(link(&mut db, &a, &b, Rel::Knows, 2, "first", d(2026, 1, 1)).unwrap());
        assert!(!link(&mut db, &a, &b, Rel::Knows, 5, "second", d(2026, 6, 1)).unwrap());
        assert_eq!(db.edges.len(), 1); // no duplicate edge
        let e = &db.edges[0];
        assert_eq!(e.strength, 5);
        assert_eq!(e.note, "second");
        assert_eq!(e.created, d(2026, 1, 1)); // original kept
    }

    #[test]
    fn tie_strength_formula_exact() {
        let as_of = d(2026, 10, 10);
        let mut db = LankedDb::default();
        let a = person(&mut db, "a", "A");
        let b = person(&mut db, "b", "B");
        link(&mut db, &a, &b, Rel::Knows, 3, "", d(2026, 1, 1)).unwrap();
        let edge = db.edges[0].clone();

        // no interactions -> declared strength exactly
        assert_eq!(effective_strength(&db, &edge, &as_of), 3.0);

        // recency tiers
        log_interaction(&mut db, &a, days_ago(&as_of, 10), InteractionKind::Call, None).unwrap();
        assert_eq!(effective_strength(&db, &edge, &as_of), 3.5);
        log_interaction(&mut db, &b, days_ago(&as_of, 40), InteractionKind::Met, None).unwrap();
        assert_eq!(effective_strength(&db, &edge, &as_of), 3.75);
        log_interaction(&mut db, &a, days_ago(&as_of, 200), InteractionKind::Email, None).unwrap();
        assert_eq!(effective_strength(&db, &edge, &as_of), 3.85);
        log_interaction(&mut db, &b, days_ago(&as_of, 400), InteractionKind::Message, None).unwrap();
        assert_eq!(effective_strength(&db, &edge, &as_of), 3.85); // >365d: nothing

        // tier boundaries are inclusive
        let mut db2 = LankedDb::default();
        let a2 = person(&mut db2, "a", "A");
        let b2 = person(&mut db2, "b", "B");
        link(&mut db2, &a2, &b2, Rel::Knows, 2, "", d(2026, 1, 1)).unwrap();
        let e2 = db2.edges[0].clone();
        log_interaction(&mut db2, &a2, days_ago(&as_of, 30), InteractionKind::Call, None).unwrap();
        assert_eq!(effective_strength(&db2, &e2, &as_of), 2.5);
        log_interaction(&mut db2, &a2, days_ago(&as_of, 31), InteractionKind::Call, None).unwrap();
        assert_eq!(effective_strength(&db2, &e2, &as_of), 2.75);
        log_interaction(&mut db2, &a2, days_ago(&as_of, 90), InteractionKind::Call, None).unwrap();
        assert_eq!(effective_strength(&db2, &e2, &as_of), 3.0);
        log_interaction(&mut db2, &a2, days_ago(&as_of, 91), InteractionKind::Call, None).unwrap();
        assert_eq!(effective_strength(&db2, &e2, &as_of), 3.1);
        log_interaction(&mut db2, &a2, days_ago(&as_of, 365), InteractionKind::Call, None).unwrap();
        assert_eq!(effective_strength(&db2, &e2, &as_of), 3.2);
        log_interaction(&mut db2, &a2, days_ago(&as_of, 366), InteractionKind::Call, None).unwrap();
        assert_eq!(effective_strength(&db2, &e2, &as_of), 3.2); // nothing added

        // boost cap: +2.0 max, then clamp to 5.0
        let mut db3 = LankedDb::default();
        let a3 = person(&mut db3, "a", "A");
        let b3 = person(&mut db3, "b", "B");
        link(&mut db3, &a3, &b3, Rel::Knows, 4, "", d(2026, 1, 1)).unwrap();
        let e3 = db3.edges[0].clone();
        for i in 0..6 {
            log_interaction(
                &mut db3,
                &a3,
                days_ago(&as_of, i),
                InteractionKind::Call,
                None,
            )
            .unwrap();
        }
        // 6 * 0.5 = 3.0 boost, capped at 2.0 -> 6.0, clamped to 5.0
        assert_eq!(effective_strength(&db3, &e3, &as_of), 5.0);

        // future-dated interactions are ignored
        let mut db4 = LankedDb::default();
        let a4 = person(&mut db4, "a", "A");
        let b4 = person(&mut db4, "b", "B");
        link(&mut db4, &a4, &b4, Rel::Knows, 3, "", d(2026, 1, 1)).unwrap();
        let e4 = db4.edges[0].clone();
        log_interaction(&mut db4, &a4, days_ago(&as_of, -5), InteractionKind::Call, None).unwrap();
        assert_eq!(effective_strength(&db4, &e4, &as_of), 3.0);

        // interactions with an unrelated person do not count
        let u = person(&mut db4, "u", "U");
        log_interaction(&mut db4, &u, days_ago(&as_of, 1), InteractionKind::Call, None).unwrap();
        assert_eq!(effective_strength(&db4, &e4, &as_of), 3.0);
    }

    #[test]
    fn warm_path_bfs_correct_and_deterministic() {
        let mut db = LankedDb::default();
        let a = person(&mut db, "a", "A");
        let b = person(&mut db, "b", "B");
        let c = person(&mut db, "c", "C");
        let dd = person(&mut db, "d", "D");
        let iso = person(&mut db, "iso", "Iso");
        // diamond: a-b-c and a-d-c; deterministic tie-break picks person:b
        // (lexicographically smaller) as the second hop.
        knows(&mut db, &a, &b);
        knows(&mut db, &b, &c);
        knows(&mut db, &a, &dd);
        knows(&mut db, &dd, &c);
        let p = warm_path(&db, &a, &c).unwrap().unwrap();
        assert_eq!(p, vec![a.clone(), b.clone(), c.clone()]);

        // intro_via and worked_with also traverse; collaborates_with does not.
        let mut db2 = LankedDb::default();
        let x = person(&mut db2, "x", "X");
        let y = person(&mut db2, "y", "Y");
        let z = person(&mut db2, "z", "Z");
        link(&mut db2, &x, &y, Rel::IntroVia, 3, "", d(2026, 1, 1)).unwrap();
        link(&mut db2, &y, &z, Rel::WorkedWith, 3, "", d(2026, 1, 1)).unwrap();
        let p2 = warm_path(&db2, &x, &z).unwrap().unwrap();
        assert_eq!(p2, vec![x.clone(), y.clone(), z.clone()]);

        let mut db3 = LankedDb::default();
        let m = person(&mut db3, "m", "M");
        let n = person(&mut db3, "n", "N");
        link(&mut db3, &m, &n, Rel::CollaboratesWith, 3, "", d(2026, 1, 1)).unwrap();
        assert!(warm_path(&db3, &m, &n).unwrap().is_none());

        // isolated node: no path
        assert!(warm_path(&db, &a, &iso).unwrap().is_none());
        // self path
        assert_eq!(warm_path(&db, &a, &a).unwrap().unwrap(), vec![a.clone()]);
        // unknown / non-person endpoints rejected
        assert!(warm_path(&db, "person:ghost", &a).is_err());
        let mut db4 = LankedDb::default();
        let p1 = person(&mut db4, "p1", "P1");
        let o1 = add_org(&mut db4, "o1", "O1", OrgKind::Company, None).unwrap();
        assert!(warm_path(&db4, &p1, &o1).is_err());
    }

    #[test]
    fn warm_path_stable_across_insertion_orders() {
        // Same logical graph, edges inserted in different orders ->
        // identical path (determinism, not insertion-order luck).
        fn build(order: &[usize]) -> Vec<String> {
            let mut db = LankedDb::default();
            let a = person(&mut db, "anna", "Anna");
            let b = person(&mut db, "ben", "Ben");
            let c = person(&mut db, "cara", "Cara");
            let dd = person(&mut db, "dan", "Dan");
            let pairs = [(&a, &b), (&b, &c), (&a, &dd), (&dd, &c)];
            for i in order {
                knows(&mut db, pairs[*i].0, pairs[*i].1);
            }
            warm_path(&db, &a, &c).unwrap().unwrap()
        }
        let p1 = build(&[0, 1, 2, 3]);
        let p2 = build(&[3, 2, 1, 0]);
        let p3 = build(&[2, 0, 3, 1]);
        assert_eq!(p1, p2);
        assert_eq!(p2, p3);
        assert_eq!(p1[1], "person:ben"); // tie-break by id
    }

    #[test]
    fn interaction_log_append_and_last() {
        let mut db = LankedDb::default();
        let a = person(&mut db, "a", "A");
        assert!(last_interaction(&db, &a).is_none());
        log_interaction(&mut db, &a, d(2026, 9, 1), InteractionKind::Email, None).unwrap();
        log_interaction(
            &mut db,
            &a,
            d(2026, 10, 5),
            InteractionKind::Call,
            Some("great chat".to_string()),
        )
        .unwrap();
        assert_eq!(db.interactions.len(), 2);
        let last = last_interaction(&db, &a).unwrap();
        assert_eq!(last.date, d(2026, 10, 5));
        assert_eq!(last.kind, InteractionKind::Call);
        // org nodes cannot take interactions
        let o = add_org(&mut db, "o", "O", OrgKind::Company, None).unwrap();
        assert!(log_interaction(&mut db, &o, d(2026, 10, 5), InteractionKind::Call, None).is_err());
        assert!(log_interaction(&mut db, "person:ghost", d(2026, 10, 5), InteractionKind::Call, None)
            .is_err());
    }

    #[test]
    fn import_people_best_effort() {
        let dir = std::env::temp_dir().join("lanked-import-1");
        let _ = std::fs::create_dir_all(&dir);
        // person page with frontmatter
        let page = dir.join("ada.md");
        let mut f = std::fs::File::create(&page).unwrap();
        writeln!(f, "---").unwrap();
        writeln!(f, "display_name: Ada Lovelace").unwrap();
        writeln!(f, "role: Founder").unwrap();
        writeln!(f, "summary: Built the first programs. Knows everyone.").unwrap();
        writeln!(f, "---").unwrap();
        writeln!(f, "# Ada").unwrap();
        // index: one good line, one bad line, one missing page
        let idx = dir.join("INDEX.md");
        let mut f = std::fs::File::create(&idx).unwrap();
        writeln!(f, "# People Index").unwrap();
        writeln!(
            f,
            "- **Ada Lovelace** — `{}` — first programmer.",
            page.display()
        )
        .unwrap();
        writeln!(f, "- **Broken Line Without End").unwrap();
        writeln!(
            f,
            "- **Ghost Person** — `{}/nope.md` — missing page.",
            dir.display()
        )
        .unwrap();
        let mut db = LankedDb::default();
        let (added, present, warnings) = import_people(&mut db, &idx).unwrap();
        assert_eq!(added, 2); // ada + ghost (page missing still creates node)
        assert_eq!(present, 0);
        assert_eq!(warnings, 2); // broken line + missing page
        let ada = &db.nodes["person:ada-lovelace"];
        assert_eq!(ada.label, "Ada Lovelace");
        assert_eq!(ada.role.as_deref(), Some("Founder"));
        assert!(ada.notes.as_deref().unwrap().contains("first programs"));
        // second import: everything already present
        let (a2, p2, w2) = import_people(&mut db, &idx).unwrap();
        assert_eq!((a2, p2, w2), (0, 2, 1)); // broken line still warns
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn digest_is_canonical_across_insertion_order() {
        let mut db1 = LankedDb::default();
        let a1 = person(&mut db1, "a", "A");
        let b1 = person(&mut db1, "b", "B");
        knows(&mut db1, &a1, &b1);
        log_interaction(&mut db1, &a1, d(2026, 10, 1), InteractionKind::Call, None).unwrap();

        let mut db2 = LankedDb::default();
        let b2 = person(&mut db2, "b", "B");
        let a2 = person(&mut db2, "a", "A");
        knows(&mut db2, &a2, &b2); // same direction as db1: a -> b
        log_interaction(&mut db2, &a2, d(2026, 10, 1), InteractionKind::Call, None).unwrap();

        assert_eq!(lanked_digest(&db1), lanked_digest(&db2));
    }

    #[test]
    fn render_smoke_self_contained_and_receipted() {
        let dir = std::env::temp_dir().join("lanked-render-1");
        let _ = std::fs::create_dir_all(&dir);
        let mut db = LankedDb::default();
        let a = person(&mut db, "ada-lovelace", "Ada Lovelace");
        let b = person(&mut db, "grace-hopper", "Grace Hopper");
        let o = add_org(&mut db, "analytical-engines", "Analytical Engines Inc", OrgKind::Company, None)
            .unwrap();
        link(&mut db, &a, &b, Rel::Knows, 4, "met at a conference", d(2026, 5, 1)).unwrap();
        link(&mut db, &o, &a, Rel::Employs, 5, "founder", d(2026, 1, 15)).unwrap();
        log_interaction(&mut db, &a, d(2026, 10, 1), InteractionKind::Call, None).unwrap();

        let as_of = d(2026, 10, 10);
        let html = render_lanked(&db, "Test Lanked", &as_of).unwrap();
        assert!(html.contains("<!DOCTYPE html>"));
        assert!(html.contains("Test Lanked"));
        assert!(html.contains("Ada Lovelace"));
        assert!(html.contains("search people &amp; orgs"));
        assert!(html.contains(&lanked_digest(&db)[..16]));
        // sovereign: no external references anywhere
        assert!(!html.contains("http://"));
        assert!(!html.contains("https://"));
        assert!(!html.contains("src=\"http"));
        assert!(!html.contains("@import"));

        // receipt envelope mirrors the board.rs pattern
        let r = lanked_receipt("Test Lanked", "tester", &db);
        assert_eq!(r["envelope"], "lanked-receipt/1");
        assert_eq!(r["actor"], "tester");
        assert_eq!(r["code_version"], crate::digest::CODE_VERSION);
        assert_eq!(r["input_graph_digest"].as_str().unwrap(), lanked_digest(&db));
        assert_eq!(r["node_count"], 3);
        assert_eq!(r["edge_count"], 2);
        assert_eq!(r["interaction_count"], 1);
        assert!(r["timestamp"].as_str().unwrap().ends_with('Z'));

        // write-out path works end to end
        let out = dir.join("lanked.html");
        std::fs::write(&out, &html).unwrap();
        assert!(out.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
