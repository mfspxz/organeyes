//! Deterministic graph analytics — the map's instruments.
//!
//! Betweenness centrality (leverage points), articulation points / cut
//! vertices (frictions and single points of failure), and shortest directed
//! paths (pressure paths). Pure graph algorithms over the store: no
//! heuristics, no embeddings, no AI. The map is the board; the operator plays.

use crate::digest::{CODE_VERSION, analytic_digest, graph_digest};
use crate::model::Layer;
use crate::store::GraphStore;
use std::collections::{HashMap, HashSet, VecDeque};

/// Content-addressed analytic runs: (algorithm name, output digest).
///
/// Canonical outputs are deterministic strings over the canonical graph,
/// so re-running reproduces these digests exactly — this is what `verify`
/// recomputes and what board receipts carry. One canonical computation,
/// two consumers (never two implementations).
pub fn digested_runs(store: &GraphStore) -> Vec<(String, String)> {
    let gd = graph_digest(store);
    let mut runs: Vec<(String, String)> = vec![];
    let b = betweenness(store);
    let b_canon: String = b
        .iter()
        .map(|(id, s)| format!("{id}={s:.6}"))
        .collect::<Vec<_>>()
        .join(";");
    runs.push((
        "betweenness".to_string(),
        analytic_digest("betweenness", &gd, CODE_VERSION, &b_canon),
    ));
    let cuts = cut_vertices(store);
    runs.push((
        "cut_vertices".to_string(),
        analytic_digest("cut_vertices", &gd, CODE_VERSION, &cuts.join(";")),
    ));
    for layer in Layer::all() {
        let spof = layer_cut_vertices(store, layer);
        let name = format!("layer_cut_vertices:{layer}");
        runs.push((
            name.clone(),
            analytic_digest(&name, &gd, CODE_VERSION, &spof.join(";")),
        ));
    }
    runs
}

/// Betweenness centrality (Brandes' algorithm, directed, unweighted).
///
/// For every ordered pair (s, t), each node on a shortest s→t path accrues
/// credit. High betweenness = the node sits on many shortest paths = a
/// leverage point: whoever influences it influences the flows through it.
/// Returns (node_id, score) sorted by descending score, then id.
pub fn betweenness(store: &GraphStore) -> Vec<(String, f64)> {
    let mut ids: Vec<&String> = store.nodes.keys().collect();
    ids.sort();
    let mut cb: HashMap<&str, f64> = ids.iter().map(|id| (id.as_str(), 0.0)).collect();

    for s in &ids {
        let mut stack: Vec<&str> = Vec::new();
        let mut pred: HashMap<&str, Vec<&str>> = HashMap::new();
        let mut sigma: HashMap<&str, f64> = ids.iter().map(|id| (id.as_str(), 0.0)).collect();
        let mut dist: HashMap<&str, i64> = ids.iter().map(|id| (id.as_str(), -1)).collect();
        sigma.insert(s.as_str(), 1.0);
        dist.insert(s.as_str(), 0);
        let mut queue: VecDeque<&str> = VecDeque::new();
        queue.push_back(s.as_str());

        while let Some(v) = queue.pop_front() {
            stack.push(v);
            for e in store.out_edges(v) {
                let w = e.to.as_str();
                if dist[&w] < 0 {
                    dist.insert(w, dist[&v] + 1);
                    queue.push_back(w);
                }
                if dist[&w] == dist[&v] + 1 {
                    *sigma.get_mut(w).unwrap() += sigma[&v];
                    pred.entry(w).or_default().push(v);
                }
            }
        }

        let mut delta: HashMap<&str, f64> = ids.iter().map(|id| (id.as_str(), 0.0)).collect();
        while let Some(w) = stack.pop() {
            for v in pred.get(w).cloned().unwrap_or_default() {
                let contrib = (sigma[&v] / sigma[&w]) * (1.0 + delta[&w]);
                *delta.get_mut(v).unwrap() += contrib;
            }
            if w != s.as_str() {
                *cb.get_mut(w).unwrap() += delta[&w];
            }
        }
    }

    let mut out: Vec<(String, f64)> = cb.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
    out.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
    out
}

/// Undirected adjacency used for cut-vertex analysis.
fn undirected_neighbors(store: &GraphStore) -> HashMap<String, Vec<String>> {
    let mut adj: HashMap<String, HashSet<String>> = HashMap::new();
    for id in store.nodes.keys() {
        adj.entry(id.clone()).or_default();
    }
    for e in &store.edges {
        adj.entry(e.from.clone()).or_default().insert(e.to.clone());
        adj.entry(e.to.clone()).or_default().insert(e.from.clone());
    }
    let mut out: HashMap<String, Vec<String>> = HashMap::new();
    for (k, v) in adj {
        let mut vv: Vec<String> = v.into_iter().collect();
        vv.sort();
        out.insert(k, vv);
    }
    out
}

/// Articulation points (Tarjan): vertices whose removal increases the number
/// of connected components — the graph's frictions / single points of
/// failure. Computed on the undirected skeleton. Deterministic order.
pub fn cut_vertices(store: &GraphStore) -> Vec<String> {
    cut_vertices_in(&undirected_neighbors(store))
}

/// Articulation points restricted to one layer's induced subgraph —
/// single points of failure *per layer*.
pub fn layer_cut_vertices(store: &GraphStore, layer: Layer) -> Vec<String> {
    let in_layer: HashSet<&String> = store
        .nodes
        .iter()
        .filter(|(_, n)| n.layer == layer)
        .map(|(id, _)| id)
        .collect();
    let full = undirected_neighbors(store);
    let mut sub: HashMap<String, Vec<String>> = HashMap::new();
    let mut ids: Vec<&String> = in_layer.iter().copied().collect();
    ids.sort();
    for id in ids {
        let mut nbrs: Vec<String> = full
            .get(id.as_str())
            .map(|v| {
                v.iter()
                    .filter(|n| in_layer.contains(*n))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        nbrs.sort();
        sub.insert((*id).clone(), nbrs);
    }
    cut_vertices_in(&sub)
}

fn cut_vertices_in(adj: &HashMap<String, Vec<String>>) -> Vec<String> {
    let mut ids: Vec<&String> = adj.keys().collect();
    ids.sort();
    let mut disc: HashMap<&str, usize> = HashMap::new();
    let mut low: HashMap<&str, usize> = HashMap::new();
    let mut cuts: HashSet<String> = HashSet::new();
    let mut timer = 0usize;

    for s in &ids {
        if disc.contains_key(s.as_str()) {
            continue;
        }
        // iterative DFS to avoid recursion limits on large graphs
        let mut stack: Vec<(&str, usize)> = vec![(s.as_str(), 0)];
        let mut parent: HashMap<&str, &str> = HashMap::new();
        let mut children: HashMap<&str, usize> = HashMap::new();
        while let Some((u, idx)) = stack.pop() {
            if idx == 0 {
                timer += 1;
                disc.insert(u, timer);
                low.insert(u, timer);
            }
            let nbrs = &adj[u];
            if idx < nbrs.len() {
                let v = nbrs[idx].as_str();
                stack.push((u, idx + 1));
                if !disc.contains_key(v) {
                    parent.insert(v, u);
                    *children.entry(u).or_insert(0) += 1;
                    stack.push((v, 0));
                } else if Some(v) != parent.get(u).copied() {
                    let l = low[u].min(disc[v]);
                    low.insert(u, l);
                }
            } else if let Some(p) = parent.get(u).copied() {
                // finished u: propagate low-link to parent, test articulation
                let l = low[u].min(low[p]);
                low.insert(p, l);
                if parent.contains_key(p) && low[u] >= disc[p] {
                    cuts.insert(p.to_string());
                }
            }
        }
        // root articulation: root with >1 DFS child
        if children.get(s.as_str()).copied().unwrap_or(0) > 1 {
            cuts.insert((*s).clone());
        }
    }

    let mut out: Vec<String> = cuts.into_iter().collect();
    out.sort();
    out
}

/// Shortest directed path from `from` to `to` (BFS). The pressure path:
/// the fewest-hop route influence (or anything else) travels. Returns the
/// node sequence, or `None` if unreachable.
pub fn shortest_path(store: &GraphStore, from: &str, to: &str) -> Option<Vec<String>> {
    if store.node(from).is_none() || store.node(to).is_none() {
        return None;
    }
    if from == to {
        return Some(vec![from.to_string()]);
    }
    let mut prev: HashMap<String, String> = HashMap::new();
    let mut queue: VecDeque<String> = VecDeque::new();
    let mut seen: HashSet<String> = HashSet::new();
    seen.insert(from.to_string());
    queue.push_back(from.to_string());
    while let Some(cur) = queue.pop_front() {
        let mut edges = store.out_edges(&cur);
        edges.sort_by(|a, b| a.to.cmp(&b.to));
        for e in edges {
            if seen.insert(e.to.clone()) {
                prev.insert(e.to.clone(), cur.clone());
                if e.to == to {
                    let mut path = vec![to.to_string()];
                    let mut c = to.to_string();
                    while let Some(p) = prev.get(&c) {
                        path.push(p.clone());
                        c = p.clone();
                    }
                    path.reverse();
                    return Some(path);
                }
                queue.push_back(e.to.clone());
            }
        }
    }
    None
}

/// Nodes on a given layer, deterministically ordered.
pub fn layer_nodes(store: &GraphStore, layer: Layer) -> Vec<String> {
    let mut ids: Vec<String> = store
        .nodes
        .iter()
        .filter(|(_, n)| n.layer == layer)
        .map(|(id, _)| id.clone())
        .collect();
    ids.sort();
    ids
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::GraphStore;
    use std::io::Write;

    fn line_store() -> GraphStore {
        // a -> b -> c, plus a -> c (bypass). Directed.
        let dir = std::env::temp_dir().join("organeyes-an-1");
        let _ = std::fs::create_dir_all(&dir);
        let np = dir.join("n.jsonl");
        let ep = dir.join("e.jsonl");
        let mut f = std::fs::File::create(&np).unwrap();
        for id in ["company:a", "company:b", "company:c"] {
            writeln!(
                f,
                "{{\"id\":\"{id}\",\"type\":\"company\",\"label\":\"{id}\"}}"
            )
            .unwrap();
        }
        let mut f = std::fs::File::create(&ep).unwrap();
        for (from, to) in [
            ("company:a", "company:b"),
            ("company:b", "company:c"),
            ("company:a", "company:c"),
        ] {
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
    fn betweenness_ranks_bridge_highest() {
        // chain x -> y -> z: y is the only bridge.
        let dir = std::env::temp_dir().join("organeyes-an-2");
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
        let b = betweenness(&s);
        assert_eq!(b[0].0, "company:y");
        assert!(b[0].1 > 0.0);
    }

    #[test]
    fn shortest_path_prefers_fewer_hops() {
        let s = line_store();
        let p = shortest_path(&s, "company:a", "company:c").unwrap();
        assert_eq!(p, vec!["company:a", "company:c"]);
    }

    #[test]
    fn shortest_path_none_when_unreachable() {
        let s = line_store();
        assert!(shortest_path(&s, "company:c", "company:a").is_none());
    }

    #[test]
    fn cut_vertex_found_in_chain() {
        let dir = std::env::temp_dir().join("organeyes-an-3");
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
        let cuts = cut_vertices(&s);
        assert_eq!(cuts, vec!["company:y"]);
    }

    #[test]
    fn no_cut_vertex_in_triangle() {
        let dir = std::env::temp_dir().join("organeyes-an-4");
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
        for (from, to) in [
            ("company:x", "company:y"),
            ("company:y", "company:z"),
            ("company:z", "company:x"),
        ] {
            writeln!(
                f,
                "{{\"from\":\"{from}\",\"to\":\"{to}\",\"rel\":\"owns\",\"sources\":[{{\"report_path\":\"fixtures/edge.md\",\"claim_ref\":\"fixtures#E-001\",\"retrieved_at\":\"2026-10-10\"}}],\"attrs\":{{\"confidence\":\"confirmed\"}}}}"
            )
            .unwrap();
        }
        let s = GraphStore::ingest(&np, &ep).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(cut_vertices(&s).is_empty());
    }

    #[test]
    fn layer_assignment_is_deterministic() {
        let s = line_store();
        // company -> jurisdictional
        assert_eq!(s.node("company:a").unwrap().layer, Layer::Jurisdictional);
    }
}
