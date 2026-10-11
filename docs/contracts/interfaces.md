# Frozen shared module interfaces — OrganEyes

Work order A-17. Prerequisites: A-10, A-11, A-12, A-13, A-14, A-15, A-16.

## FREEZE NOTICE

**Frozen against `organeyes` version `0.1.0` (Cargo.toml), signed 2026-10-10.**

Every public item below is the exact signature as it exists in `src/` at
freeze time. Later workstreams build *against* this freeze: they may call
these signatures, never re-specify them. Any deviation — rename, signature
change, semantic change, new required parameter, changed enum variant or
const entry — requires an **RFC amendment** to this document, not silent
drift. Additive, strictly-optional items (new `pub` functions with defaulted
behavior) are permitted only if they leave every frozen signature intact;
debatable cases go through the amendment process anyway.

## 1. `model` (src/model.rs)

```rust
pub enum NodeType { Person, Product, Company, Finding, Channel, ContactPoint }
impl NodeType {
    pub fn from_str(s: &str) -> Option<Self>
    pub fn id_prefix(self) -> &'static str
}

pub enum Confidence { Confirmed, Likely, Plausible, Argued, Speculative, Unverified }
impl Confidence {
    pub fn from_str(s: &str) -> Option<Self>
}
impl std::fmt::Display for Confidence

pub const RELATIONS: &[&str]            // 26 controlled relations, ingest-rejected otherwise
pub const FINDING_LINK_RELS: &[&str]   // ["supports", "amplifies", "evidences", "questions"]
pub const TERMINAL_RELS: &[&str]       // ["has_finding", "owns", "operates", "leads", "founded"]
pub fn is_relation(rel: &str) -> bool

pub enum Layer { Human, Technical, Jurisdictional, Market }
impl Layer {
    pub fn from_str(s: &str) -> Option<Self>
    pub fn base_for(node_type: NodeType) -> Self
    pub fn color(self) -> &'static str
    pub fn all() -> [Layer; 4]
}
impl std::fmt::Display for Layer

pub struct Node {
    pub id: String,
    pub node_type: NodeType,   // serialized as "type"
    pub label: String,
    pub layer: Layer,
    pub attrs: HashMap<String, serde_json::Value>,
}
impl Node {
    pub fn declared_confidence(&self) -> Option<Confidence>
}

pub struct Edge {
    pub from: String,
    pub to: String,
    pub rel: String,
    pub attrs: HashMap<String, serde_json::Value>,
}
impl Edge {
    pub fn confidence(&self) -> Confidence   // missing/unparseable degrades to Unverified
    pub fn source(&self) -> &str            // defaults to "unknown"
}
```

Semantics frozen: `Confidence` ordering is `Confirmed < Likely < Plausible <
Argued < Speculative < Unverified` (strongest first, `PartialOrd`/`Ord`
derived). `NodeType::id_prefix` values: `"person:"`, `"product:"`,
`"company:"`, `"finding:"`, `"channel:"`, `"contact_point:"`.

## 2. `store` (src/store.rs)

```rust
pub struct GraphStore {
    pub nodes: HashMap<String, Node>,
    pub edges: Vec<Edge>,
    // private: out_adj, in_adj (serde skipped)
}
impl GraphStore {
    pub fn new() -> Self
    /// Boundary-validated ingest from JSONL files (unique ids, type:slug
    /// convention, controlled vocabulary, endpoints exist).
    pub fn ingest(nodes_path: &Path, edges_path: &Path) -> Result<Self>
    /// Rebuild adjacency after deserialization.
    pub fn rebuild_index(&mut self)
    pub fn node(&self, id: &str) -> Option<&Node>
    pub fn out_edges(&self, id: &str) -> Vec<&Edge>
    pub fn in_edges(&self, id: &str) -> Vec<&Edge>
    /// Confidence histogram over edges.
    pub fn confidence_histogram(&self) -> HashMap<Confidence, usize>
}
```

Semantics frozen: ingest rejects unknown relations ("controlled vocabulary"),
dangling endpoints, and id-prefix mismatches. Finding-layer inheritance:
a finding with no explicit `attrs.layer` takes the layer of its
lexicographically-first `has_finding` source.

## 3. `query` (src/query.rs)

```rust
pub struct Hop {
    pub from: String,
    pub rel: String,
    pub to: String,
    pub confidence: Confidence,
}
pub struct Path { pub hops: Vec<Hop> }
impl Path {
    /// Weakest (max-ordered) confidence on the path.
    pub fn weakest(&self) -> Confidence
}

/// BFS reachability over outgoing edges. `rels: None` = all relations.
/// `max_depth`: hop limit (0 = start node only). Returns (node_id, depth)
/// in deterministic sorted order.
pub fn reachable(
    store: &GraphStore,
    start: &str,
    rels: Option<&HashSet<String>>,
    max_depth: usize,
) -> Vec<(String, usize)>

/// Bidirectional neighborhood (blast radius). Deterministic sorted order.
pub fn neighborhood(store: &GraphStore, center: &str, max_depth: usize) -> Vec<(String, usize)>

/// Leverage chains ending at `target`: simple paths of length >= 1 whose
/// internal hops use FINDING_LINK_RELS and whose final hop is a terminal
/// relation (forward TERMINAL_RELS, or reversed `has_finding` rendered
/// "has_finding~"). Ordered by (weakest confidence, path length,
/// lexicographic hops).
pub fn leverage_chains(store: &GraphStore, target: &str, max_depth: usize) -> Vec<Path>

pub fn format_path(p: &Path) -> String

/// Every edge with confidence below (worse than) `threshold`, ordered by
/// severity then (from, to, rel).
pub fn diligence_gaps(store: &GraphStore, threshold: Confidence) -> Vec<&Edge>
```

## 4. `analytics` (src/analytics.rs)

```rust
/// Brandes betweenness, directed, unweighted. Returns (node_id, score)
/// sorted by descending score, then id.
pub fn betweenness(store: &GraphStore) -> Vec<(String, f64)>

/// Tarjan articulation points on the undirected skeleton — frictions /
/// single points of failure. Deterministic sorted order.
pub fn cut_vertices(store: &GraphStore) -> Vec<String>

/// Articulation points restricted to one layer's induced subgraph.
pub fn layer_cut_vertices(store: &GraphStore, layer: Layer) -> Vec<String>

/// Shortest directed path (BFS): node sequence, or None if unreachable.
pub fn shortest_path(store: &GraphStore, from: &str, to: &str) -> Option<Vec<String>>

/// Nodes on a layer, deterministically ordered.
pub fn layer_nodes(store: &GraphStore, layer: Layer) -> Vec<String>
```

## 5. `board` (src/board.rs)

```rust
/// Render the store as one self-contained HTML file (inline SVG, no external
/// assets, no network). `verdicts` are claim verdicts rendered as badges;
/// `graph_digest` is the input graph's content address. Nodes are pieces
/// colored by layer; edges are routes colored by relationship, dashed when
/// confidence is below Confirmed.
pub fn render_board(
    store: &GraphStore,
    title: &str,
    verdicts: &[AnalyticVerdict],
    graph_digest: &str,
) -> String
```

Semantics frozen: the board asserts only sourced facts; labels are
HTML-escaped; the verdict panel shows `UNKNOWN` ("no analytics run —
insufficient graph") when `verdicts` is empty.

## 6. `finding_log` (src/finding_log.rs)

```rust
pub enum LogKind {
    Finding,
    FixVerification { claim: String, proof: String, class_scope: String },
    Reversal { supersedes_seq: u64, old_claim: String, evidence: String, new_claim: String },
}
impl Default for LogKind   // defaults to Finding

pub struct LogEntry {
    pub seq: u64,
    pub ts_utc: String,   // UTC ISO-8601, set at append time
    pub actor: String,
    pub text: String,
    pub kind: LogKind,
    pub prev_hash: String,
    pub hash: String,
}

pub struct FindingLog { pub entries: Vec<LogEntry> }
impl FindingLog {
    pub fn new() -> Self
    /// Append a finding. Returns the new entry's sequence number.
    pub fn append(&mut self, actor: &str, text: &str) -> Result<u64>
    /// Append any kind. A reversal naming a nonexistent seq is rejected.
    pub fn append_kind(&mut self, actor: &str, text: &str, kind: LogKind) -> Result<u64>
    /// Verify the whole hash chain. Err names the first broken seq.
    pub fn verify(&self) -> Result<()>
}
```

Semantics frozen: hash material is `prev_hash || seq(be) || ts_utc || actor
|| text || kind_json`, SHA-256, hex; genesis prev_hash is `"GENESIS"`;
`FixVerification.class_scope` defaults to `"instance-only"`. Entries are
never mutated in place.

## 7. `judge` (src/judge.rs)

```rust
pub struct HypothesisScore {
    /// 0.0 (refuted) .. 1.0 (established); -1.0 = "cannot score".
    pub score: f64,
    pub verdict: String,
    pub basis: String,
    pub judge: String,
}

/// The judgment boundary. The deterministic core never calls this trait.
pub trait Judge {
    fn name(&self) -> &str;
    /// Judgment point 1: score a hypothesis against caller-supplied evidence.
    fn score_hypothesis(&self, hypothesis: &str, evidence: &str) -> Result<HypothesisScore>;
    /// Judgment point 2: render prose from caller-supplied facts.
    fn write_brief(&self, subject: &str, facts: &str) -> Result<String>;
}

pub struct NullJudge;                 // deterministic: support-ratio scoring, declines on no evidence
impl Judge for NullJudge

pub enum Provider { Groq, DeepSeek }
pub struct ProviderJudge { /* private provider */ }
impl ProviderJudge {
    pub fn new(name: &str) -> Result<Self>   // "groq" | "deepseek"; else Err
}
impl Judge for ProviderJudge          // shells to the provider skill CLI

/// Build the judge for a CLI flag: "none" (default), "groq", "deepseek".
pub fn judge_from_flag(flag: &str) -> Result<Box<dyn Judge>>
```

Semantics frozen: exactly two judgment points exist; the core
(`model`, `store`, `query`, `finding_log`) never consults the trait;
`NullJudge::score_hypothesis` returns `-1.0`/`"cannot score: no supporting
or questioning links in evidence"` when no scored relations are found, and
`"supported" / "mixed" / "weak"` at thresholds `>= 0.8 / >= 0.5 / else`.

## Amendment process

1. Open an RFC amendment naming the frozen signature(s) affected.
2. Change code and this document together — never one without the other.
3. Re-run the full test suite; all green is the gate.
4. Record the amendment in the finding log (`FixVerification`, instance-only
   until a re-attack signs off on the class).

*Frozen 2026-10-10 by lane organeyes-a-17-freeze-interfaces, wave organeyes-w7.*
