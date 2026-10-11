//! Deterministic entity-graph store.
//!
//! Ingest validates everything at the boundary: unique ids, `type:slug`
//! id convention, controlled relationship vocabulary, edge endpoints that
//! exist. After ingest, the store is a closed, queryable world — the core
//! never guesses, never fetches, never hallucinates.

use crate::model::{Confidence, Edge, Layer, Node, NodeType, RELATIONS};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GraphStore {
    pub nodes: HashMap<String, Node>,
    pub edges: Vec<Edge>,
    /// Adjacency: from_id -> indices into `edges`.
    #[serde(skip)]
    out_adj: HashMap<String, Vec<usize>>,
    /// Reverse adjacency: to_id -> indices into `edges`.
    #[serde(skip)]
    in_adj: HashMap<String, Vec<usize>>,
}

/// Strict layer parser per `docs/contracts/layers.md` (B-05).
///
/// Matching is exact and case-sensitive on the four canonical strings.
/// Anything else is a parse error — the contract forbids coercion,
/// guessing, or defaulting (silent coercion is how a neutral map starts
/// taking sides). The offending value is reported verbatim in the error.
pub fn parse_layer(s: &str) -> Result<Layer> {
    match s {
        "human" => Ok(Layer::Human),
        "technical" => Ok(Layer::Technical),
        "jurisdictional" => Ok(Layer::Jurisdictional),
        "market" => Ok(Layer::Market),
        _ => anyhow::bail!("unknown layer '{}' [E_VOCAB]", s),
    }
}

/// Strict relationship parser per `docs/contracts/relationships.md` (B-06).
///
/// Matching is exact against the closed 26-value vocabulary (`RELATIONS`):
/// lowercase `snake_case`, no whitespace trimming, no case folding.
/// Anything else is an `E_VOCAB` parse error — the offending value is
/// reported verbatim (see relationships.md §5). Returns the canonical
/// `&'static str` slice, so ingest validates and canonicalizes in one pass.
/// The vocabulary itself stays the single source of truth in model.rs;
/// this parser is the store-boundary gate.
pub fn parse_relationship(s: &str) -> Result<&'static str> {
    RELATIONS
        .iter()
        .find(|&&rel| rel == s)
        .copied()
        .ok_or_else(|| anyhow::anyhow!("unknown relationship '{s}' [E_VOCAB]"))
}

impl GraphStore {
    pub fn new() -> Self {
        GraphStore::default()
    }

    /// Ingest nodes + edges from JSONL files, validating at the boundary.
    pub fn ingest(nodes_path: &Path, edges_path: &Path) -> Result<Self> {
        let mut store = GraphStore::new();

        let nodes_text = fs::read_to_string(nodes_path)
            .with_context(|| format!("reading nodes file {}", nodes_path.display()))?;
        for (i, line) in nodes_text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let raw: RawNode = serde_json::from_str(line)
                .with_context(|| format!("parsing node line {}", i + 1))?;
            let node_type = NodeType::from_str(&raw.node_type).with_context(|| {
                format!("node line {}: unknown type '{}'", i + 1, raw.node_type)
            })?;
            if !raw.id.starts_with(node_type.id_prefix()) {
                anyhow::bail!(
                    "node line {}: id '{}' does not match type prefix '{}'",
                    i + 1,
                    raw.id,
                    node_type.id_prefix()
                );
            }
            if store.nodes.contains_key(&raw.id) {
                anyhow::bail!("node line {}: duplicate id '{}'", i + 1, raw.id);
            }
            // Layer assignment (B-05, strict per docs/contracts/layers.md):
            // explicit attrs.layer is parsed exactly — unknown strings are
            // ingest errors with the 1-based line number (supersedes the old
            // silent-fallback drift). Absent layer defaults to the type base.
            let layer = match raw.attrs.get("layer") {
                None => Layer::base_for(node_type),
                Some(v) => match v.as_str() {
                    Some(s) => parse_layer(s)
                        .with_context(|| format!("node line {}", i + 1))?,
                    None => anyhow::bail!(
                        "node line {}: invalid layer type (expected string) [E_VOCAB]",
                        i + 1
                    ),
                },
            };
            store.nodes.insert(
                raw.id.clone(),
                Node {
                    id: raw.id,
                    node_type,
                    label: raw.label,
                    layer,
                    attrs: raw.attrs,
                },
            );
        }

        let edges_text = fs::read_to_string(edges_path)
            .with_context(|| format!("reading edges file {}", edges_path.display()))?;
        for (i, line) in edges_text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let mut edge: Edge = serde_json::from_str(line)
                .with_context(|| format!("parsing edge line {}", i + 1))?;
            // B-06: rel validated through the strict relationship parser —
            // exact match on the closed 26-value vocabulary. Unknown rels
            // are E_VOCAB ingest errors with the 1-based line number, and
            // the canonical form is re-canonicalized onto the edge.
            let rel = parse_relationship(&edge.rel)
                .with_context(|| format!("edge line {}", i + 1))?;
            edge.rel = rel.to_string();
            if !store.nodes.contains_key(&edge.from) {
                anyhow::bail!("edge line {}: unknown endpoint '{}'", i + 1, edge.from);
            }
            if !store.nodes.contains_key(&edge.to) {
                anyhow::bail!("edge line {}: unknown endpoint '{}'", i + 1, edge.to);
            }
            // A-11: one edge per (from, rel, to) triple — the triple is the
            // identity. A second record asserting the same triple does NOT
            // create a new edge; it appends to the existing edge's source
            // attributions (B-03). (from_parts is the test-only backdoor and
            // keeps raw multiplicity for adversarial tests.)
            if let Some(existing) = store.edges.iter_mut().find(|e| e.id == edge.id) {
                existing.sources.extend(edge.sources);
            } else {
                store.add_edge(edge);
            }
        }

        // Finding-layer inheritance: a finding with no explicit layer takes
        // the layer of its lexicographically-first `has_finding` source.
        store.resolve_finding_layers();

        Ok(store)
    }

    /// Assign inherited layers to finding nodes lacking an explicit one.
    /// Deterministic: sources sorted, first wins.
    fn resolve_finding_layers(&mut self) {
        // Collect first to avoid borrow issues.
        let mut updates: Vec<(String, Layer)> = vec![];
        let mut finding_ids: Vec<String> = self
            .nodes
            .iter()
            .filter(|(_, n)| {
                n.node_type == NodeType::Finding
                    && n.attrs.get("layer").and_then(|v| v.as_str()).is_none()
            })
            .map(|(id, _)| id.clone())
            .collect();
        finding_ids.sort();
        for fid in finding_ids {
            let mut sources: Vec<&str> = self
                .in_edges(&fid)
                .iter()
                .filter(|e| e.rel == "has_finding")
                .map(|e| e.from.as_str())
                .collect();
            sources.sort();
            if let Some(src) = sources.first() {
                if let Some(src_node) = self.nodes.get(*src) {
                    let layer = src_node.layer;
                    updates.push((fid, layer));
                }
            }
        }
        for (fid, layer) in updates {
            if let Some(n) = self.nodes.get_mut(&fid) {
                n.layer = layer;
            }
        }
    }

    fn add_edge(&mut self, edge: Edge) {
        let idx = self.edges.len();
        self.out_adj.entry(edge.from.clone()).or_default().push(idx);
        self.in_adj.entry(edge.to.clone()).or_default().push(idx);
        self.edges.push(edge);
    }

    /// Rebuild adjacency after deserialization (adjacency is not serialized).
    pub fn rebuild_index(&mut self) {
        self.out_adj.clear();
        self.in_adj.clear();
        for (idx, e) in self.edges.iter().enumerate() {
            self.out_adj.entry(e.from.clone()).or_default().push(idx);
            self.in_adj.entry(e.to.clone()).or_default().push(idx);
        }
    }

    pub fn node(&self, id: &str) -> Option<&Node> {
        self.nodes.get(id)
    }

    pub fn out_edges(&self, id: &str) -> Vec<&Edge> {
        self.out_adj
            .get(id)
            .map(|v| v.iter().map(|&i| &self.edges[i]).collect())
            .unwrap_or_default()
    }

    pub fn in_edges(&self, id: &str) -> Vec<&Edge> {
        self.in_adj
            .get(id)
            .map(|v| v.iter().map(|&i| &self.edges[i]).collect())
            .unwrap_or_default()
    }

    /// Confidence histogram over edges: how much of the graph is proven.
    pub fn confidence_histogram(&self) -> HashMap<Confidence, usize> {
        let mut h = HashMap::new();
        for e in &self.edges {
            *h.entry(e.confidence()).or_insert(0) += 1;
        }
        h
    }

    /// Soft structural warnings: duplicate edges (multiplicity is not
    /// redundancy — a cut vertex masked by duplicated edges is still a
    /// cut vertex) and self-loops. Ingest allows these through (they are
    /// not invalid); this is the named consumer that surfaces them, so
    /// the detector is not a tripwire without a consumer (audit R-6).
    pub fn soft_warnings(&self) -> Vec<String> {
        let mut warns = vec![];
        let mut seen: HashSet<(String, String, String)> = HashSet::new();
        for e in &self.edges {
            let key = (e.from.clone(), e.to.clone(), e.rel.clone());
            if !seen.insert(key) {
                warns.push(format!(
                    "duplicate edge {} -[{}]-> {} (multiplicity is not redundancy)",
                    e.from, e.rel, e.to
                ));
            }
            if e.from == e.to {
                warns.push(format!("self-loop on {} (rel {})", e.from, e.rel));
            }
        }
        warns
    }

    /// Serialize the store as panopticon-schema JSONL:
    /// nodes `{"id","type","label","attrs"}` and edges
    /// `{"from","to","rel","sources","attrs"}`. Deterministic order (sorted).
    /// Round-trips through `ingest` with an identical graph digest —
    /// OrganEyes is the agency graph's mapping substrate, and the agency
    /// graph already speaks this schema.
    pub fn to_panopticon(&self) -> (String, String) {
        let mut ids: Vec<&String> = self.nodes.keys().collect();
        ids.sort();
        let mut nodes_text = String::new();
        for id in ids {
            let n = &self.nodes[id.as_str()];
            let line = serde_json::to_string(&serde_json::json!({
                "id": n.id,
                "type": n.node_type,
                "label": n.label,
                "attrs": n.attrs,
            }))
            .unwrap_or_default();
            nodes_text.push_str(&line);
            nodes_text.push('\n');
        }
        let mut edges: Vec<&Edge> = self.edges.iter().collect();
        edges.sort_by(|a, b| {
            a.from
                .cmp(&b.from)
                .then(a.to.cmp(&b.to))
                .then(a.rel.cmp(&b.rel))
        });
        let mut edges_text = String::new();
        for e in edges {
            let line = serde_json::to_string(&serde_json::json!({
                "from": e.from,
                "to": e.to,
                "rel": e.rel,
                "sources": e.sources,
                "attrs": e.attrs,
            }))
            .unwrap_or_default();
            edges_text.push_str(&line);
            edges_text.push('\n');
        }
        (nodes_text, edges_text)
    }

    #[cfg(test)]
    pub fn from_parts(nodes: Vec<Node>, edges: Vec<Edge>) -> Self {
        // Test-only: production ingest goes through `ingest` (boundary
        // validation). Rebuilds the index and resolves finding layers so
        // analytics behave identically to an ingested store.
        let mut store = GraphStore::new();
        for n in nodes {
            store.nodes.insert(n.id.clone(), n);
        }
        for e in edges {
            store.add_edge(e);
        }
        store.resolve_finding_layers();
        store
    }
}

/// Work-order done-state gate for B-06: this test sits at module level so
/// the exact done-state filter `cargo test store::relationship_parse`
/// resolves to it (a `mod tests` nesting would only match as
/// `store::tests::relationship_parse`).
#[cfg(test)]
#[test]
fn relationship_parse() {
    // Every entry in the closed 26-value vocabulary (relationships.md,
    // seeded from the A-09 graph census) parses to its canonical form.
    assert_eq!(crate::model::RELATIONS.len(), 26);
    for &r in crate::model::RELATIONS {
        assert_eq!(parse_relationship(r).unwrap(), r, "vocab entry {r:?}");
    }
    // Matching is exact: whitespace, case, suffixes, separators and the
    // empty string are all rejected as E_VOCAB, reported verbatim.
    for bad in [
        " Owns", "Owns", "OWNS", "owns ", " owns", "owns_x", "", "mindmelds", "invested-in",
        "hasfinding", "has-finding",
    ] {
        let err = parse_relationship(bad).unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains(&format!("unknown relationship '{bad}'")),
            "bad input {bad:?} gave: {msg}"
        );
        assert!(msg.contains("[E_VOCAB]"), "bad input {bad:?} gave: {msg}");
    }
}

#[derive(Debug, Deserialize)]
struct RawNode {
    id: String,
    #[serde(rename = "type")]
    node_type: String,
    label: String,
    #[serde(default)]
    attrs: HashMap<String, serde_json::Value>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn rejects_unknown_relation() {
        let dir = std::env::temp_dir().join("orgmap-test-1");
        let _ = fs::create_dir_all(&dir);
        let np = dir.join("n.jsonl");
        let ep = dir.join("e.jsonl");
        let mut f = fs::File::create(&np).unwrap();
        writeln!(
            f,
            "{{\"id\":\"person:a\",\"type\":\"person\",\"label\":\"A\"}}"
        )
        .unwrap();
        writeln!(
            f,
            "{{\"id\":\"person:b\",\"type\":\"person\",\"label\":\"B\"}}"
        )
        .unwrap();
        let mut f = fs::File::create(&ep).unwrap();
        writeln!(
            f,
            "{{\"from\":\"person:a\",\"to\":\"person:b\",\"rel\":\"mindmelds\",\"sources\":[{{\"report_path\":\"fixtures/edge.md\",\"claim_ref\":\"fixtures#E-001\",\"retrieved_at\":\"2026-10-10\"}}]}}"
        )
        .unwrap();
        let err = GraphStore::ingest(&np, &ep).unwrap_err();
        // B-02: rejection moved from ingest to edge construction; the
        // diagnostic is the canonical E_VOCAB form (relationships.md).
        // anyhow's Display shows only the outer context — Debug carries the
        // cause chain.
        assert!(format!("{err:?}").contains("unknown relationship 'mindmelds'"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_dangling_endpoint() {
        let dir = std::env::temp_dir().join("orgmap-test-2");
        let _ = fs::create_dir_all(&dir);
        let np = dir.join("n.jsonl");
        let ep = dir.join("e.jsonl");
        let mut f = fs::File::create(&np).unwrap();
        writeln!(
            f,
            "{{\"id\":\"person:a\",\"type\":\"person\",\"label\":\"A\"}}"
        )
        .unwrap();
        let mut f = fs::File::create(&ep).unwrap();
        writeln!(
            f,
            "{{\"from\":\"person:a\",\"to\":\"person:ghost\",\"rel\":\"owns\",\"sources\":[{{\"report_path\":\"fixtures/edge.md\",\"claim_ref\":\"fixtures#E-001\",\"retrieved_at\":\"2026-10-10\"}}]}}"
        )
        .unwrap();
        let err = GraphStore::ingest(&np, &ep).unwrap_err();
        assert!(err.to_string().contains("unknown endpoint"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_id_prefix_mismatch() {
        let dir = std::env::temp_dir().join("orgmap-test-3");
        let _ = fs::create_dir_all(&dir);
        let np = dir.join("n.jsonl");
        let ep = dir.join("e.jsonl");
        let mut f = fs::File::create(&np).unwrap();
        writeln!(
            f,
            "{{\"id\":\"product:a\",\"type\":\"person\",\"label\":\"A\"}}"
        )
        .unwrap();
        fs::File::create(&ep).unwrap();
        let err = GraphStore::ingest(&np, &ep).unwrap_err();
        assert!(err.to_string().contains("does not match type prefix"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn adjacency_roundtrip() {
        let dir = std::env::temp_dir().join("orgmap-test-4");
        let _ = fs::create_dir_all(&dir);
        let np = dir.join("n.jsonl");
        let ep = dir.join("e.jsonl");
        let mut f = fs::File::create(&np).unwrap();
        writeln!(
            f,
            "{{\"id\":\"person:a\",\"type\":\"person\",\"label\":\"A\"}}"
        )
        .unwrap();
        writeln!(
            f,
            "{{\"id\":\"company:c\",\"type\":\"company\",\"label\":\"C\"}}"
        )
        .unwrap();
        let mut f = fs::File::create(&ep).unwrap();
        writeln!(
            f,
            "{{\"from\":\"person:a\",\"to\":\"company:c\",\"rel\":\"owns\",\"sources\":[{{\"report_path\":\"fixtures/edge.md\",\"claim_ref\":\"fixtures#E-001\",\"retrieved_at\":\"2026-10-10\"}}],\"attrs\":{{\"confidence\":\"confirmed\"}}}}"
        )
        .unwrap();
        let s = GraphStore::ingest(&np, &ep).unwrap();
        assert_eq!(s.out_edges("person:a").len(), 1);
        assert_eq!(s.in_edges("company:c").len(), 1);
        // serialize -> deserialize -> rebuild index
        let json = serde_json::to_string(&s).unwrap();
        let mut s2: GraphStore = serde_json::from_str(&json).unwrap();
        s2.rebuild_index();
        assert_eq!(s2.out_edges("person:a").len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn panopticon_export_roundtrips_with_same_digest() {
        use crate::digest::graph_digest;
        let dir = std::env::temp_dir().join("orgmap-test-5");
        let _ = fs::create_dir_all(&dir);
        let mut attrs = HashMap::new();
        attrs.insert(
            "confidence".to_string(),
            serde_json::Value::String("confirmed".to_string()),
        );
        let s = GraphStore::from_parts(
            vec![
                Node {
                    id: "person:a".into(),
                    node_type: NodeType::Person,
                    label: "A".into(),
                    layer: Layer::Human,
                    attrs: HashMap::new(),
                },
                Node {
                    id: "company:c".into(),
                    node_type: NodeType::Company,
                    label: "C".into(),
                    layer: Layer::Jurisdictional,
                    attrs: HashMap::new(),
                },
            ],
            // B-02: Edge IDs are derived by the constructor from the triple.
            vec![Edge::new("person:a", "owns", "company:c")
                .unwrap()
                .with_sources(vec![crate::model::source::SourceRef::fixture()])
                .with_attrs(attrs)],
        );
        let (nt, et) = s.to_panopticon();
        // panopticon schema shape
        let n0: serde_json::Value = serde_json::from_str(nt.lines().next().unwrap()).unwrap();
        assert!(n0.get("id").is_some() && n0.get("type").is_some());
        assert!(n0.get("label").is_some() && n0.get("attrs").is_some());
        let e0: serde_json::Value = serde_json::from_str(et.lines().next().unwrap()).unwrap();
        assert!(e0.get("from").is_some() && e0.get("to").is_some());
        assert!(e0.get("rel").is_some() && e0.get("attrs").is_some());
        // round-trip: write, re-ingest, digests must match
        let np = dir.join("n.jsonl");
        let ep = dir.join("e.jsonl");
        fs::write(&np, &nt).unwrap();
        fs::write(&ep, &et).unwrap();
        let s2 = GraphStore::ingest(&np, &ep).unwrap();
        assert_eq!(graph_digest(&s), graph_digest(&s2));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn layer_parse() {
        // canonical four: exact match only
        assert_eq!(parse_layer("human").unwrap(), Layer::Human);
        assert_eq!(parse_layer("technical").unwrap(), Layer::Technical);
        assert_eq!(
            parse_layer("jurisdictional").unwrap(),
            Layer::Jurisdictional
        );
        assert_eq!(parse_layer("market").unwrap(), Layer::Market);
        // rejects: wrong case, surrounding whitespace, empty, unknown —
        // offending value reported verbatim (layers.md §3)
        for bad in ["HUMAN", "Human", "human ", " human", "", "social"] {
            let err = parse_layer(bad).unwrap_err();
            assert!(
                err.to_string().contains(&format!("unknown layer '{}'", bad)),
                "bad input {:?} gave: {}",
                bad,
                err
            );
        }
        // ingest: unknown attrs.layer is an error with the 1-based line number
        let dir = std::env::temp_dir().join("orgmap-test-layer");
        let _ = fs::create_dir_all(&dir);
        let np = dir.join("n.jsonl");
        let ep = dir.join("e.jsonl");
        let mut f = fs::File::create(&np).unwrap();
        writeln!(
            f,
            "{{\"id\":\"person:a\",\"type\":\"person\",\"label\":\"A\"}}"
        )
        .unwrap();
        writeln!(
            f,
            "{{\"id\":\"person:b\",\"type\":\"person\",\"label\":\"B\",\"sources\":[{{\"report_path\":\"fixtures/edge.md\",\"claim_ref\":\"fixtures#E-001\",\"retrieved_at\":\"2026-10-10\"}}],\"attrs\":{{\"layer\":\"social\"}}}}"
        )
        .unwrap();
        fs::File::create(&ep).unwrap();
        let err = GraphStore::ingest(&np, &ep).unwrap_err();
        let msg = format!("{err:#}");
        assert!(msg.contains("node line 2"), "got: {msg}");
        assert!(msg.contains("unknown layer 'social'"), "got: {msg}");
        // non-string layer is an error too (invalid_layer_type)
        let mut f = fs::File::create(&np).unwrap();
        writeln!(
            f,
            "{{\"id\":\"person:a\",\"type\":\"person\",\"label\":\"A\",\"sources\":[{{\"report_path\":\"fixtures/edge.md\",\"claim_ref\":\"fixtures#E-001\",\"retrieved_at\":\"2026-10-10\"}}],\"attrs\":{{\"layer\":null}}}}"
        )
        .unwrap();
        let err = GraphStore::ingest(&np, &ep).unwrap_err();
        assert!(
            err.to_string().contains("invalid layer type"),
            "got: {err}"
        );
        // absent layer still falls back to the type base (not an error)
        let mut f = fs::File::create(&np).unwrap();
        writeln!(
            f,
            "{{\"id\":\"person:a\",\"type\":\"person\",\"label\":\"A\"}}"
        )
        .unwrap();
        let s = GraphStore::ingest(&np, &ep).unwrap();
        assert_eq!(s.node("person:a").unwrap().layer, Layer::Human);
        let _ = fs::remove_dir_all(&dir);
    }
}
