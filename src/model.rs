//! Deterministic entity-graph model.
//!
//! Typed nodes, a controlled relationship vocabulary, and a six-level
//! confidence scale. Nothing here touches the network or an LLM: this is the
//! 95% — pure machinery. AI judgment lives behind the `Judge` trait in
//! `judge.rs` and is never consulted by this module.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fmt;

/// Node kinds. The `type:slug` id convention is enforced at ingest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeType {
    Person,
    Product,
    Company,
    Finding,
    Channel,
    ContactPoint,
}

impl NodeType {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "person" => Some(NodeType::Person),
            "product" => Some(NodeType::Product),
            "company" => Some(NodeType::Company),
            "finding" => Some(NodeType::Finding),
            "channel" => Some(NodeType::Channel),
            "contact_point" => Some(NodeType::ContactPoint),
            _ => None,
        }
    }

    /// The id prefix every node of this type must carry (`type:slug`).
    pub fn id_prefix(self) -> &'static str {
        match self {
            NodeType::Person => "person:",
            NodeType::Product => "product:",
            NodeType::Company => "company:",
            NodeType::Finding => "finding:",
            NodeType::Channel => "channel:",
            NodeType::ContactPoint => "contact_point:",
        }
    }
}

/// Six-level confidence scale. Total order per docs/contracts/confidence.md:
/// `confirmed > likely > plausible > argued > speculative > unverified`
/// (rank 6..1 — higher rank = stronger epistemic warrant).
/// `confirmed` (measured / multi-source) · `likely` · `plausible` ·
/// `argued` (analyst inference) · `speculative` (diligence question) ·
/// `unverified` (raw intake; the default for every new edge).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    Confirmed,
    Likely,
    Plausible,
    Argued,
    Speculative,
    Unverified,
}

// Total order is implemented explicitly, NOT derived: derived Ord would rank
// by declaration order and invert the contract (confirmed would sort below
// likely). The contract is authoritative; the impl below makes `confirmed`
// the greatest element.
impl PartialOrd for Confidence {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Confidence {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.rank().cmp(&other.rank())
    }
}

impl Default for Confidence {
    /// Contract rule: new edges enter at `unverified`. There is no
    /// higher default.
    fn default() -> Self {
        Confidence::Unverified
    }
}

impl Confidence {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "confirmed" => Some(Confidence::Confirmed),
            "likely" => Some(Confidence::Likely),
            "plausible" => Some(Confidence::Plausible),
            "argued" => Some(Confidence::Argued),
            "speculative" => Some(Confidence::Speculative),
            "unverified" => Some(Confidence::Unverified),
            _ => None,
        }
    }

    /// Rank 1..=6 per the contract's table (A-13). Higher rank = stronger
    /// epistemic warrant. The single source of truth for the total order.
    pub fn rank(self) -> u8 {
        match self {
            Confidence::Confirmed => 6,
            Confidence::Likely => 5,
            Confidence::Plausible => 4,
            Confidence::Argued => 3,
            Confidence::Speculative => 2,
            Confidence::Unverified => 1,
        }
    }

    /// The contract's BELOW_CONFIRMED threshold: every value the map cannot
    /// yet assert as fact (rank < 6). The `gaps` query returns exactly these.
    pub fn below_confirmed(self) -> bool {
        self.rank() < 6
    }

    pub fn is_confirmed(self) -> bool {
        self.rank() == 6
    }
}

impl fmt::Display for Confidence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Confidence::Confirmed => "confirmed",
            Confidence::Likely => "likely",
            Confidence::Plausible => "plausible",
            Confidence::Argued => "argued",
            Confidence::Speculative => "speculative",
            Confidence::Unverified => "unverified",
        };
        write!(f, "{s}")
    }
}

/// Controlled relationship vocabulary. Unknown relations are rejected at
/// ingest — drift is contained at the boundary, not in the core.
pub const RELATIONS: &[&str] = &[
    "owns",
    "operates",
    "founded",
    "cofounded",
    "leads",
    "affiliated_with",
    "likely_alt_of",
    "invested_in",
    "prospecting",
    "competes_with",
    "threatens",
    "has_finding",
    "supports",
    "amplifies",
    "evidences",
    "includes",
    "questions",
    "acquires_via",
    "suggests",
    "offers",
    "reached_via",
    "listed_in",
    "missing_from",
    "appeared_on",
    "adjacent_to",
    "powers",
];

/// Relations that link findings to findings — the leverage-chain substrate.
pub const FINDING_LINK_RELS: &[&str] = &["supports", "amplifies", "evidences", "questions"];

/// Relations allowed as the final hop into a non-finding target when
/// tracing leverage chains.
pub const TERMINAL_RELS: &[&str] = &["has_finding", "owns", "operates", "leads", "founded"];

pub fn is_relation(rel: &str) -> bool {
    RELATIONS.contains(&rel)
}

/// The four first-class mapping layers. Every node lives on exactly one.
/// Assignment is deterministic (see `Layer::for_node`): explicit
/// `attrs.layer` wins, otherwise the node type maps, and `finding` nodes
/// inherit the layer of their (lexicographically first) `has_finding`
/// source, falling back to Market.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Layer {
    Human,
    Technical,
    Jurisdictional,
    Market,
}

impl Layer {
    /// Exact, case-sensitive parse of the four canonical layer strings.
    /// `"HUMAN"`, `"human "`, `""` and friends do NOT parse — per the A-12
    /// contract the parser never coerces; unknown stays unknown.
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "human" => Some(Layer::Human),
            "technical" => Some(Layer::Technical),
            "jurisdictional" => Some(Layer::Jurisdictional),
            "market" => Some(Layer::Market),
            _ => None,
        }
    }

    /// Base layer for a node type, before finding-inheritance.
    pub fn base_for(node_type: NodeType) -> Self {
        match node_type {
            NodeType::Person => Layer::Human,
            NodeType::Product => Layer::Technical,
            NodeType::Company => Layer::Jurisdictional,
            NodeType::Channel | NodeType::ContactPoint => Layer::Market,
            NodeType::Finding => Layer::Market, // refined by inheritance at ingest
        }
    }

    pub fn color(self) -> &'static str {
        match self {
            Layer::Human => "#e8a0bf",
            Layer::Technical => "#7fb3e8",
            Layer::Jurisdictional => "#a0d8a0",
            Layer::Market => "#e8c860",
        }
    }

    pub fn all() -> [Layer; 4] {
        [
            Layer::Human,
            Layer::Technical,
            Layer::Jurisdictional,
            Layer::Market,
        ]
    }
}

impl fmt::Display for Layer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Layer::Human => "human",
            Layer::Technical => "technical",
            Layer::Jurisdictional => "jurisdictional",
            Layer::Market => "market",
        };
        write!(f, "{s}")
    }
}

// ---------------------------------------------------------------------------
// Node identifiers — work order A-10 (`docs/contracts/ids.md`).
//
// Canonical form: `<kind>:<slug>`, ASCII-only, max 96 bytes total.
// kind: `[a-z][a-z0-9-]{0,31}` (max 32 bytes).
// slug: `[a-z0-9][a-z0-9-]{0,62}` (max 63 bytes).
// Exactly one `:`. No leading/trailing `-`, no `--` in either segment.
// The layer is a separate field on `Node` — never embedded in the ID.
//
// IDs are immutable once assigned: obtain them through
// `canonicalize_node_id` / `Node::new`, which store exactly the canonical
// form. Validation is a pure function over bytes.
// ---------------------------------------------------------------------------

/// Why a node-ID string (or raw input) was rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeIdError {
    Empty,
    NonAscii,
    TooLong { len: usize },
    MissingSeparator,
    ExtraSeparator,
    EmptyKind,
    EmptySlug,
    KindTooLong { len: usize },
    SlugTooLong { len: usize },
    BadKindStart,
    BadSlugStart,
    BadKindChar(u8),
    BadSlugChar(u8),
    TrailingHyphen,
    ConsecutiveHyphens,
}

impl fmt::Display for NodeIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NodeIdError::Empty => write!(f, "node id is empty"),
            NodeIdError::NonAscii => write!(f, "node id must be ASCII"),
            NodeIdError::TooLong { len } => write!(f, "node id is {len} bytes, max 96"),
            NodeIdError::MissingSeparator => {
                write!(f, "node id needs exactly one ':', none found")
            }
            NodeIdError::ExtraSeparator => {
                write!(f, "node id needs exactly one ':', more than one found")
            }
            NodeIdError::EmptyKind => write!(f, "node id kind is empty"),
            NodeIdError::EmptySlug => write!(f, "node id slug is empty"),
            NodeIdError::KindTooLong { len } => write!(f, "kind is {len} bytes, max 32"),
            NodeIdError::SlugTooLong { len } => write!(f, "slug is {len} bytes, max 63"),
            NodeIdError::BadKindStart => {
                write!(f, "kind must start with a lowercase ASCII letter")
            }
            NodeIdError::BadSlugStart => {
                write!(f, "slug must start with a lowercase ASCII letter or digit")
            }
            NodeIdError::BadKindChar(c) => write!(f, "kind has invalid byte 0x{c:02x}"),
            NodeIdError::BadSlugChar(c) => write!(f, "slug has invalid byte 0x{c:02x}"),
            NodeIdError::TrailingHyphen => write!(f, "kind/slug must not end with '-'"),
            NodeIdError::ConsecutiveHyphens => write!(f, "kind/slug must not contain '--'"),
        }
    }
}

impl std::error::Error for NodeIdError {}

fn check_segment(seg: &[u8], is_kind: bool) -> Result<(), NodeIdError> {
    for &c in seg {
        let ok = c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-';
        if !ok {
            return Err(if is_kind {
                NodeIdError::BadKindChar(c)
            } else {
                NodeIdError::BadSlugChar(c)
            });
        }
    }
    if seg.last() == Some(&b'-') {
        return Err(NodeIdError::TrailingHyphen);
    }
    if seg.windows(2).any(|w| w == b"--") {
        return Err(NodeIdError::ConsecutiveHyphens);
    }
    Ok(())
}

/// Validate a canonical-form node ID: exactly `<kind>:<slug>` per the A-10
/// grammar. Pure function over bytes; no allocation.
pub fn validate_node_id(id: &str) -> Result<(), NodeIdError> {
    let b = id.as_bytes();
    if b.is_empty() {
        return Err(NodeIdError::Empty);
    }
    if !b.is_ascii() {
        return Err(NodeIdError::NonAscii);
    }
    if b.len() > 96 {
        return Err(NodeIdError::TooLong { len: b.len() });
    }
    let i = match b.iter().position(|&c| c == b':') {
        Some(i) => i,
        None => return Err(NodeIdError::MissingSeparator),
    };
    if b[i + 1..].contains(&b':') {
        return Err(NodeIdError::ExtraSeparator);
    }
    let (kind, slug) = (&b[..i], &b[i + 1..]);
    if kind.is_empty() {
        return Err(NodeIdError::EmptyKind);
    }
    if slug.is_empty() {
        return Err(NodeIdError::EmptySlug);
    }
    if kind.len() > 32 {
        return Err(NodeIdError::KindTooLong { len: kind.len() });
    }
    if slug.len() > 63 {
        return Err(NodeIdError::SlugTooLong { len: slug.len() });
    }
    if !kind[0].is_ascii_lowercase() {
        return Err(NodeIdError::BadKindStart);
    }
    if !(slug[0].is_ascii_lowercase() || slug[0].is_ascii_digit()) {
        return Err(NodeIdError::BadSlugStart);
    }
    check_segment(kind, true)?;
    check_segment(slug, false)?;
    Ok(())
}

/// True iff `id` is already in canonical form.
pub fn is_valid_node_id(id: &str) -> bool {
    validate_node_id(id).is_ok()
}

/// Canonicalize raw input into a node ID, per A-10 §"Canonicalization":
/// strip surrounding whitespace, ASCII-lowercase, collapse each maximal run
/// of whitespace/underscores to one `-`, then validate. Deterministic and
/// idempotent — a canonical ID maps to itself.
pub fn canonicalize_node_id(input: &str) -> Result<String, NodeIdError> {
    let trimmed = input.trim_matches(|c: char| c.is_whitespace());
    let lowered = trimmed.to_ascii_lowercase();
    let mut out = String::with_capacity(lowered.len());
    let mut in_run = false;
    for c in lowered.chars() {
        if c == '_' || c.is_whitespace() {
            if !in_run {
                out.push('-');
                in_run = true;
            }
        } else {
            out.push(c);
            in_run = false;
        }
    }
    validate_node_id(&out)?;
    Ok(out)
}

/// Serialize an attrs map with keys in sorted order.
///
/// `Node.attrs` is a `HashMap` (frozen field type), whose iteration order is
/// nondeterministic — serializing it directly would make JSONL output vary
/// run to run and break byte-identical round-trips. Sorting at the boundary
/// keeps the field type frozen while making every emitted line deterministic.
fn sorted_attrs<S>(
    attrs: &HashMap<String, serde_json::Value>,
    ser: S,
) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    let ordered: std::collections::BTreeMap<_, _> = attrs.iter().collect();
    ordered.serialize(ser)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    #[serde(rename = "type")]
    pub node_type: NodeType,
    pub label: String,
    pub layer: Layer,
    #[serde(default, serialize_with = "sorted_attrs")]
    pub attrs: HashMap<String, serde_json::Value>,
}

impl Node {
    /// Build a node from raw input, canonicalizing the ID per A-10.
    /// The stored `id` is exactly the canonical form — treat it as immutable
    /// afterwards. Rejects anything that does not canonicalize to a valid
    /// `<kind>:<slug>` ID.
    pub fn new(
        id: &str,
        node_type: NodeType,
        label: &str,
        layer: Layer,
    ) -> Result<Self, NodeIdError> {
        Ok(Node {
            id: canonicalize_node_id(id)?,
            node_type,
            label: label.to_string(),
            layer,
            attrs: HashMap::new(),
        })
    }

    /// Explicit node-level confidence, if the ingested data declares one
    /// (e.g. the agency graph carries `attrs.confidence`). `None` means
    /// "not declared" — never inferred, never defaulted.
    pub fn declared_confidence(&self) -> Option<Confidence> {
        self.attrs
            .get("confidence")
            .and_then(|v| v.as_str())
            .and_then(Confidence::from_str)
    }
}

/// Per-edge source attribution (work order B-03, contract
/// `docs/contracts/sources.md`, RFC-001 §3: the map asserts only sourced
/// facts).
///
/// An edge asserts a relationship; `sources` is the evidence it stands on.
/// Every edge carries a non-empty `sources` array; each entry is validated
/// deterministically. Unknown optional fields are ignored. Nothing here
/// invents a claim reference or date — invalid stays invalid.
pub mod source {
    use serde::{Deserialize, Serialize};
    use std::fmt;

    /// One evidence pointer for an edge: the report holding the claim, the
    /// atomic claim pointer inside it, and the ISO-8601 calendar date the
    /// underlying observation was made or retrieved.
    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct SourceRef {
        pub report_path: String,
        pub claim_ref: String,
        pub retrieved_at: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub via: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub quote: Option<String>,
    }

    impl SourceRef {
        pub fn new(
            report_path: impl Into<String>,
            claim_ref: impl Into<String>,
            retrieved_at: impl Into<String>,
        ) -> Self {
            SourceRef {
                report_path: report_path.into(),
                claim_ref: claim_ref.into(),
                retrieved_at: retrieved_at.into(),
                via: None,
                quote: None,
            }
        }

        /// Contract rules 2–4 (shape only, no ingest-date comparison):
        /// required fields present and non-empty; `retrieved_at` a real
        /// `YYYY-MM-DD` calendar date; `report_path` with no empty segments
        /// and no `..` escape above the report root.
        pub fn is_wellformed(&self) -> bool {
            if self.report_path.is_empty() || self.claim_ref.is_empty() {
                return false;
            }
            if parse_date(&self.retrieved_at).is_none() {
                return false;
            }
            !self
                .report_path
                .split('/')
                .any(|seg| seg.is_empty() || seg == "..")
        }

        /// Full validation against an ingest date (`YYYY-MM-DD`): wellformed
        /// and `retrieved_at` not after the ingest date.
        pub fn validate(&self, ingest_date: &str) -> Result<(), SourceError> {
            if !self.is_wellformed() {
                return Err(SourceError::Malformed);
            }
            let (got, want) = match (parse_date(&self.retrieved_at), parse_date(ingest_date)) {
                (Some(g), Some(w)) => (g, w),
                _ => return Err(SourceError::BadDate),
            };
            if got > want {
                return Err(SourceError::FutureDate);
            }
            Ok(())
        }

        #[cfg(test)]
        pub fn fixture() -> Self {
            SourceRef::new("fixtures/edge.md", "fixtures#E-001", "2026-10-10")
        }
    }

    /// Deterministic parse of `YYYY-MM-DD`. Returns `None` on any deviation:
    /// wrong shape, non-digits, impossible month/day.
    pub fn parse_date(s: &str) -> Option<(i32, u32, u32)> {
        let b = s.as_bytes();
        if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
            return None;
        }
        let digits = |i: usize, n: usize| -> Option<u32> {
            let mut v: u32 = 0;
            for &c in &b[i..i + n] {
                if !c.is_ascii_digit() {
                    return None;
                }
                v = v * 10 + (c - b'0') as u32;
            }
            Some(v)
        };
        let y = digits(0, 4)? as i32;
        let m = digits(5, 2)?;
        let d = digits(8, 2)?;
        if !(1..=12).contains(&m) {
            return None;
        }
        let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
        let dim = match m {
            2 if leap => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };
        if d == 0 || d > dim {
            return None;
        }
        Some((y, m, d))
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum SourceError {
        /// A required field is missing/empty, the date is not a real
        /// calendar date, or `report_path` escapes the report root.
        Malformed,
        /// `retrieved_at` or the ingest date itself is not parseable.
        BadDate,
        /// `retrieved_at` is after the ingest date.
        FutureDate,
    }

    impl fmt::Display for SourceError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let s = match self {
                SourceError::Malformed => "malformed source reference",
                SourceError::BadDate => "unparseable date",
                SourceError::FutureDate => "retrieved_at after ingest date",
            };
            write!(f, "{s}")
        }
    }

    impl std::error::Error for SourceError {}

    #[cfg(test)]
    mod tests {
        use super::*;

        fn good() -> SourceRef {
            SourceRef::new("osint/05-osint.md", "MASTER-FINDINGS.jsonl#F-003", "2026-10-09")
        }

        #[test]
        fn valid_source_is_wellformed_and_validates() {
            let s = good();
            assert!(s.is_wellformed());
            assert!(s.validate("2026-10-10").is_ok());
            // retrieved_at equal to the ingest date is allowed.
            assert!(s.validate("2026-10-09").is_ok());
        }

        #[test]
        fn empty_required_fields_are_not_wellformed() {
            let mut s = good();
            s.claim_ref.clear();
            assert!(!s.is_wellformed());
            let mut s = good();
            s.report_path.clear();
            assert!(!s.is_wellformed());
        }

        #[test]
        fn impossible_dates_are_not_wellformed() {
            for bad in [
                "2026-13-01",
                "2026-00-10",
                "2026-02-30",
                "2023-02-29",
                "2026-04-31",
                "2026-1-5",
                "26-10-09",
                "2026/10/09",
                "not-a-date",
                "",
            ] {
                let mut s = good();
                s.retrieved_at = bad.into();
                assert!(!s.is_wellformed(), "accepted {bad}");
            }
        }

        #[test]
        fn leap_day_is_a_real_date() {
            let mut s = good();
            s.retrieved_at = "2024-02-29".into();
            assert!(s.is_wellformed());
        }

        #[test]
        fn report_path_cannot_escape_the_root() {
            for bad in ["../secret.md", "a/../../b.md", "a//b.md", "/a/b.md", "a/"] {
                let mut s = good();
                s.report_path = bad.into();
                assert!(!s.is_wellformed(), "accepted {bad}");
            }
        }

        #[test]
        fn future_retrieved_at_fails_validation() {
            let s = good();
            assert_eq!(s.validate("2026-10-08"), Err(SourceError::FutureDate));
        }

        #[test]
        fn optional_fields_parse_when_present() {
            let json = r#"{"report_path":"osint/05-osint.md","claim_ref":"F-003","retrieved_at":"2026-10-09","via":"spider→09-spider.md","quote":"verbatim"}"#;
            let s: SourceRef = serde_json::from_str(json).unwrap();
            assert_eq!(s.via.as_deref(), Some("spider→09-spider.md"));
            assert_eq!(s.quote.as_deref(), Some("verbatim"));
        }

        #[test]
        fn edge_missing_sources_field_fails_to_parse() {
            let json = r#"{"from":"person:a","to":"company:c","rel":"owns"}"#;
            let r: Result<crate::model::Edge, _> = serde_json::from_str(json);
            assert!(r.is_err());
        }

        #[test]
        fn edge_with_sources_field_parses() {
            let json = r#"{"from":"person:a","to":"company:c","rel":"owns","sources":[{"report_path":"osint/05-osint.md","claim_ref":"F-003","retrieved_at":"2026-10-09"}]}"#;
            let e: crate::model::Edge = serde_json::from_str(json).unwrap();
            assert_eq!(e.sources.len(), 1);
            assert!(e.sources[0].is_wellformed());
        }
    }
}

/// Why an edge could not be constructed. Work order B-02, contract
/// `docs/contracts/ids.md` §A-11: the constructor derives the ID from the
/// (from, rel, to) triple and rejects unknown relationships — never hashes
/// them, never accepts a caller-supplied ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EdgeError {
    /// `rel` is not a member of the closed vocabulary
    /// (`docs/contracts/relationships.md`, 26 values, exact match).
    UnknownRelationship(String),
    /// An endpoint did not canonicalize to a valid `<kind>:<slug>` node ID.
    InvalidNodeId {
        field: &'static str,
        source: NodeIdError,
    },
    /// A deserialized payload carried an `id` that is not the ID derived
    /// from its own (from, rel, to) triple — a forged or stale ID.
    EdgeIdMismatch { supplied: String, derived: String },
}

impl fmt::Display for EdgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EdgeError::UnknownRelationship(rel) => {
                write!(f, "unknown relationship '{rel}'")
            }
            EdgeError::InvalidNodeId { field, source } => {
                write!(f, "invalid node id in '{field}': {source}")
            }
            EdgeError::EdgeIdMismatch { supplied, derived } => write!(
                f,
                "supplied edge id '{supplied}' does not match derived id '{derived}'"
            ),
        }
    }
}

impl std::error::Error for EdgeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            EdgeError::InvalidNodeId { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Derive the stable edge ID for a canonical (from, rel, to) triple:
/// `edge:` + lowercase hex of SHA-256(`from` + NUL + `rel` + NUL + `to`).
/// Deterministic across machines and languages. NUL separators are
/// unambiguous: node IDs and rel tokens can never contain NUL.
pub fn derive_edge_id(from: &str, rel: &str, to: &str) -> String {
    let mut preimage = Vec::with_capacity(from.len() + rel.len() + to.len() + 2);
    preimage.extend_from_slice(from.as_bytes());
    preimage.push(0x00);
    preimage.extend_from_slice(rel.as_bytes());
    preimage.push(0x00);
    preimage.extend_from_slice(to.as_bytes());
    let digest = Sha256::digest(&preimage);
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    format!("edge:{hex}")
}

/// Byte-level check for the canonical edge-ID form: `edge:` + exactly 64
/// lowercase hex chars. This is the weak check, for when the triple is not
/// available; re-derivation from the triple is the stronger check.
pub fn is_valid_edge_id(id: &str) -> bool {
    let b = id.as_bytes();
    b.len() == 69
        && b.starts_with(b"edge:")
        && b[5..].iter().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'))
}

#[derive(Debug, Clone, Serialize)]
pub struct Edge {
    /// Stable digest ID, derived by the constructor — never caller-supplied.
    pub id: String,
    pub from: String,
    pub to: String,
    pub rel: String,
    /// Per-edge evidence pointers (RFC-001 §3, `docs/contracts/sources.md`).
    /// Required: a missing `sources` field fails to parse. A present-but-empty
    /// array is rejected at ingest — never silently dropped.
    pub sources: Vec<source::SourceRef>,
    #[serde(default)]
    pub attrs: HashMap<String, serde_json::Value>,
}

/// Raw JSONL shape for an edge. `id`, when present, is verified against the
/// derived ID — never trusted. Unknown fields are ignored, as before.
#[derive(Deserialize)]
struct EdgeFields {
    from: String,
    to: String,
    rel: String,
    sources: Vec<source::SourceRef>,
    #[serde(default)]
    attrs: HashMap<String, serde_json::Value>,
    #[serde(default)]
    id: Option<String>,
}

impl<'de> Deserialize<'de> for Edge {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let f = EdgeFields::deserialize(deserializer)?;
        let mut edge = Edge::new(&f.from, &f.rel, &f.to).map_err(serde::de::Error::custom)?;
        if let Some(supplied) = f.id {
            if supplied != edge.id {
                return Err(serde::de::Error::custom(EdgeError::EdgeIdMismatch {
                    supplied,
                    derived: edge.id.clone(),
                }));
            }
        }
        edge.sources = f.sources;
        edge.attrs = f.attrs;
        Ok(edge)
    }
}

impl Edge {
    /// Construct an edge from its claim triple. Canonicalizes both endpoint
    /// IDs (A-10), rejects unknown relationships (closed 26-value
    /// vocabulary, exact match — no trimming, no case folding), and derives
    /// the stable `edge:<sha256-hex>` ID. There is no code path that accepts
    /// a pre-built edge ID: the constructor derives, always.
    pub fn new(from: &str, rel: &str, to: &str) -> Result<Self, EdgeError> {
        if !is_relation(rel) {
            return Err(EdgeError::UnknownRelationship(rel.to_string()));
        }
        let from_c = canonicalize_node_id(from).map_err(|e| EdgeError::InvalidNodeId {
            field: "from",
            source: e,
        })?;
        let to_c = canonicalize_node_id(to).map_err(|e| EdgeError::InvalidNodeId {
            field: "to",
            source: e,
        })?;
        let id = derive_edge_id(&from_c, rel, &to_c);
        Ok(Edge {
            id,
            from: from_c,
            to: to_c,
            rel: rel.to_string(),
            sources: Vec::new(),
            attrs: HashMap::new(),
        })
    }

    /// Attach source attributions (B-03). Attribution multiplicity lives
    /// here, not in identity: a second source for the same triple appends
    /// sources, it never mints a new edge.
    pub fn with_sources(mut self, sources: Vec<source::SourceRef>) -> Self {
        self.sources = sources;
        self
    }

    /// Attach free-form attributes.
    pub fn with_attrs(mut self, attrs: HashMap<String, serde_json::Value>) -> Self {
        self.attrs = attrs;
        self
    }

    /// Re-derive the ID from this edge's own triple. The strong check:
    /// equals `self.id` iff the edge is untampered.
    pub fn rederived_id(&self) -> String {
        derive_edge_id(&self.from, &self.rel, &self.to)
    }

    /// Confidence of this edge; missing or unparseable degrades to
    /// `Unverified` — never to a stronger claim.
    pub fn confidence(&self) -> Confidence {
        self.attrs
            .get("confidence")
            .and_then(|v| v.as_str())
            .and_then(Confidence::from_str)
            .unwrap_or(Confidence::Unverified)
    }

    pub fn source(&self) -> &str {
        self.attrs
            .get("source")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confidence_ordering_matches_contract() {
        // docs/contracts/confidence.md: confirmed > likely > plausible >
        // argued > speculative > unverified. The previous derived ordering
        // inverted this; the explicit Ord impl above makes the contract
        // authoritative.
        assert!(Confidence::Confirmed > Confidence::Likely);
        assert!(Confidence::Likely > Confidence::Plausible);
        assert!(Confidence::Plausible > Confidence::Argued);
        assert!(Confidence::Argued > Confidence::Speculative);
        assert!(Confidence::Speculative > Confidence::Unverified);
    }

    #[test]
    fn confidence_ranks_match_contract_table() {
        assert_eq!(Confidence::Confirmed.rank(), 6);
        assert_eq!(Confidence::Likely.rank(), 5);
        assert_eq!(Confidence::Plausible.rank(), 4);
        assert_eq!(Confidence::Argued.rank(), 3);
        assert_eq!(Confidence::Speculative.rank(), 2);
        assert_eq!(Confidence::Unverified.rank(), 1);
    }

    #[test]
    fn confidence_total_order_is_consistent() {
        let weakest_first = [
            Confidence::Unverified,
            Confidence::Speculative,
            Confidence::Argued,
            Confidence::Plausible,
            Confidence::Likely,
            Confidence::Confirmed,
        ];
        let mut sorted = weakest_first;
        sorted.sort();
        assert_eq!(sorted, weakest_first);
        // max = strongest epistemic warrant, min = weakest
        assert_eq!(weakest_first.iter().max(), Some(&Confidence::Confirmed));
        assert_eq!(weakest_first.iter().min(), Some(&Confidence::Unverified));
        // totality: every pair comparable
        for a in weakest_first {
            for b in weakest_first {
                assert!(a.partial_cmp(&b).is_some());
            }
        }
    }

    #[test]
    fn confidence_below_confirmed_threshold() {
        assert!(!Confidence::Confirmed.below_confirmed());
        assert!(Confidence::Confirmed.is_confirmed());
        for c in [
            Confidence::Likely,
            Confidence::Plausible,
            Confidence::Argued,
            Confidence::Speculative,
            Confidence::Unverified,
        ] {
            assert!(c.below_confirmed());
            assert!(!c.is_confirmed());
        }
    }

    #[test]
    fn confidence_default_is_unverified() {
        // Contract: new edges enter at unverified; no higher default.
        assert_eq!(Confidence::default(), Confidence::Unverified);
    }

    #[test]
    fn confidence_from_str_round_trips() {
        for c in [
            Confidence::Confirmed,
            Confidence::Likely,
            Confidence::Plausible,
            Confidence::Argued,
            Confidence::Speculative,
            Confidence::Unverified,
        ] {
            assert_eq!(Confidence::from_str(&c.to_string()), Some(c));
        }
        assert_eq!(Confidence::from_str("bogus"), None);
        assert_eq!(Confidence::from_str(""), None);
    }

    #[test]
    fn missing_confidence_degrades_to_unverified() {
        let e = Edge::new("person:a", "owns", "company:c")
            .unwrap()
            .with_sources(vec![source::SourceRef::fixture()]);
        assert_eq!(e.confidence(), Confidence::Unverified);
    }

    #[test]
    fn node_type_prefixes_match_ids() {
        assert_eq!(NodeType::Person.id_prefix(), "person:");
        assert_eq!(NodeType::ContactPoint.id_prefix(), "contact_point:");
    }
}

/// B-01 acceptance tests: A-10 node-ID grammar + canonicalization, A-12
/// layer strictness, and byte-identical JSONL round-trips.
#[cfg(test)]
mod node_tests {
    use super::*;

    #[test]
    fn contract_valid_examples_canonicalize_to_themselves() {
        for id in [
            "person:sean-jordan",
            "org:embed-ai-solutions-ltd",
            "domain:managestrata-ca",
        ] {
            assert_eq!(canonicalize_node_id(id).unwrap(), id);
            assert!(is_valid_node_id(id));
        }
    }

    #[test]
    fn contract_invalid_examples_are_rejected() {
        // Uppercase is not canonical; the raw string is not a valid ID.
        assert!(!is_valid_node_id("Person:Sean-Jordan"));
        // Empty slug.
        assert_eq!(validate_node_id("person:"), Err(NodeIdError::EmptySlug));
        // Raw space violates the charset.
        assert!(!is_valid_node_id("person:sean jordan"));
    }

    #[test]
    fn canonicalization_folds_whitespace_and_underscores() {
        assert_eq!(
            canonicalize_node_id("  Person:Sean__Jordan  ").unwrap(),
            "person:sean-jordan"
        );
        assert_eq!(
            canonicalize_node_id("org:embed\tai\nsolutions").unwrap(),
            "org:embed-ai-solutions"
        );
        // Idempotent: canonical input maps to itself.
        let once = canonicalize_node_id("Person:Sean_Jordan").unwrap();
        assert_eq!(canonicalize_node_id(&once).unwrap(), once);
    }

    #[test]
    fn length_limits_enforced() {
        let id96 = format!("{}:{}", "k".repeat(32), "s".repeat(63));
        assert_eq!(id96.len(), 96);
        assert!(is_valid_node_id(&id96));
        assert!(!is_valid_node_id(&format!("{id96}x"))); // 97 bytes
        assert_eq!(
            validate_node_id(&format!("{}:s", "k".repeat(33))),
            Err(NodeIdError::KindTooLong { len: 33 })
        );
        assert_eq!(
            validate_node_id(&format!("k:{}", "s".repeat(64))),
            Err(NodeIdError::SlugTooLong { len: 64 })
        );
    }

    #[test]
    fn grammar_details() {
        assert_eq!(validate_node_id("1person:a"), Err(NodeIdError::BadKindStart));
        // Leading '-' fails the first-char rule before the hyphen rule.
        assert_eq!(validate_node_id("person:-a"), Err(NodeIdError::BadSlugStart));
        assert_eq!(validate_node_id("person:a-"), Err(NodeIdError::TrailingHyphen));
        assert_eq!(
            validate_node_id("person:a--b"),
            Err(NodeIdError::ConsecutiveHyphens)
        );
        assert_eq!(validate_node_id("person:a:b"), Err(NodeIdError::ExtraSeparator));
        assert_eq!(
            validate_node_id("person"),
            Err(NodeIdError::MissingSeparator)
        );
        assert_eq!(validate_node_id(":a"), Err(NodeIdError::EmptyKind));
        assert_eq!(validate_node_id(""), Err(NodeIdError::Empty));
        assert_eq!(
            validate_node_id("per_son:a"),
            Err(NodeIdError::BadKindChar(b'_'))
        );
        // Slug may start with a digit.
        assert_eq!(validate_node_id("person:9lives"), Ok(()));
        // Non-ASCII rejected.
        assert_eq!(validate_node_id("person:caf\u{e9}"), Err(NodeIdError::NonAscii));
    }

    #[test]
    fn node_new_stores_canonical_id_and_rejects_garbage() {
        let n = Node::new(
            " Person:Sean_Jordan ",
            NodeType::Person,
            "Sean Jordan",
            Layer::Human,
        )
        .unwrap();
        assert_eq!(n.id, "person:sean-jordan");
        assert!(Node::new("person:", NodeType::Person, "x", Layer::Human).is_err());
        assert!(Node::new("nope", NodeType::Person, "x", Layer::Human).is_err());
    }

    #[test]
    fn layer_from_str_is_exact_and_case_sensitive() {
        assert_eq!(Layer::from_str("human"), Some(Layer::Human));
        assert_eq!(Layer::from_str("technical"), Some(Layer::Technical));
        assert_eq!(Layer::from_str("jurisdictional"), Some(Layer::Jurisdictional));
        assert_eq!(Layer::from_str("market"), Some(Layer::Market));
        for bad in ["HUMAN", "Human", "human ", " human", "", "social", "null"] {
            assert_eq!(Layer::from_str(bad), None, "must reject {bad:?}");
        }
    }

    #[test]
    fn node_jsonl_round_trip_is_byte_identical() {
        let mut n = Node::new(
            "org:embed-ai-solutions-ltd",
            NodeType::Company,
            "Embed AI Solutions Ltd",
            Layer::Jurisdictional,
        )
        .unwrap();
        n.attrs.insert("zebra".into(), serde_json::json!("last"));
        n.attrs.insert("apple".into(), serde_json::json!(1));
        n.attrs
            .insert("middle".into(), serde_json::json!({"nested": true}));
        let line = serde_json::to_string(&n).unwrap();
        assert!(
            line.contains("\"type\":\"company\""),
            "node_type serializes as \"type\": {line}"
        );
        assert!(
            line.contains("\"layer\":\"jurisdictional\""),
            "layer serializes lowercase: {line}"
        );
        let n2: Node = serde_json::from_str(&line).unwrap();
        let line2 = serde_json::to_string(&n2).unwrap();
        assert_eq!(line, line2, "JSONL round-trip must be byte-identical");
        // Deterministic across instances: insertion order must not leak.
        let mut m = Node::new(
            "org:embed-ai-solutions-ltd",
            NodeType::Company,
            "Embed AI Solutions Ltd",
            Layer::Jurisdictional,
        )
        .unwrap();
        m.attrs.insert("apple".into(), serde_json::json!(1));
        m.attrs.insert("zebra".into(), serde_json::json!("last"));
        m.attrs
            .insert("middle".into(), serde_json::json!({"nested": true}));
        assert_eq!(
            serde_json::to_string(&m).unwrap(),
            line,
            "attrs key order must be canonical regardless of insertion order"
        );
    }

    #[test]
    fn node_layer_deserialization_is_strict() {
        // "HUMAN" must not parse (A-12: exact, case-sensitive).
        let bad = r#"{"id":"person:a","type":"person","label":"A","layer":"HUMAN"}"#;
        assert!(serde_json::from_str::<Node>(bad).is_err());
        // Missing layer is a parse error.
        let missing = r#"{"id":"person:a","type":"person","label":"A"}"#;
        assert!(serde_json::from_str::<Node>(missing).is_err());
        // Canonical parses.
        let good = r#"{"id":"person:a","type":"person","label":"A","layer":"human"}"#;
        let n: Node = serde_json::from_str(good).unwrap();
        assert_eq!(n.layer, Layer::Human);
    }
}

/// B-02 acceptance tests: A-11 edge-ID derivation + construction-time
/// vocabulary rejection, plus malformed.jsonl deserialization handling.
#[cfg(test)]
mod edge_tests {
    use super::*;

    fn edge_jsonl(from: &str, to: &str, rel: &str) -> String {
        format!(
            "{{\"from\":\"{from}\",\"to\":\"{to}\",\"rel\":\"{rel}\",\"sources\":[{{\"report_path\":\"r.md\",\"claim_ref\":\"C-1\",\"retrieved_at\":\"2026-10-09\"}}]}}"
        )
    }

    #[test]
    fn id_derivation_matches_contract_worked_examples() {
        // docs/contracts/ids.md §A-11, "Worked examples". These digests are
        // the contract: if they ever change, the contract changed.
        let cases = [
            (
                "person:founder",
                "owns",
                "company:embed-ai",
                "edge:16b92558457d03b4ef1b99841140591fc3b62d6a20cdfda8e4f31c25b1ae29cc",
            ),
            (
                "company:embed-ai",
                "owns",
                "product:managestrata",
                "edge:0504770598ee113abfc83813ded0f4f4b791cd7ef496971cbeba8a73d444873c",
            ),
            (
                "person:founder",
                "advises",
                "person:founder",
                "edge:0707ea9938c5996abc5149e11291dd67bcf2fd36c2b91d1a4d23cf320d3ee500",
            ),
        ];
        for (from, rel, to, want) in cases {
            assert_eq!(derive_edge_id(from, rel, to), want, "{from} {rel} {to}");
        }
        // Examples 1-2 use vocabulary members: the constructor must agree.
        for (from, rel, to, want) in &cases[0..2] {
            let e = Edge::new(from, rel, to).unwrap();
            assert_eq!(e.id, *want);
            assert!(is_valid_edge_id(&e.id));
            assert_eq!(e.rederived_id(), e.id);
        }
        // NOTE (contract tension, flagged in the lane receipt): example 3
        // uses `advises`, which appears in the A-11 worked examples but is
        // NOT in the closed 26-value A-14 vocabulary — so the constructor
        // rejects it per relationships.md. Derivation itself is
        // vocabulary-agnostic (pure hash); only construction enforces vocab.
        assert!(Edge::new("person:founder", "advises", "person:founder").is_err());
    }

    #[test]
    fn id_is_deterministic_and_triple_sensitive() {
        let a = Edge::new("person:a", "owns", "company:c").unwrap();
        let b = Edge::new("person:a", "owns", "company:c").unwrap();
        assert_eq!(a.id, b.id);
        // Distinct relationships between the same nodes are distinct edges.
        let c = Edge::new("person:a", "threatens", "company:c").unwrap();
        assert_ne!(a.id, c.id);
        // Direction is significant.
        let d = Edge::new("company:c", "owns", "person:a").unwrap();
        assert_ne!(a.id, d.id);
        // Self-loops are valid.
        let s = Edge::new("org:acme", "owns", "org:acme").unwrap();
        assert!(is_valid_edge_id(&s.id));
    }

    #[test]
    fn constructor_rejects_unknown_relationships() {
        // Exact match only: no trimming, no case folding (relationships.md).
        for bad in ["owns_x", "Owns", "OWNS", " owns", "owns ", ""] {
            let err = Edge::new("person:a", bad, "company:c").unwrap_err();
            assert_eq!(err, EdgeError::UnknownRelationship(bad.to_string()), "rel {bad:?}");
        }
        // All 26 vocabulary members construct.
        for rel in RELATIONS {
            assert!(
                Edge::new("person:a", rel, "company:c").is_ok(),
                "vocab member rejected: {rel}"
            );
        }
    }

    #[test]
    fn constructor_canonicalizes_endpoints_before_hashing() {
        // " Person:Founder " canonicalizes to person:founder, so the ID must
        // equal the contract's worked example 1.
        let e = Edge::new(" Person:Founder ", "owns", "company:embed-ai").unwrap();
        assert_eq!(e.from, "person:founder");
        assert_eq!(
            e.id,
            "edge:16b92558457d03b4ef1b99841140591fc3b62d6a20cdfda8e4f31c25b1ae29cc"
        );
    }

    #[test]
    fn constructor_rejects_bad_node_ids() {
        let err = Edge::new("person:", "owns", "company:c").unwrap_err();
        assert!(matches!(err, EdgeError::InvalidNodeId { field: "from", .. }));
        let err = Edge::new("person:a", "owns", "no-separator").unwrap_err();
        assert!(matches!(err, EdgeError::InvalidNodeId { field: "to", .. }));
    }

    #[test]
    fn edge_id_format_validation() {
        let good = "edge:16b92558457d03b4ef1b99841140591fc3b62d6a20cdfda8e4f31c25b1ae29cc";
        assert!(is_valid_edge_id(good));
        // Contract invalid examples: uppercase hex, truncated digest, composite.
        assert!(!is_valid_edge_id(
            "edge:16B92558457D03B4EF1B99841140591FC3B62D6A20CDFDA8E4F31C25B1AE29CC"
        ));
        assert!(!is_valid_edge_id("edge:16b92558"));
        assert!(!is_valid_edge_id("person:founder-owns-company:embed-ai"));
        assert!(!is_valid_edge_id("edge:"));
        assert!(!is_valid_edge_id(""));
    }

    #[test]
    fn deserialization_derives_id_and_round_trips() {
        let e: Edge = serde_json::from_str(&edge_jsonl("person:a", "company:c", "owns")).unwrap();
        assert_eq!(e.id, derive_edge_id("person:a", "owns", "company:c"));
        assert_eq!(e.from, "person:a");
        assert_eq!(e.to, "company:c");
        assert_eq!(e.rel, "owns");
        assert_eq!(e.sources.len(), 1);
        // Serialize -> deserialize round-trip keeps the derived ID.
        let line = serde_json::to_string(&e).unwrap();
        let e2: Edge = serde_json::from_str(&line).unwrap();
        assert_eq!(e2.id, e.id);
    }

    #[test]
    fn deserialization_rejects_forged_id() {
        let mut v: serde_json::Value =
            serde_json::from_str(&edge_jsonl("person:a", "company:c", "owns")).unwrap();
        v["id"] = serde_json::json!("edge:0000000000000000000000000000000000000000000000000000000000000000");
        let r: Result<Edge, _> = serde_json::from_value(v);
        let err = r.unwrap_err().to_string();
        assert!(err.contains("does not match derived id"), "unexpected: {err}");
    }

    #[test]
    fn deserialization_accepts_matching_id() {
        let derived = derive_edge_id("person:a", "owns", "company:c");
        let mut v: serde_json::Value =
            serde_json::from_str(&edge_jsonl("person:a", "company:c", "owns")).unwrap();
        v["id"] = serde_json::json!(derived);
        let e: Edge = serde_json::from_value(v).unwrap();
        assert_eq!(e.id, derived);
    }

    #[test]
    fn deserialization_rejects_missing_fields() {
        // malformed.jsonl CASE 4/10: edge record without 'to'.
        let missing_to = format!(
            "{{\"from\":\"org:acme\",\"rel\":\"offers\",\"sources\":[{{\"report_path\":\"r.md\",\"claim_ref\":\"C-1\",\"retrieved_at\":\"2026-10-09\"}}]}}"
        );
        let r: Result<Edge, _> = serde_json::from_str(&missing_to);
        assert!(r.is_err(), "missing 'to' must fail");
        // Missing 'rel' and missing 'from' also fail.
        for bad in [
            "{\"to\":\"company:c\",\"rel\":\"owns\",\"sources\":[]}",
            "{\"from\":\"person:a\",\"to\":\"company:c\",\"sources\":[]}",
        ] {
            assert!(serde_json::from_str::<Edge>(bad).is_err(), "must fail: {bad}");
        }
    }

    #[test]
    fn deserialization_rejects_unknown_relationship() {
        let r: Result<Edge, _> =
            serde_json::from_str(&edge_jsonl("person:a", "company:c", "owns_x"));
        let err = r.unwrap_err().to_string();
        assert!(err.contains("unknown relationship 'owns_x'"), "unexpected: {err}");
    }

    #[test]
    fn malformed_fixture_edge_records_handled() {
        // tests/fixtures/malformed.jsonl (A-19): '#' lines are annotations.
        // Edge-type-level verdicts: structurally malformed records fail
        // deserialization; records that are only wrong at the ingest layer
        // (dangling refs, confidence vocabulary) still parse as edges.
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/malformed.jsonl"
        );
        let text = std::fs::read_to_string(path).unwrap();
        let mut edge_records = 0;
        let mut edge_failures = 0;
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let v: serde_json::Value = match serde_json::from_str(line) {
                Ok(v) => v,
                Err(_) => continue, // CASE 5/10 bad-json: not valid JSON at all
            };
            if v.get("from").is_none() {
                continue; // node record, not an edge
            }
            edge_records += 1;
            if serde_json::from_value::<Edge>(v).is_err() {
                edge_failures += 1;
            }
        }
        // Only the structurally malformed record fails at the edge type:
        //   CASE 2 (bad confidence): parses as an edge — the confidence
        //     vocabulary complaint is ingest-level (E_VOCAB, F-13).
        //   CASE 4 (missing 'to'): missing required field, fails (E_SCHEMA).
        //   CASE 7 (dangling ref): parses as an edge — the dangling endpoint
        //     is ingest-level (E_REF, F-13).
        assert_eq!(edge_records, 3, "fixture edge record count changed?");
        assert_eq!(edge_failures, 1, "only the missing-'to' record fails at the edge type");
    }
}

// ---------------------------------------------------------------------------
// Node JSONL parser — work order B-07.
//
// One JSON object per line. Strict deserialization per
// `docs/contracts/ids.md` §A-10 (the `id` field must be a valid canonical
// `<kind>:<slug>` node ID *as given* — no canonicalization at the boundary;
// producers emit canonical lines, the serializer below does too). Every
// parse failure carries a 1-based physical line number and an E_ code per
// `docs/contracts/errors.md`.
//
// The sibling file `ingest.rs` is declared here (not in main.rs) so this
// lane's authorized files stay exactly `src/model.rs` + `src/ingest.rs`.
// ---------------------------------------------------------------------------
#[path = "ingest.rs"]
pub mod ingest;

/// Node JSONL line parser: strict schema, line-numbered E-code errors,
/// byte-identical round-trip on canonical lines.
pub mod node_jsonl {
    use super::{Layer, Node, NodeType};
    use std::collections::HashMap;
    use std::fmt;

    /// Error-code vocabulary subset used by the node parser.
    pub const E_PARSE: &str = "E_PARSE";
    pub const E_SCHEMA: &str = "E_SCHEMA";
    pub const E_DUP: &str = "E_DUP";
    pub const E_VOCAB: &str = "E_VOCAB";

    fn fail(line: usize, code: &'static str, detail: impl Into<String>) -> NodeParseError {
        NodeParseError {
            line,
            code,
            detail: detail.into(),
            file: None,
        }
    }

    /// One line-numbered node parse failure (errors.md §"Line-numbered parse
    /// errors"). `line` is 1-based and counts every physical line, including
    /// blanks (blanks are skipped during parse but keep their numbers).
    /// `detail` is one clause, no trailing period, identifiers in single
    /// quotes — the same clause used in both human and JSONL forms.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct NodeParseError {
        pub line: usize,
        pub code: &'static str,
        pub detail: String,
        /// File path the error is bound to. Set by the file-ingest layer
        /// (`ingest::parse_nodes_file`); `None` for in-memory parses.
        pub file: Option<String>,
    }

    impl NodeParseError {
        /// Attach the file path this error is bound to.
        pub fn with_file(mut self, path: impl Into<String>) -> Self {
            self.file = Some(path.into());
            self
        }

        /// Canonical human form per errors.md:
        /// `organeyes: <path>:<line>: error[<CODE>]: <detail>`
        pub fn human(&self) -> String {
            let path = self.file.as_deref().unwrap_or("<input>");
            format!(
                "organeyes: {path}:{}: error[{}]: {}",
                self.line, self.code, self.detail
            )
        }

        /// Machine form per errors.md (`--diagnostics jsonl`): one JSON
        /// object per line with ts/level/code/file/line/message. `file` is
        /// omitted when the error is not file-bound.
        pub fn jsonl(&self, ts: &str) -> String {
            let mut v = serde_json::json!({
                "ts": ts,
                "level": "error",
                "code": self.code,
                "line": self.line,
                "message": self.detail.clone(),
            });
            if let Some(p) = &self.file {
                v["file"] = serde_json::json!(p);
            }
            v.to_string()
        }
    }

    impl fmt::Display for NodeParseError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{}", self.human())
        }
    }

    impl std::error::Error for NodeParseError {}

    /// Strict record shape for one node line. Unknown top-level fields are
    /// rejected (`deny_unknown_fields`): a silently dropped field would
    /// break the byte-identical round-trip guarantee, so strictness is
    /// structural, not cosmetic. `layer` is `String` (not `Layer`) so a
    /// misspelled value classifies as E_VOCAB, not E_PARSE.
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct RawNode {
        id: String,
        #[serde(rename = "type")]
        node_type: String,
        label: String,
        #[serde(default)]
        layer: Option<String>,
        #[serde(default)]
        attrs: HashMap<String, serde_json::Value>,
    }

    /// Parse one node line into a `Node`. Strict per A-10: the `id` must
    /// already be a valid canonical node ID — anything the grammar rejects
    /// is E_SCHEMA, never silently canonicalized.
    ///
    /// Error classification:
    /// - `E_PARSE` — the line is not valid JSON at all.
    /// - `E_SCHEMA` — valid JSON, wrong shape: missing/mistyped field,
    ///   unknown field, invalid node ID, id/type prefix mismatch.
    /// - `E_VOCAB` — unknown `type` value, unknown `layer` value, or
    ///   non-string layer (controlled vocabularies, never coerced).
    pub fn parse_node_line(line: &str, line_no: usize) -> Result<Node, NodeParseError> {
        let raw: RawNode = match serde_json::from_str(line) {
            Ok(r) => r,
            Err(e) => {
                let detail = e.to_string().lines().next().unwrap_or_default().to_string();
                // Distinguish "not JSON" (E_PARSE) from "JSON but wrong
                // shape" (E_SCHEMA): if it parses as a bare Value, the
                // syntax is fine and the schema is the problem.
                if serde_json::from_str::<serde_json::Value>(line).is_ok() {
                    return Err(fail(line_no, E_SCHEMA, detail));
                }
                return Err(fail(line_no, E_PARSE, detail));
            }
        };

        if let Err(id_err) = super::validate_node_id(&raw.id) {
            return Err(fail(
                line_no,
                E_SCHEMA,
                format!("invalid node id '{}': {id_err}", raw.id),
            ));
        }

        let node_type = NodeType::from_str(&raw.node_type).ok_or_else(|| {
            fail(
                line_no,
                E_VOCAB,
                format!("unknown type '{}'", raw.node_type),
            )
        })?;

        if !raw.id.starts_with(node_type.id_prefix()) {
            return Err(fail(
                line_no,
                E_SCHEMA,
                format!(
                    "id '{}' does not match type prefix '{}'",
                    raw.id,
                    node_type.id_prefix()
                ),
            ));
        }

        // Layer assignment (B-05/A-12): explicit layer wins, exactly parsed,
        // never coerced. `attrs.layer` takes precedence over the top-level
        // `layer` field (matches store::ingest); absent layer defaults to
        // the type base layer.
        let layer = match raw.attrs.get("layer") {
            None => match raw.layer.as_deref() {
                None => Layer::base_for(node_type),
                Some(s) => Layer::from_str(s).ok_or_else(|| {
                    fail(line_no, E_VOCAB, format!("unknown layer '{s}'"))
                })?,
            },
            Some(v) => match v.as_str() {
                Some(s) => Layer::from_str(s).ok_or_else(|| {
                    fail(line_no, E_VOCAB, format!("unknown layer '{s}'"))
                })?,
                None => {
                    return Err(fail(
                        line_no,
                        E_VOCAB,
                        "invalid layer type (expected string)",
                    ));
                }
            },
        };

        Ok(Node {
            id: raw.id,
            node_type,
            label: raw.label,
            layer,
            attrs: raw.attrs,
        })
    }

    /// Parse a whole node-JSONL document. Blank lines are skipped but keep
    /// their 1-based numbers (errors.md). A duplicate id within one
    /// document is E_DUP, attributed to the second occurrence's line.
    pub fn parse_nodes_doc(text: &str) -> Result<Vec<Node>, NodeParseError> {
        let mut seen: HashMap<String, usize> = HashMap::new();
        let mut out = Vec::new();
        for (i, line) in text.lines().enumerate() {
            let line_no = i + 1;
            if line.trim().is_empty() {
                continue;
            }
            let node = parse_node_line(line.trim(), line_no)?;
            if let Some(&first) = seen.get(&node.id) {
                return Err(fail(
                    line_no,
                    E_DUP,
                    format!(
                        "duplicate id '{}' (first seen on line {first})",
                        node.id
                    ),
                ));
            }
            seen.insert(node.id.clone(), line_no);
            out.push(node);
        }
        Ok(out)
    }

    /// Serialize a node back to its canonical one-line JSONL form.
    /// Field order: id, type, label, layer, attrs; attrs keys sorted
    /// (`model::sorted_attrs`) so the output is deterministic.
    ///
    /// Byte-identical round-trip: for a line already in this canonical form,
    /// `serialize_node(&parse_node_line(line, 1)?) == line`. Lines in the
    /// legacy store form (layer inside `attrs`, or no layer at all) parse
    /// successfully but normalize to the canonical form — e.g. a missing
    /// layer becomes the explicit type-base layer — so re-serialization
    /// differs by exactly that normalization.
    pub fn serialize_node(node: &Node) -> String {
        // Node is a plain data struct; serialization cannot fail.
        serde_json::to_string(node).expect("Node serialization is infallible")
    }

    /// Serialize a node set as a document: one canonical line per node,
    /// LF-joined, trailing newline.
    pub fn serialize_nodes_doc(nodes: &[Node]) -> String {
        let mut out = String::new();
        for n in nodes {
            out.push_str(&serialize_node(n));
            out.push('\n');
        }
        out
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::fs;

        fn fixture(name: &str) -> String {
            fs::read_to_string(format!(
                "{}/tests/fixtures/{name}",
                env!("CARGO_MANIFEST_DIR")
            ))
            .unwrap()
        }

        /// Node lines only from a fixture: strip '#' annotations, blanks,
        /// and edge lines (which carry "from"/"to", not "id").
        fn node_lines(text: &str) -> Vec<&str> {
            text.lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with('#') && l.contains("\"id\""))
                .collect()
        }

        #[test]
        fn parses_known_answer_node_lines() {
            let text = fixture("known-answer.jsonl");
            let lines = node_lines(&text);
            assert_eq!(lines.len(), 7, "known-answer fixture node count");
            let mut ids: Vec<String> = vec![];
            for (i, line) in lines.iter().enumerate() {
                let n = parse_node_line(line, i + 1).unwrap();
                // company:a — id prefix matches declared type.
                assert!(n.id.starts_with("company:"));
                assert_eq!(n.node_type, NodeType::Company);
                // Fixture lines carry no layer: absent -> type base.
                assert_eq!(n.layer, Layer::Jurisdictional);
                ids.push(n.id);
            }
            assert!(ids.contains(&"company:a".to_string()));
            assert!(ids.contains(&"company:g".to_string()));
        }

        #[test]
        fn canonical_round_trip_is_byte_identical() {
            // Canonical form: id, type, label, layer, attrs (attrs sorted).
            let lines = [
                r#"{"id":"person:sean-jordan","type":"person","label":"Sean Jordan","layer":"human","attrs":{"apple":1,"middle":{"nested":true},"zebra":"last"}}"#,
                r#"{"id":"company:embed-ai-solutions-ltd","type":"company","label":"Embed AI Solutions Ltd","layer":"jurisdictional","attrs":{}}"#,
                r#"{"id":"company:a","type":"company","label":"Alpha Holdings","layer":"jurisdictional","attrs":{"layer":"jurisdictional"}}"#,
            ];
            for line in lines {
                let n = parse_node_line(line, 1).unwrap();
                assert_eq!(
                    serialize_node(&n),
                    line,
                    "parse->serialize must be byte-identical"
                );
                // serialize->parse->serialize is stable too.
                let n2 = parse_node_line(&serialize_node(&n), 1).unwrap();
                assert_eq!(serialize_node(&n2), line);
            }
            // Document-level round-trip.
            let nodes: Vec<Node> = lines
                .iter()
                .map(|l| parse_node_line(l, 1).unwrap())
                .collect();
            let doc = serialize_nodes_doc(&nodes);
            let back = parse_nodes_doc(&doc).unwrap();
            assert_eq!(serialize_nodes_doc(&back), doc);
            assert!(doc.ends_with('\n') && !doc.ends_with("\n\n"));
        }

        #[test]
        fn store_schema_lines_parse_and_normalize() {
            // Legacy store form: layer inside attrs, or no layer at all.
            let n = parse_node_line(
                r#"{"id":"company:a","type":"company","label":"A","attrs":{"layer":"jurisdictional"}}"#,
                1,
            )
            .unwrap();
            assert_eq!(n.layer, Layer::Jurisdictional);
            let n = parse_node_line(r#"{"id":"person:a","type":"person","label":"A"}"#, 1).unwrap();
            assert_eq!(n.layer, Layer::Human); // absent -> type base
            // Re-serialization is the canonical form (explicit top-level layer).
            assert!(serialize_node(&n).contains(r#""layer":"human""#));
        }

        #[test]
        fn malformed_lines_fail_cleanly_with_e_codes() {
            // E_PARSE: not valid JSON at all.
            let e = parse_node_line(r#"{"id":"person:a","#, 3).unwrap_err();
            assert_eq!(e.code, E_PARSE);
            assert_eq!(e.line, 3);
            // E_SCHEMA: valid JSON, missing label.
            let e = parse_node_line(r#"{"id":"person:a","type":"person"}"#, 1).unwrap_err();
            assert_eq!(e.code, E_SCHEMA);
            // E_SCHEMA: invalid node id (uppercase is not canonical as given).
            let e = parse_node_line(
                r#"{"id":"Person:Sean-Jordan","type":"person","label":"S"}"#,
                1,
            )
            .unwrap_err();
            assert_eq!(e.code, E_SCHEMA);
            assert!(e.detail.contains("invalid node id 'Person:Sean-Jordan'"));
            // E_SCHEMA: bad slug.
            let e = parse_node_line(
                r#"{"id":"person:","type":"person","label":"S"}"#,
                1,
            )
            .unwrap_err();
            assert_eq!(e.code, E_SCHEMA);
            // E_SCHEMA: id/type prefix mismatch.
            let e = parse_node_line(
                r#"{"id":"org:acme","type":"person","label":"S"}"#,
                1,
            )
            .unwrap_err();
            assert_eq!(e.code, E_SCHEMA);
            assert!(e.detail.contains("does not match type prefix 'person:'"));
            // E_SCHEMA: unknown field (strict shape).
            let e = parse_node_line(
                r#"{"id":"person:a","type":"person","label":"S","zzz":1}"#,
                1,
            )
            .unwrap_err();
            assert_eq!(e.code, E_SCHEMA);
            assert!(e.detail.contains("unknown field"));
            // E_VOCAB: unknown type.
            let e = parse_node_line(
                r#"{"id":"alien:x","type":"alien","label":"S"}"#,
                1,
            )
            .unwrap_err();
            assert_eq!(e.code, E_VOCAB);
            assert!(e.detail.contains("unknown type 'alien'"));
            // E_VOCAB: unknown layer (attrs and top-level both strict).
            for bad in [
                r#"{"id":"person:a","type":"person","label":"S","attrs":{"layer":"social"}}"#,
                r#"{"id":"person:a","type":"person","label":"S","layer":"HUMAN"}"#,
            ] {
                let e = parse_node_line(bad, 1).unwrap_err();
                assert_eq!(e.code, E_VOCAB, "for {bad}");
            }
            // E_VOCAB: non-string layer.
            let e = parse_node_line(
                r#"{"id":"person:a","type":"person","label":"S","attrs":{"layer":7}}"#,
                1,
            )
            .unwrap_err();
            assert_eq!(e.code, E_VOCAB);
            assert!(e.detail.contains("expected string"));
        }

        #[test]
        fn duplicate_ids_fail_with_e_dup_and_line_number() {
            let doc = concat!(
                "{\"id\":\"company:acme\",\"type\":\"company\",\"label\":\"A\"}\n",
                "\n", // blank line keeps its number
                "{\"id\":\"company:acme\",\"type\":\"company\",\"label\":\"A2\"}\n",
            );
            let e = parse_nodes_doc(doc).unwrap_err();
            assert_eq!(e.code, E_DUP);
            assert_eq!(e.line, 3, "blank line 2 must keep its number");
            assert!(e.detail.contains("duplicate id 'company:acme'"));
            assert!(e.detail.contains("line 1"));
        }

        #[test]
        fn top_level_layer_is_accepted_like_malformed_case_1() {
            // malformed.jsonl CASE 1 lines carry a top-level "layer" field
            // (plus "type", per the current schema); the parser must accept
            // them — dup detection owns that case. (The raw case-1 lines in
            // the fixture predate the required "type" field and fail
            // E_SCHEMA under both this parser and store::ingest; the
            // fixture's E_DUP EXPECT is stale relative to the schema.)
            let line = r#"{"id":"company:acme","type":"company","layer":"jurisdictional","label":"Acme Corp","attrs":{}}"#;
            let n = parse_node_line(line, 9).unwrap();
            assert_eq!(n.id, "company:acme");
            assert_eq!(n.layer, Layer::Jurisdictional);
        }

        #[test]
        fn human_form_matches_the_errors_md_contract() {
            let e = fail(41, E_DUP, "duplicate id 'acme-corp'").with_file("data/nodes.jsonl");
            assert_eq!(
                e.human(),
                "organeyes: data/nodes.jsonl:41: error[E_DUP]: duplicate id 'acme-corp'"
            );
            let e = fail(7, E_PARSE, "expected value at line 1 column 1");
            assert_eq!(
                e.human(),
                "organeyes: <input>:7: error[E_PARSE]: expected value at line 1 column 1"
            );
        }

        #[test]
        fn jsonl_diagnostic_object_matches_the_machine_form() {
            let e = fail(41, E_DUP, "duplicate id 'acme-corp'").with_file("data/nodes.jsonl");
            let v: serde_json::Value =
                serde_json::from_str(&e.jsonl("2026-10-10T19:00:00Z")).unwrap();
            assert_eq!(v["ts"], "2026-10-10T19:00:00Z");
            assert_eq!(v["level"], "error");
            assert_eq!(v["code"], "E_DUP");
            assert_eq!(v["file"], "data/nodes.jsonl");
            assert_eq!(v["line"], 41);
            assert_eq!(v["message"], "duplicate id 'acme-corp'");
            // file omitted when not file-bound.
            let v: serde_json::Value =
                serde_json::from_str(&fail(1, E_PARSE, "x").jsonl("t")).unwrap();
            assert!(v.get("file").is_none());
        }
    }
}
