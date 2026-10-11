//! Deterministic query engine.
//!
//! Reachability, neighborhoods (blast radius), leverage-chain traversal, and
//! diligence-gap listing. All queries are pure functions over the store:
//! same graph + same query = same answer, forever. No ranking heuristics,
//! no embeddings, no LLM.

use crate::model::{Confidence, Edge, FINDING_LINK_RELS, TERMINAL_RELS};
use crate::store::GraphStore;
use std::collections::{HashMap, HashSet, VecDeque};

/// One hop in a traversed path.
#[derive(Debug, Clone)]
pub struct Hop {
    pub from: String,
    pub rel: String,
    pub to: String,
    pub confidence: Confidence,
}

/// A path through the graph, with the weakest link precomputed.
#[derive(Debug, Clone)]
pub struct Path {
    pub hops: Vec<Hop>,
}

impl Path {
    /// The weakest confidence on the path — a chain is only as proven as its
    /// least-proven link. Trinary-friendly: the unknown stays visible.
    pub fn weakest(&self) -> Confidence {
        self.hops
            .iter()
            .map(|h| h.confidence)
            .max()
            .unwrap_or(Confidence::Confirmed)
    }
}

/// Breadth-first reachability from `start` over outgoing edges.
///
/// - `rels`: if `Some`, only traverse these relations; `None` = all.
/// - `max_depth`: hop limit (0 = just the start node).
/// Returns (node_id -> depth) in deterministic (sorted) order.
pub fn reachable(
    store: &GraphStore,
    start: &str,
    rels: Option<&HashSet<String>>,
    max_depth: usize,
) -> Vec<(String, usize)> {
    let mut depth_of: HashMap<String, usize> = HashMap::new();
    let mut queue: VecDeque<String> = VecDeque::new();
    if store.node(start).is_none() {
        return vec![];
    }
    depth_of.insert(start.to_string(), 0);
    queue.push_back(start.to_string());

    while let Some(cur) = queue.pop_front() {
        let d = depth_of[&cur];
        if d >= max_depth {
            continue;
        }
        for e in store.out_edges(&cur) {
            if let Some(r) = rels {
                if !r.contains(&e.rel) {
                    continue;
                }
            }
            if !depth_of.contains_key(&e.to) {
                depth_of.insert(e.to.clone(), d + 1);
                queue.push_back(e.to.clone());
            }
        }
    }

    let mut out: Vec<(String, usize)> = depth_of.into_iter().collect();
    out.sort();
    out
}

/// Neighborhood (blast radius): nodes within `max_depth` hops in *either*
/// direction — what touches this node, directly or transitively.
pub fn neighborhood(store: &GraphStore, center: &str, max_depth: usize) -> Vec<(String, usize)> {
    let mut depth_of: HashMap<String, usize> = HashMap::new();
    let mut queue: VecDeque<String> = VecDeque::new();
    if store.node(center).is_none() {
        return vec![];
    }
    depth_of.insert(center.to_string(), 0);
    queue.push_back(center.to_string());

    while let Some(cur) = queue.pop_front() {
        let d = depth_of[&cur];
        if d >= max_depth {
            continue;
        }
        let mut nexts: Vec<&Edge> = store.out_edges(&cur);
        nexts.extend(store.in_edges(&cur));
        for e in nexts {
            for n in [&e.from, &e.to] {
                if !depth_of.contains_key(n) {
                    depth_of.insert(n.clone(), d + 1);
                    queue.push_back(n.clone());
                }
            }
        }
    }

    let mut out: Vec<(String, usize)> = depth_of.into_iter().collect();
    out.sort();
    out
}

/// Leverage chains ending at `target`.
///
/// A leverage chain is a simple path of length >= 1 whose internal hops use
/// finding-linking relations (`supports`/`amplifies`/`evidences`/`questions`)
/// and whose final hop attaches the terminal finding to the target — either
/// through a forward terminal relation (`has_finding`/`owns`/`operates`/
/// `leads`/`founded`) or through a *reversed* `has_finding` (rendered
/// `has_finding~`), i.e. the finding belongs to the target stakeholder.
/// Search starts from every `finding` node, depth-first, bounded by
/// `max_depth`. Output is deterministically ordered by (weakest-link
/// confidence, path length, lexicographic hops).
pub fn leverage_chains(store: &GraphStore, target: &str, max_depth: usize) -> Vec<Path> {
    let link_rels: HashSet<&str> = FINDING_LINK_RELS.iter().copied().collect();
    let terminal_rels: HashSet<&str> = TERMINAL_RELS.iter().copied().collect();
    let mut results: Vec<Path> = Vec::new();

    // Deterministic start order.
    let mut starts: Vec<&String> = store
        .nodes
        .iter()
        .filter(|(_, n)| n.node_type == crate::model::NodeType::Finding)
        .map(|(id, _)| id)
        .collect();
    starts.sort();

    for start in starts {
        let mut visited: HashSet<String> = HashSet::new();
        visited.insert(start.clone());
        let mut hops: Vec<Hop> = Vec::new();
        dfs_chains(
            store,
            start,
            target,
            &link_rels,
            &terminal_rels,
            max_depth,
            &mut visited,
            &mut hops,
            &mut results,
        );
    }

    results.sort_by(|a, b| {
        a.weakest()
            .cmp(&b.weakest())
            .then(a.hops.len().cmp(&b.hops.len()))
            .then(format_path(a).cmp(&format_path(b)))
    });
    results
}

#[allow(clippy::too_many_arguments)]
fn dfs_chains(
    store: &GraphStore,
    cur: &str,
    target: &str,
    link_rels: &HashSet<&str>,
    terminal_rels: &HashSet<&str>,
    max_depth: usize,
    visited: &mut HashSet<String>,
    hops: &mut Vec<Hop>,
    results: &mut Vec<Path>,
) {
    if hops.len() >= max_depth {
        return;
    }
    // Deterministic edge order.
    let mut edges = store.out_edges(cur);
    edges.sort_by(|a, b| a.to.cmp(&b.to).then(a.rel.cmp(&b.rel)));

    for e in edges {
        let is_terminal_hop = e.to == target && terminal_rels.contains(e.rel.as_str());
        let is_link_hop = link_rels.contains(e.rel.as_str());
        if !is_link_hop && !is_terminal_hop {
            continue;
        }
        if visited.contains(&e.to) {
            continue;
        }
        let hop = Hop {
            from: e.from.clone(),
            rel: e.rel.clone(),
            to: e.to.clone(),
            confidence: e.confidence(),
        };
        hops.push(hop);
        if e.to == target {
            results.push(Path { hops: hops.clone() });
        } else if is_link_hop {
            // Only continue through finding-link relations.
            visited.insert(e.to.clone());
            dfs_chains(
                store,
                &e.to,
                target,
                link_rels,
                terminal_rels,
                max_depth,
                visited,
                hops,
                results,
            );
            visited.remove(&e.to);
        }
        hops.pop();
    }

    // Terminal hop, reversed: a finding attaches to its stakeholder through an
    // incoming `has_finding` edge (stakeholder -[has_finding]-> finding).
    // Traversed as finding =[has_finding]=>> stakeholder, only into `target`.
    for e in store.in_edges(cur) {
        if e.rel != "has_finding" || e.from != target {
            continue;
        }
        hops.push(Hop {
            from: cur.to_string(),
            rel: "has_finding~".to_string(), // ~ marks the reversed traversal
            to: e.from.clone(),
            confidence: e.confidence(),
        });
        results.push(Path { hops: hops.clone() });
        hops.pop();
    }
}

pub fn format_path(p: &Path) -> String {
    p.hops
        .iter()
        .map(|h| format!("{} -[{}]-> {}", h.from, h.rel, h.to))
        .collect::<Vec<_>>()
        .join("  ")
}

/// Diligence gaps: every edge whose confidence is *below* `threshold`
/// (default: below `Confirmed`), deterministically ordered.
pub fn diligence_gaps(store: &GraphStore, threshold: Confidence) -> Vec<&Edge> {
    let mut gaps: Vec<&Edge> = store
        .edges
        .iter()
        .filter(|e| e.confidence() < threshold)
        .collect();
    gaps.sort_by(|a, b| {
        b.confidence()
            .cmp(&a.confidence())
            .then(a.from.cmp(&b.from))
            .then(a.to.cmp(&b.to))
            .then(a.rel.cmp(&b.rel))
    });
    gaps
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::GraphStore;
    use std::io::Write;

    /// Variant with a caller-chosen temp dir so parallel tests never share one.
    fn tiny_store_at(dir_name: &str) -> GraphStore {
        // person:a owns company:c; company:c has_finding finding:f1;
        // finding:f1 amplifies finding:f2; finding:f2 has_finding? no —
        // finding:f2 -[evidences]-> person:a would be odd; instead:
        // finding:f1 -[amplifies]-> finding:f2, person:a -[has_finding]-> finding:f1
        let dir = std::env::temp_dir().join(dir_name);
        let _ = std::fs::create_dir_all(&dir);
        let np = dir.join("n.jsonl");
        let ep = dir.join("e.jsonl");
        let mut f = std::fs::File::create(&np).unwrap();
        for (id, t, l) in [
            ("person:a", "person", "A"),
            ("company:c", "company", "C"),
            ("finding:f1", "finding", "F1"),
            ("finding:f2", "finding", "F2"),
        ] {
            writeln!(f, "{{\"id\":\"{id}\",\"type\":\"{t}\",\"label\":\"{l}\"}}").unwrap();
        }
        let mut f = std::fs::File::create(&ep).unwrap();
        for (from, to, rel, conf) in [
            ("person:a", "company:c", "owns", "confirmed"),
            ("person:a", "finding:f1", "has_finding", "likely"),
            ("finding:f1", "finding:f2", "amplifies", "confirmed"),
            ("finding:f2", "person:a", "evidences", "plausible"),
        ] {
            writeln!(
                f,
                "{{\"from\":\"{from}\",\"to\":\"{to}\",\"rel\":\"{rel}\",\"sources\":[{{\"report_path\":\"fixtures/edge.md\",\"claim_ref\":\"fixtures#E-001\",\"retrieved_at\":\"2026-10-10\"}}],\"attrs\":{{\"confidence\":\"{conf}\",\"source\":\"test\"}}}}"
            )
            .unwrap();
        }
        let s = GraphStore::ingest(&np, &ep).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        s
    }

    #[test]
    fn reachable_respects_depth() {
        let s = tiny_store_at("orgmap-qtest-1");
        let r = reachable(&s, "person:a", None, 1);
        let ids: Vec<&str> = r.iter().map(|(id, _)| id.as_str()).collect();
        assert!(ids.contains(&"person:a"));
        assert!(ids.contains(&"company:c"));
        assert!(ids.contains(&"finding:f1"));
        assert!(!ids.contains(&"finding:f2"));
        let r2 = reachable(&s, "person:a", None, 2);
        assert!(r2.iter().any(|(id, _)| id == "finding:f2"));
    }

    #[test]
    fn chains_end_at_target() {
        let s = tiny_store_at("orgmap-qtest-2");
        let chains = leverage_chains(&s, "person:a", 4);
        // finding:f1 -[amplifies]-> finding:f2 -[evidences]-> person:a
        assert!(!chains.is_empty());
        assert!(
            chains
                .iter()
                .all(|p| p.hops.last().map(|h| h.to.as_str()) == Some("person:a"))
        );
        let rendered: Vec<String> = chains.iter().map(format_path).collect();
        assert!(rendered.iter().any(|p| p.contains("finding:f1")
            && p.contains("amplifies")
            && p.contains("finding:f2")));
    }

    #[test]
    fn reversed_has_finding_attaches_findings_to_stakeholder() {
        // person:a -[has_finding]-> finding:f1 ; a chain from finding:f1 must
        // reach person:a via the reversed terminal hop.
        let s = tiny_store_at("orgmap-qtest-6");
        let chains = leverage_chains(&s, "person:a", 4);
        assert!(chains.iter().any(|p| {
            p.hops.len() == 1
                && p.hops[0].from == "finding:f1"
                && p.hops[0].rel == "has_finding~"
                && p.hops[0].to == "person:a"
        }));
    }

    #[test]
    fn weakest_link_is_max_confidence_rank() {
        let s = tiny_store_at("orgmap-qtest-3");
        let chains = leverage_chains(&s, "person:a", 4);
        let c = chains
            .iter()
            .find(|p| p.hops.iter().any(|h| h.rel == "evidences"))
            .unwrap();
        // evidences hop is plausible -> weakest is plausible
        assert_eq!(c.weakest(), Confidence::Plausible);
    }

    #[test]
    fn gaps_lists_below_confirmed_first_by_severity() {
        let s = tiny_store_at("orgmap-qtest-4");
        let gaps = diligence_gaps(&s, Confidence::Confirmed);
        assert_eq!(gaps.len(), 2); // likely + plausible
        assert_eq!(gaps[0].confidence(), Confidence::Likely);
        assert_eq!(gaps[1].confidence(), Confidence::Plausible);
    }

    #[test]
    fn neighborhood_is_bidirectional() {
        let s = tiny_store_at("orgmap-qtest-5");
        let n = neighborhood(&s, "finding:f1", 1);
        let ids: Vec<&str> = n.iter().map(|(id, _)| id.as_str()).collect();
        assert!(ids.contains(&"person:a")); // incoming has_finding
        assert!(ids.contains(&"finding:f2")); // outgoing amplifies
    }
}
