//! Claim verdicts on every analytic output (audit R-4).
//!
//! The loop accumulated silent unknown-debt: analytics rendered numbers
//! with no statement of what backs them. Every analytic output now carries
//! an explicit verdict:
//!
//! - SOURCED — backed by confirmed/likely nodes and edges.
//! - INFERRED — derived by a named algorithm over weaker structure.
//! - UNKNOWN — insufficient graph to make the claim at all.
//!
//! Rendered on the HTML board as badges. The verdict is part of the
//! analytic's honesty, not a fix for the analytic.

use crate::analytics::betweenness;
use crate::model::{Confidence, Edge};
use crate::store::GraphStore;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fmt;

/// Explicit claim verdict for one analytic output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ClaimVerdict {
    Sourced,
    Inferred,
    Unknown,
}

impl fmt::Display for ClaimVerdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ClaimVerdict::Sourced => write!(f, "SOURCED"),
            ClaimVerdict::Inferred => write!(f, "INFERRED"),
            ClaimVerdict::Unknown => write!(f, "UNKNOWN"),
        }
    }
}

impl ClaimVerdict {
    /// Badge color for the board view.
    pub fn badge_color(self) -> &'static str {
        match self {
            ClaimVerdict::Sourced => "#2e7d32",
            ClaimVerdict::Inferred => "#b7791f",
            ClaimVerdict::Unknown => "#616161",
        }
    }
}

/// One analytic claim with its verdict and the reason for the verdict.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyticVerdict {
    pub analytic: String,
    pub subject: String,
    pub verdict: ClaimVerdict,
    pub reason: String,
}

/// Verdict over the edge set an analytic claim rests on.
/// Empty edge set -> UNKNOWN (insufficient graph). All confirmed/likely ->
/// SOURCED. Mixed -> INFERRED. No confirmed/likely at all -> UNKNOWN
/// (structure exists, but nothing in it is sourced enough to carry a claim).
pub fn verdict_for_edges(algorithm: &str, edges: &[&Edge]) -> (ClaimVerdict, String) {
    if edges.is_empty() {
        return (
            ClaimVerdict::Unknown,
            format!("{algorithm}: insufficient graph — no structure to analyze"),
        );
    }
    let sourced = edges
        .iter()
        .filter(|e| matches!(e.confidence(), Confidence::Confirmed | Confidence::Likely))
        .count();
    if sourced == edges.len() {
        (
            ClaimVerdict::Sourced,
            format!(
                "{algorithm}: all {} supporting edges confirmed/likely",
                edges.len()
            ),
        )
    } else if sourced == 0 {
        (
            ClaimVerdict::Unknown,
            format!(
                "{algorithm}: none of the {} supporting edges are confirmed/likely — insufficient to source the claim",
                edges.len()
            ),
        )
    } else {
        (
            ClaimVerdict::Inferred,
            format!(
                "{algorithm}: derived over mixed evidence ({sourced}/{} edges confirmed/likely)",
                edges.len()
            ),
        )
    }
}

/// Edges incident to a node (in + out), deduplicated by index.
fn incident_edges<'a>(store: &'a GraphStore, id: &str) -> Vec<&'a Edge> {
    let mut out: Vec<&Edge> = store.out_edges(id);
    out.extend(store.in_edges(id));
    out.sort_by(|a, b| {
        a.from
            .cmp(&b.from)
            .then(a.to.cmp(&b.to))
            .then(a.rel.cmp(&b.rel))
    });
    out.dedup_by(|a, b| a.from == b.from && a.to == b.to && a.rel == b.rel);
    out
}

/// Leverage verdicts: top-N nodes by betweenness, each with a verdict over
/// its incident edges.
pub fn leverage_verdicts(store: &GraphStore, top: usize) -> Vec<AnalyticVerdict> {
    betweenness(store)
        .into_iter()
        .take(top)
        .map(|(id, score)| {
            let edges = incident_edges(store, &id);
            let (verdict, reason) = verdict_for_edges("betweenness", &edges);
            AnalyticVerdict {
                analytic: "betweenness".to_string(),
                subject: format!("{id} (score {score:.2})"),
                verdict,
                reason,
            }
        })
        .collect()
}

/// Friction verdicts: every cut vertex with a verdict over its incident edges.
pub fn friction_verdicts(store: &GraphStore, cuts: &[String]) -> Vec<AnalyticVerdict> {
    cuts.iter()
        .map(|id| {
            let edges = incident_edges(store, id);
            let (verdict, reason) = verdict_for_edges("cut_vertices", &edges);
            AnalyticVerdict {
                analytic: "cut_vertices".to_string(),
                subject: id.clone(),
                verdict,
                reason,
            }
        })
        .collect()
}

/// Soft warnings that depend on analytics (consumed by the `validate`
/// CLI and the adversarial suite — the named consumer, audit R-6):
/// speculative/unverified nodes feeding top-leverage analytics, and
/// single-source leverage claims.
pub fn analytic_warnings(store: &GraphStore) -> Vec<String> {
    let mut warns = vec![];
    let top: Vec<String> = betweenness(store)
        .into_iter()
        .take(5)
        .map(|(id, _)| id)
        .collect();
    for id in &top {
        let mut nbrs: HashSet<&str> = HashSet::new();
        for e in store.out_edges(id) {
            nbrs.insert(e.to.as_str());
        }
        for e in store.in_edges(id) {
            nbrs.insert(e.from.as_str());
        }
        nbrs.insert(id.as_str());
        for nid in nbrs {
            if let Some(n) = store.node(nid) {
                if let Some(c) = n.declared_confidence() {
                    if matches!(c, Confidence::Speculative | Confidence::Unverified) {
                        warns.push(format!(
                            "node {nid} declares {c} confidence and touches top-leverage node {id}"
                        ));
                    }
                }
            }
        }
    }
    if let Some(top_id) = top.first() {
        let mut sources: HashSet<&str> = HashSet::new();
        for e in store.out_edges(top_id) {
            sources.insert(e.source());
        }
        for e in store.in_edges(top_id) {
            sources.insert(e.source());
        }
        sources.remove("unknown");
        if sources.len() == 1 {
            warns.push(format!(
                "top leverage node {top_id} rests on a single source: {}",
                sources.iter().next().unwrap()
            ));
        }
    }
    warns
}

/// Pressure-path verdict: verdict over the edges along the path. A path
/// through unsourced hops is not a sourced claim, however short.
/// ALL parallel edges on each hop count: the claim rests on the full
/// evidence for the hop, not the first edge found.
pub fn path_verdict(store: &GraphStore, path: &[String]) -> AnalyticVerdict {
    let mut edges: Vec<&Edge> = vec![];
    let mut hops_covered = 0;
    for w in path.windows(2) {
        let hop_edges: Vec<&Edge> = store
            .out_edges(&w[0])
            .into_iter()
            .filter(|e| e.to == w[1])
            .collect();
        if hop_edges.is_empty() {
            let v = AnalyticVerdict {
                analytic: "shortest_path".to_string(),
                subject: path.join(" -> "),
                verdict: ClaimVerdict::Unknown,
                reason: "shortest_path: path hops do not match stored edges".to_string(),
            };
            return v;
        }
        hops_covered += 1;
        edges.extend(hop_edges);
    }
    let (verdict, reason) = if hops_covered + 1 == path.len() && !path.is_empty() {
        verdict_for_edges("shortest_path", &edges)
    } else {
        (
            ClaimVerdict::Unknown,
            "shortest_path: insufficient graph — empty path".to_string(),
        )
    };
    AnalyticVerdict {
        analytic: "shortest_path".to_string(),
        subject: path.join(" -> "),
        verdict,
        reason,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::io::Write;

    fn edge_with_conf(from: &str, to: &str, conf: &str) -> Edge {
        let mut attrs = HashMap::new();
        attrs.insert(
            "confidence".to_string(),
            serde_json::Value::String(conf.to_string()),
        );
        // B-02: Edge IDs are derived by the constructor from the triple.
        Edge::new(from, "owns", to).unwrap().with_attrs(attrs)
    }

    fn chain_store() -> GraphStore {
        // x -> y -> z, confirmed edges.
        let dir = std::env::temp_dir().join("organeyes-verdict-1");
        let _ = std::fs::create_dir_all(&dir);
        let np = dir.join("n.jsonl");
        let ep = dir.join("e.jsonl");
        let mut f = std::fs::File::create(&np).unwrap();
        for id in ["company:x", "company:y", "company:z"] {
            writeln!(
                f,
                "{{\"id\":\"{id}\",\"type\":\"company\",\"label\":\"{id}\"}}"
            )
            .unwrap();
        }
        let mut f = std::fs::File::create(&ep).unwrap();
        for (from, to) in [("company:x", "company:y"), ("company:y", "company:z")] {
            writeln!(
                f,
                "{{\"from\":\"{from}\",\"to\":\"{to}\",\"rel\":\"owns\",\"sources\":[{{\"report_path\":\"fixtures/edge.md\",\"claim_ref\":\"fixtures#E-001\",\"retrieved_at\":\"2026-10-10\"}}],\"attrs\":{{\"confidence\":\"confirmed\"}}}}"
            )
            .unwrap();
        }
        let s = GraphStore::ingest(&np, &ep).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        s
    }

    #[test]
    fn all_sourced_edges_give_sourced() {
        let e = edge_with_conf("person:a", "person:b", "confirmed");
        let (v, _) = verdict_for_edges("betweenness", &[&e]);
        assert_eq!(v, ClaimVerdict::Sourced);
    }

    #[test]
    fn mixed_edges_give_inferred() {
        let a = edge_with_conf("person:a", "person:b", "confirmed");
        let b = edge_with_conf("person:b", "person:c", "speculative");
        let (v, r) = verdict_for_edges("betweenness", &[&a, &b]);
        assert_eq!(v, ClaimVerdict::Inferred);
        assert!(r.contains("1/2"));
    }

    #[test]
    fn no_sourced_edges_give_unknown() {
        let a = edge_with_conf("person:a", "person:b", "unverified");
        let b = edge_with_conf("person:b", "person:c", "speculative");
        let (v, _) = verdict_for_edges("cut_vertices", &[&a, &b]);
        assert_eq!(v, ClaimVerdict::Unknown);
    }

    #[test]
    fn empty_edge_set_gives_unknown() {
        let (v, r) = verdict_for_edges("betweenness", &[]);
        assert_eq!(v, ClaimVerdict::Unknown);
        assert!(r.contains("insufficient graph"));
    }

    #[test]
    fn leverage_verdict_is_sourced_on_confirmed_chain() {
        let s = chain_store();
        let vs = leverage_verdicts(&s, 3);
        let y = vs
            .iter()
            .find(|v| v.subject.starts_with("company:y"))
            .unwrap();
        assert_eq!(y.verdict, ClaimVerdict::Sourced);
    }

    #[test]
    fn path_verdict_follows_weakest_structure() {
        let s = chain_store();
        let v = path_verdict(
            &s,
            &[
                "company:x".to_string(),
                "company:y".to_string(),
                "company:z".to_string(),
            ],
        );
        assert_eq!(v.verdict, ClaimVerdict::Sourced);
        let v2 = path_verdict(&s, &["company:x".to_string(), "company:z".to_string()]);
        // no direct edge x->z: hops don't match stored edges
        assert_eq!(v2.verdict, ClaimVerdict::Unknown);
    }

    #[test]
    fn badge_colors_are_distinct() {
        assert_ne!(
            ClaimVerdict::Sourced.badge_color(),
            ClaimVerdict::Inferred.badge_color()
        );
        assert_ne!(
            ClaimVerdict::Inferred.badge_color(),
            ClaimVerdict::Unknown.badge_color()
        );
    }
}
