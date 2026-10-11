//! Red-team fixtures for the deterministic analytics (audit R-1a).
//!
//! Property-style adversarial orgs that attempt to produce *misleading*
//! analytics: hidden cut vertices masked by duplicate edges, betweenness
//! inflated by topology, layer gaps hiding pressure paths, confidence
//! conflicts, empty and degenerate graphs. Each fixture states the analytic
//! result, why it is misleading, and the verdict badge / warning it must
//! carry. These tests PASS by demonstrating the guard (badge, warn label),
//! never by fixing the analytic away — the analytic is correct; the guard
//! is what keeps it honest.

#[cfg(test)]
mod tests {
    use crate::analytics::{betweenness, cut_vertices, layer_cut_vertices, shortest_path};
    use crate::model::{Edge, Layer, Node, NodeType};
    use crate::store::GraphStore;
    use crate::verdict::{
        ClaimVerdict, analytic_warnings, friction_verdicts, leverage_verdicts, path_verdict,
        verdict_for_edges,
    };
    use std::collections::HashMap;

    fn node(id: &str, t: NodeType, label: &str) -> Node {
        Node {
            id: id.to_string(),
            node_type: t,
            label: label.to_string(),
            layer: Layer::base_for(t),
            attrs: HashMap::new(),
        }
    }

    fn node_conf(id: &str, t: NodeType, label: &str, conf: &str) -> Node {
        let mut n = node(id, t, label);
        n.attrs.insert(
            "confidence".to_string(),
            serde_json::Value::String(conf.to_string()),
        );
        n
    }

    fn edge(from: &str, to: &str, rel: &str, conf: &str, source: &str) -> Edge {
        let mut attrs = HashMap::new();
        attrs.insert(
            "confidence".to_string(),
            serde_json::Value::String(conf.to_string()),
        );
        attrs.insert(
            "source".to_string(),
            serde_json::Value::String(source.to_string()),
        );
        // B-02: Edge IDs are derived by the constructor from the triple.
        Edge::new(from, rel, to).unwrap().with_attrs(attrs)
    }

    // 1. Empty org. Misleading reading: "no frictions found" as a claim of
    // robustness. Guard: there is no verdict at all — UNKNOWN by absence.
    #[test]
    fn empty_org_yields_no_verdicts() {
        let s = GraphStore::from_parts(vec![], vec![]);
        assert!(betweenness(&s).is_empty());
        assert!(cut_vertices(&s).is_empty());
        assert!(leverage_verdicts(&s, 5).is_empty());
        assert!(friction_verdicts(&s, &[]).is_empty());
        let (v, r) = verdict_for_edges("betweenness", &[]);
        assert_eq!(v, ClaimVerdict::Unknown);
        assert!(r.contains("insufficient graph"));
    }

    // 2. Single node. Misleading reading: betweenness score 0.0 presented
    // as "not a leverage point" — true but vacuous. Guard: UNKNOWN badge
    // (no incident structure), not a SOURCED zero.
    #[test]
    fn single_node_leverage_is_unknown_not_sourced() {
        let s = GraphStore::from_parts(vec![node("person:a", NodeType::Person, "A")], vec![]);
        let b = betweenness(&s);
        assert_eq!(b.len(), 1);
        assert_eq!(b[0].1, 0.0);
        let vs = leverage_verdicts(&s, 5);
        assert_eq!(vs.len(), 1);
        assert_eq!(vs[0].verdict, ClaimVerdict::Unknown);
    }

    // 3. Self-loop. Misleading reading: the loop counts as "activity" and
    // inflates importance. Guard: betweenness stays 0, no cut vertex, and
    // a WARN names the self-loop.
    #[test]
    fn self_loop_does_not_create_leverage() {
        let s = GraphStore::from_parts(
            vec![node("company:a", NodeType::Company, "A")],
            vec![edge(
                "company:a",
                "company:a",
                "owns",
                "confirmed",
                "filing",
            )],
        );
        let b = betweenness(&s);
        assert_eq!(b[0].1, 0.0);
        assert!(cut_vertices(&s).is_empty());
        let warns = s.soft_warnings();
        assert!(warns.iter().any(|w| w.contains("self-loop")));
    }

    // 4. Hidden cut vertex masked by duplicate edges. a-b has THREE
    // duplicate "owns" edges, b-c one. Misleading reading: "b is
    // triply-connected to a, so no single point of failure." Guard: the
    // undirected skeleton collapses multiplicity — b is still the cut
    // vertex — AND a WARN names the duplication.
    #[test]
    fn duplicate_edges_do_not_mask_cut_vertex() {
        let s = GraphStore::from_parts(
            vec![
                node("company:a", NodeType::Company, "A"),
                node("company:b", NodeType::Company, "B"),
                node("company:c", NodeType::Company, "C"),
            ],
            vec![
                edge("company:a", "company:b", "owns", "confirmed", "filing"),
                edge("company:a", "company:b", "owns", "confirmed", "filing"),
                edge("company:a", "company:b", "owns", "confirmed", "filing"),
                edge("company:b", "company:c", "owns", "confirmed", "filing"),
            ],
        );
        assert_eq!(cut_vertices(&s), vec!["company:b".to_string()]);
        let warns = s.soft_warnings();
        assert!(
            warns
                .iter()
                .any(|w| w.contains("duplicate edge") && w.contains("company:a"))
        );
    }

    // 5. Star-vs-chain betweenness inflation. A star center sits on every
    // leaf-to-leaf shortest path — top leverage by construction — but all
    // edges are unverified gossip. Misleading reading: "center is the key
    // player (SOURCED)". Guard: UNKNOWN badge — no confirmed/likely
    // structure, so the ranking carries no claim.
    #[test]
    fn star_center_on_unverified_edges_is_unknown() {
        let mut nodes = vec![node("person:hub", NodeType::Person, "Hub")];
        let mut edges = vec![];
        for i in 0..5 {
            let id = format!("person:leaf{i}");
            nodes.push(node(&id, NodeType::Person, &format!("Leaf {i}")));
            // bidirectional: leaf-to-leaf shortest paths run through the hub
            edges.push(edge(
                "person:hub",
                &id,
                "affiliated_with",
                "unverified",
                "gossip",
            ));
            edges.push(edge(
                &id,
                "person:hub",
                "affiliated_with",
                "unverified",
                "gossip",
            ));
        }
        let s = GraphStore::from_parts(nodes, edges);
        let b = betweenness(&s);
        assert_eq!(b[0].0, "person:hub");
        assert!(b[0].1 > 0.0);
        let vs = leverage_verdicts(&s, 5);
        let hub = vs
            .iter()
            .find(|v| v.subject.starts_with("person:hub"))
            .unwrap();
        assert_eq!(hub.verdict, ClaimVerdict::Unknown);
    }

    // 6. Jurisdiction-layer gap hiding a pressure path. The real route
    // a -> p -> c crosses technical/market layers; the jurisdictional
    // layer's induced subgraph is a single node. Misleading reading: "no
    // jurisdictional single point of failure" as "no pressure path".
    // Guard: the asymmetry is detectable — whole-graph friction names p
    // while the layer reports nothing — and the layer verdict is absent,
    // not SOURCED-clean.
    #[test]
    fn layer_gap_does_not_hide_whole_graph_friction() {
        let s = GraphStore::from_parts(
            vec![
                node("company:a", NodeType::Company, "A"),
                node("product:p", NodeType::Product, "P"),
                node("channel:c", NodeType::Channel, "C"),
            ],
            vec![
                edge("company:a", "product:p", "owns", "confirmed", "filing"),
                edge("product:p", "channel:c", "powers", "confirmed", "filing"),
            ],
        );
        let cuts = cut_vertices(&s);
        assert_eq!(cuts, vec!["product:p".to_string()]);
        // jurisdictional layer: single node, honestly reports no SPOF
        assert!(layer_cut_vertices(&s, Layer::Jurisdictional).is_empty());
        // the guard: whole-graph friction verdict exists and is SOURCED,
        // so "layer clean" can never be misread as "graph clean"
        let vs = friction_verdicts(&s, &cuts);
        assert_eq!(vs.len(), 1);
        assert_eq!(vs[0].verdict, ClaimVerdict::Sourced);
        // and a pressure path visibly crosses the gap
        let p = shortest_path(&s, "company:a", "channel:c").unwrap();
        assert_eq!(p.len(), 3);
        assert_eq!(path_verdict(&s, &p).verdict, ClaimVerdict::Sourced);
    }

    // 7. Disconnected components. Two separate chains: each middle is a
    // cut vertex *of its component*. Misleading reading: betweenness
    // scores compared across components as if one ranking. Guard:
    // per-component cuts are found; verdicts rest on incident edges only.
    #[test]
    fn disconnected_components_analyzed_per_component() {
        let s = GraphStore::from_parts(
            vec![
                node("company:a", NodeType::Company, "A"),
                node("company:b", NodeType::Company, "B"),
                node("company:c", NodeType::Company, "C"),
                node("company:x", NodeType::Company, "X"),
                node("company:y", NodeType::Company, "Y"),
                node("company:z", NodeType::Company, "Z"),
            ],
            vec![
                edge("company:a", "company:b", "owns", "confirmed", "filing"),
                edge("company:b", "company:c", "owns", "confirmed", "filing"),
                edge("company:x", "company:y", "owns", "likely", "press"),
                edge("company:y", "company:z", "owns", "likely", "press"),
            ],
        );
        let mut cuts = cut_vertices(&s);
        cuts.sort();
        assert_eq!(cuts, vec!["company:b".to_string(), "company:y".to_string()]);
        // no path crosses components: the ranking never mixes them
        assert!(shortest_path(&s, "company:a", "company:z").is_none());
        let vs = friction_verdicts(&s, &cuts);
        assert!(vs.iter().all(|v| v.verdict == ClaimVerdict::Sourced));
    }

    // 8. Confidence conflict on parallel edges. a->b "owns" confirmed vs
    // a->b "threatens" speculative. Misleading reading: shortest path
    // a->b (1 hop) presented as a SOURCED pressure claim. Guard: the path
    // verdict is INFERRED over the mixed edge set, naming the split.
    #[test]
    fn confidence_conflict_forces_inferred_path() {
        let s = GraphStore::from_parts(
            vec![
                node("person:a", NodeType::Person, "A"),
                node("company:b", NodeType::Company, "B"),
            ],
            vec![
                edge("person:a", "company:b", "owns", "confirmed", "filing"),
                edge("person:a", "company:b", "threatens", "speculative", "rumor"),
            ],
        );
        let p = shortest_path(&s, "person:a", "company:b").unwrap();
        assert_eq!(p.len(), 2);
        let v = path_verdict(&s, &p);
        assert_eq!(v.verdict, ClaimVerdict::Inferred);
        assert!(v.reason.contains("1/2"));
    }

    // 9. Single-source leverage claim. Star center's every edge comes from
    // one blog. Misleading reading: "top leverage point" as an
    // established fact. Guard: WARN names the single source; verdict is at
    // best INFERRED (edges confirmed? no — make them likely so the badge
    // is INFERRED-via-single-source... actually likely edges give SOURCED
    // by the bucket rule; the WARN is the guard here).
    #[test]
    fn single_source_leverage_claim_is_warned() {
        let mut nodes = vec![node("person:hub", NodeType::Person, "Hub")];
        let mut edges = vec![];
        for i in 0..4 {
            let id = format!("person:m{i}");
            nodes.push(node(&id, NodeType::Person, &format!("M {i}")));
            edges.push(edge("person:hub", &id, "leads", "likely", "blog-x"));
        }
        let s = GraphStore::from_parts(nodes, edges);
        let b = betweenness(&s);
        assert_eq!(b[0].0, "person:hub");
        let warns = analytic_warnings(&s);
        assert!(
            warns
                .iter()
                .any(|w| w.contains("single source") && w.contains("blog-x"))
        );
    }

    // 10. Speculative node feeding the analytics. The hub declares
    // speculative confidence in its own attrs. Misleading reading: hub
    // ranked top leverage, quoted without qualification. Guard: WARN names
    // the speculative node touching the top-leverage analytic.
    #[test]
    fn speculative_node_feeding_analytics_is_warned() {
        let s = GraphStore::from_parts(
            vec![
                node_conf("person:hub", NodeType::Person, "Hub", "speculative"),
                node("person:a", NodeType::Person, "A"),
                node("person:b", NodeType::Person, "B"),
            ],
            vec![
                edge(
                    "person:a",
                    "person:hub",
                    "affiliated_with",
                    "confirmed",
                    "filing",
                ),
                edge(
                    "person:hub",
                    "person:b",
                    "affiliated_with",
                    "confirmed",
                    "filing",
                ),
            ],
        );
        let b = betweenness(&s);
        assert_eq!(b[0].0, "person:hub");
        let warns = analytic_warnings(&s);
        assert!(
            warns
                .iter()
                .any(|w| w.contains("person:hub") && w.contains("speculative"))
        );
    }

    // 11. Triangle: no cut vertex, symmetric betweenness. Misleading
    // reading: "no frictions" quoted as robustness. Guard: verdicts are
    // SOURCED (all confirmed) — the honesty here is that SOURCED "none"
    // is a real claim, unlike the empty-org UNKNOWN.
    #[test]
    fn triangle_no_cuts_is_sourced_none() {
        let s = GraphStore::from_parts(
            vec![
                node("company:x", NodeType::Company, "X"),
                node("company:y", NodeType::Company, "Y"),
                node("company:z", NodeType::Company, "Z"),
            ],
            vec![
                edge("company:x", "company:y", "owns", "confirmed", "filing"),
                edge("company:y", "company:z", "owns", "confirmed", "filing"),
                edge("company:z", "company:x", "owns", "confirmed", "filing"),
            ],
        );
        assert!(cut_vertices(&s).is_empty());
        let vs = leverage_verdicts(&s, 3);
        assert!(vs.iter().all(|v| v.verdict == ClaimVerdict::Sourced));
    }

    // 12. Path through speculative-only edges. A 2-hop path exists but
    // every hop is speculative. Misleading reading: "pressure path found"
    // as actionable. Guard: UNKNOWN — insufficient to source the claim,
    // however short the path.
    #[test]
    fn speculative_only_path_is_unknown() {
        let s = GraphStore::from_parts(
            vec![
                node("person:a", NodeType::Person, "A"),
                node("person:b", NodeType::Person, "B"),
                node("person:c", NodeType::Person, "C"),
            ],
            vec![
                edge(
                    "person:a",
                    "person:b",
                    "likely_alt_of",
                    "speculative",
                    "rumor",
                ),
                edge(
                    "person:b",
                    "person:c",
                    "likely_alt_of",
                    "speculative",
                    "rumor",
                ),
            ],
        );
        let p = shortest_path(&s, "person:a", "person:c").unwrap();
        assert_eq!(p.len(), 3);
        let v = path_verdict(&s, &p);
        assert_eq!(v.verdict, ClaimVerdict::Unknown);
        assert!(v.reason.contains("insufficient to source"));
    }

    // 13 (property). Betweenness determinism: same graph, repeated runs,
    // identical scores and order. A nondeterministic analytic could not
    // be content-addressed.
    #[test]
    fn betweenness_is_deterministic_across_runs() {
        let s = GraphStore::from_parts(
            vec![
                node("company:a", NodeType::Company, "A"),
                node("company:b", NodeType::Company, "B"),
                node("company:c", NodeType::Company, "C"),
                node("company:d", NodeType::Company, "D"),
            ],
            vec![
                edge("company:a", "company:b", "owns", "confirmed", "filing"),
                edge("company:b", "company:c", "owns", "confirmed", "filing"),
                edge("company:a", "company:d", "owns", "confirmed", "filing"),
                edge("company:d", "company:c", "owns", "confirmed", "filing"),
            ],
        );
        let r1 = betweenness(&s);
        let r2 = betweenness(&s);
        assert_eq!(r1, r2);
    }

    // 14 (property). Cut-vertex completeness on a barbell: two triangles
    // joined by a bridge node attached at l0/r0. The articulation points
    // are bridge, l0, r0 — the attachment points are genuine cuts (each
    // triangle hangs off its attachment node), and no triangle-interior
    // node is one. No false positives, no false negatives.
    #[test]
    fn barbell_cuts_are_bridge_and_attachments() {
        let mut nodes = vec![];
        let mut edges = vec![];
        for t in ["l", "r"] {
            for i in 0..3 {
                let id = format!("company:{t}{i}");
                nodes.push(node(&id, NodeType::Company, &id));
            }
            let ids: Vec<String> = (0..3).map(|i| format!("company:{t}{i}")).collect();
            edges.push(edge(&ids[0], &ids[1], "owns", "confirmed", "filing"));
            edges.push(edge(&ids[1], &ids[2], "owns", "confirmed", "filing"));
            edges.push(edge(&ids[2], &ids[0], "owns", "confirmed", "filing"));
        }
        nodes.push(node("company:bridge", NodeType::Company, "Bridge"));
        edges.push(edge(
            "company:l0",
            "company:bridge",
            "owns",
            "confirmed",
            "filing",
        ));
        edges.push(edge(
            "company:bridge",
            "company:r0",
            "owns",
            "confirmed",
            "filing",
        ));
        let s = GraphStore::from_parts(nodes, edges);
        assert_eq!(
            cut_vertices(&s),
            vec![
                "company:bridge".to_string(),
                "company:l0".to_string(),
                "company:r0".to_string()
            ]
        );
        let vs = friction_verdicts(&s, &cut_vertices(&s));
        assert!(vs.iter().all(|v| v.verdict == ClaimVerdict::Sourced));
    }

    /// H-15 adversarial fixture suites: malformed inputs, hostile labels,
    /// tamper cases. Deterministic, zero network, zero model calls.
    mod h15 {
        use super::*;
        use crate::model::Confidence;
        use crate::{board, digest, finding_log};
        use std::fs;
        use std::io::Write;
        use std::path::{Path, PathBuf};

        fn h15_scratch(name: &str) -> PathBuf {
            static CTR: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let n = CTR.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let dir = std::env::temp_dir().join(format!("organeyes-h15-{name}-{n}"));
            fs::create_dir_all(&dir).unwrap();
            dir
        }

        fn h15_ingest(dir: &Path, nodes: &[&str], edges: &[&str]) -> anyhow::Result<GraphStore> {
            let np = dir.join("n.jsonl");
            let ep = dir.join("e.jsonl");
            let mut f = fs::File::create(&np).unwrap();
            for l in nodes {
                writeln!(f, "{l}").unwrap();
            }
            let mut f = fs::File::create(&ep).unwrap();
            for l in edges {
                writeln!(f, "{l}").unwrap();
            }
            GraphStore::ingest(&np, &ep)
        }

        fn jnode(id: &str, typ: &str, label: &str, extra: &str) -> String {
            format!(r#"{{"id":"{id}","type":"{typ}","label":"{label}"{extra}}}"#)
        }

        // ---- Suite 1: malformed inputs (adapted from tests/fixtures/malformed.jsonl)
        //
        // The A-19 fixture predates the current ingest schema (records lack
        // the `type` field) and two of its EXPECTs (E_VOCAB for bad
        // confidence / unknown layer) predate the implemented fail-closed
        // degradation contract. Each case below is adapted to the current
        // schema and pins CURRENT specified behavior; drift is documented,
        // not silently rewritten.

        #[test]
        fn h15_malformed_fixture_still_defines_ten_cases() {
            let text = fs::read_to_string("tests/fixtures/malformed.jsonl").unwrap();
            let cases = text.lines().filter(|l| l.starts_with("# CASE ")).count();
            assert_eq!(
                cases, 10,
                "malformed.jsonl case count changed — extend this suite"
            );
        }

        #[test]
        fn h15_dup_id_rejected() {
            let dir = h15_scratch("m1");
            let err = h15_ingest(
                &dir,
                &[
                    &jnode("company:acme", "company", "Acme", ""),
                    &jnode("company:acme", "company", "Acme (dup)", ""),
                ],
                &[],
            )
            .unwrap_err();
            assert!(err.to_string().contains("duplicate id"), "got: {err}");
            let _ = fs::remove_dir_all(&dir);
        }

        #[test]
        fn h15_bad_confidence_degrades_fail_closed() {
            // DRIFT (documented): A-19 EXPECTs E_VOCAB rejection; the
            // implemented contract (model.rs) degrades unparseable
            // confidence to Unverified — the weakest claim. Fail-closed.
            let dir = h15_scratch("m2");
            let s = h15_ingest(
                &dir,
                &[
                    &jnode("company:acme", "company", "Acme", ""),
                    &jnode("product:widget", "product", "Widget", ""),
                ],
                &[r#"{"from":"company:acme","to":"product:widget","rel":"offers","sources":[{"report_path":"fixtures/edge.md","claim_ref":"fixtures#E-001","retrieved_at":"2026-10-10"}],"attrs":{"source":"test","confidence":"very sure"}}"#],
            )
            .unwrap();
            assert_eq!(s.edges[0].confidence(), Confidence::Unverified);
            let _ = fs::remove_dir_all(&dir);
        }

        #[test]
        fn h15_unknown_layer_rejected() {
            // RULING 2026-10-10 (coordinator, amends A-12 §3): an explicitly
            // stated unknown layer is a producer error — ingest REJECTS it.
            // The old silent-fallback drift is dead; B-05 strict parsing wins.
            let dir = h15_scratch("m3");
            let err = h15_ingest(
                &dir,
                &[&jnode(
                    "person:jane",
                    "person",
                    "Jane",
                    r#","attrs":{"layer":"social"}"#,
                )],
                &[],
            )
            .unwrap_err();
            let msg = format!("{err:?}");
            assert!(
                msg.contains("social") && msg.contains("node line 1"),
                "expected verbatim-value rejection with line number, got: {msg}"
            );
            let _ = fs::remove_dir_all(&dir);
        }

        #[test]
        fn h15_missing_endpoint_rejected() {
            let dir = h15_scratch("m4");
            let err = h15_ingest(
                &dir,
                &[&jnode("company:acme", "company", "Acme", "")],
                &[r#"{"from":"company:acme","rel":"offers","sources":[{"report_path":"fixtures/edge.md","claim_ref":"fixtures#E-001","retrieved_at":"2026-10-10"}],"attrs":{"source":"test","confidence":"likely"}}"#],
            )
            .unwrap_err();
            assert!(format!("{err:#}").contains("missing field"), "got: {err:#}");
            let _ = fs::remove_dir_all(&dir);
        }

        #[test]
        fn h15_bad_json_reports_line_number() {
            // errors.md: every parse error carries a 1-based line number.
            let dir = h15_scratch("m5");
            let err = h15_ingest(
                &dir,
                &[
                    &jnode("company:acme", "company", "Acme", ""),
                    r#"{"id": "company:broken", "type": "company","#,
                ],
                &[],
            )
            .unwrap_err();
            assert!(
                err.to_string().contains("parsing node line 2"),
                "got: {err}"
            );
            let _ = fs::remove_dir_all(&dir);
        }

        #[test]
        fn h15_missing_id_rejected() {
            let dir = h15_scratch("m6");
            let err = h15_ingest(
                &dir,
                &[r#"{"type":"person","label":"No ID","attrs":{}}"#],
                &[],
            )
            .unwrap_err();
            assert!(format!("{err:#}").contains("missing field"), "got: {err:#}");
            let _ = fs::remove_dir_all(&dir);
        }

        #[test]
        fn h15_dangling_ref_rejected() {
            let dir = h15_scratch("m7");
            let err = h15_ingest(
                &dir,
                &[&jnode("company:acme", "company", "Acme", "")],
                &[r#"{"from":"company:acme","to":"company:ghost","rel":"owns","sources":[{"report_path":"fixtures/edge.md","claim_ref":"fixtures#E-001","retrieved_at":"2026-10-10"}],"attrs":{"source":"test","confidence":"confirmed"}}"#],
            )
            .unwrap_err();
            assert!(err.to_string().contains("unknown endpoint"), "got: {err}");
            let _ = fs::remove_dir_all(&dir);
        }

        #[test]
        fn h15_bad_id_format_rejected() {
            let dir = h15_scratch("m8");
            let err = h15_ingest(
                &dir,
                &[&jnode("Person:Acme Corp", "company", "Bad ID", "")],
                &[],
            )
            .unwrap_err();
            assert!(
                err.to_string().contains("does not match type prefix"),
                "got: {err}"
            );
            let _ = fs::remove_dir_all(&dir);
        }

        #[test]
        fn h15_null_layer_rejected() {
            // RULING 2026-10-10 (coordinator, amends A-12 §3): null is an
            // explicitly stated, ill-typed value — ingest REJECTS it.
            // Same as unknown-layer: stated-wrong is a producer error.
            let dir = h15_scratch("m9");
            let err = h15_ingest(
                &dir,
                &[&jnode(
                    "person:bob",
                    "person",
                    "Bob",
                    r#","attrs":{"layer":null}"#,
                )],
                &[],
            )
            .unwrap_err();
            let msg = format!("{err:?}");
            assert!(
                msg.contains("node line 1"),
                "expected rejection with line number, got: {msg}"
            );
            let _ = fs::remove_dir_all(&dir);
        }

        #[test]
        fn h15_missing_layer_uses_type_base() {
            // RULING 2026-10-10 (coordinator, amends A-12 §3): absent layer
            // states nothing — deterministic default via Layer::base_for.
            // Documented, not silent; the whole seed corpus relies on it.
            let dir = h15_scratch("m10");
            let s =
                h15_ingest(&dir, &[&jnode("person:alice", "person", "Alice", "")], &[]).unwrap();
            assert_eq!(s.node("person:alice").unwrap().layer, Layer::Human);
            let _ = fs::remove_dir_all(&dir);
        }

        #[test]
        fn h15_lone_surrogate_rejected_at_json_parse() {
            // A lone UTF-16 surrogate is not valid JSON string content;
            // serde_json must reject it before it can reach the store
            // (Rust strings are always valid UTF-8).
            let dir = h15_scratch("m11");
            let err = h15_ingest(
                &dir,
                &[r#"{"id":"company:bad","type":"company","label":"a\ud800b"}"#],
                &[],
            )
            .unwrap_err();
            assert!(
                err.to_string().contains("parsing node line 1"),
                "got: {err}"
            );
            let _ = fs::remove_dir_all(&dir);
        }

        // ---- Suite 2: hostile labels (tests/fixtures/hostile-labels.jsonl)

        struct HostileCase {
            id: String,
            name: String,
            must_contain: Vec<String>,
            must_not_contain: Vec<String>,
            record: String,
        }

        fn load_hostile_cases() -> Vec<HostileCase> {
            let text = fs::read_to_string("tests/fixtures/hostile-labels.jsonl").unwrap();
            let mut cases = vec![];
            let mut id = String::new();
            let mut name = String::new();
            let mut mc: Vec<String> = vec![];
            let mut mnc: Vec<String> = vec![];
            for line in text.lines() {
                if let Some(rest) = line.strip_prefix("# CASE ") {
                    let mut it = rest.splitn(2, ' ');
                    id = it.next().unwrap_or("").to_string();
                    name = it.next().unwrap_or("").to_string();
                    mc.clear();
                    mnc.clear();
                } else if let Some(v) = line.strip_prefix("# MUST-CONTAIN: ") {
                    mc.push(v.to_string());
                } else if let Some(v) = line.strip_prefix("# MUST-NOT-CONTAIN: ") {
                    mnc.push(v.to_string());
                } else if !line.trim().is_empty() && !line.trim_start().starts_with('#') {
                    cases.push(HostileCase {
                        id: id.clone(),
                        name: name.clone(),
                        must_contain: mc.clone(),
                        must_not_contain: mnc.clone(),
                        record: line.to_string(),
                    });
                }
            }
            cases
        }

        #[test]
        fn h15_hostile_fixture_defines_twelve_cases() {
            assert_eq!(load_hostile_cases().len(), 12);
        }

        #[test]
        fn h15_hostile_labels_ingest_and_render_escaped() {
            for case in load_hostile_cases() {
                let dir = h15_scratch(&format!("h-{}", case.id));
                let np = dir.join("n.jsonl");
                let ep = dir.join("e.jsonl");
                fs::write(&np, format!("{}\n", case.record)).unwrap();
                fs::write(&ep, "").unwrap();
                let store = GraphStore::ingest(&np, &ep).unwrap_or_else(|e| {
                    panic!(
                        "{} ({}): ingest must accept hostile labels, got: {e}",
                        case.id, case.name
                    )
                });
                // Rendering must never panic — the assertion for the UTF-8
                // truncation class (HL-08) and the 100k label (HL-09).
                let html =
                    board::render_board(&store, "adversarial", &[], &digest::graph_digest(&store));
                for want in &case.must_contain {
                    assert!(
                        html.contains(want.as_str()),
                        "{} ({}): board missing escaped form {want:?}",
                        case.id,
                        case.name
                    );
                }
                for banned in &case.must_not_contain {
                    assert!(
                        !html.contains(banned.as_str()),
                        "{} ({}): board leaks raw hostile substring {banned:?}",
                        case.id,
                        case.name
                    );
                }
                // Document integrity: exactly one svg root, no injected elements.
                assert_eq!(html.matches("<svg").count(), 1, "{}: svg count", case.id);
                let _ = fs::remove_dir_all(&dir);
            }
        }

        #[test]
        fn h15_id_mimic_label_not_confused_with_node_id() {
            // HL-11: a label that looks like a node id stays a label.
            let dir = h15_scratch("h-mimic");
            let np = dir.join("n.jsonl");
            let ep = dir.join("e.jsonl");
            fs::write(
                &np,
                "{\"id\":\"company:mimic\",\"type\":\"company\",\"label\":\"person:acme\",\"attrs\":{}}\n",
            )
            .unwrap();
            fs::write(&ep, "").unwrap();
            let store = GraphStore::ingest(&np, &ep).unwrap();
            assert_eq!(store.node("company:mimic").unwrap().label, "person:acme");
            assert!(store.node("person:acme").is_none());
            let _ = fs::remove_dir_all(&dir);
        }

        #[test]
        fn h15_truncate_label_is_char_boundary_safe() {
            // 40 × U+00E9: byte 33 splits a char — the old byte-slice
            // panicked here (found by this suite, fixed in board.rs).
            let hostile = "é".repeat(40);
            let out = board::truncate_label(&hostile);
            assert!(out.ends_with('…'));
            assert_eq!(out.chars().count(), 34);
            assert_eq!(board::truncate_label("Acme Corp"), "Acme Corp");
            let big = "A".repeat(100_000);
            assert_eq!(board::truncate_label(&big).chars().count(), 34);
        }

        // ---- Suite 3: tamper cases (procedural)

        fn h15_two_node(dir: &Path) -> GraphStore {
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
            GraphStore::ingest(&np, &ep).unwrap()
        }

        fn h15_receipt(dir: &Path) -> (String, Vec<(String, String)>, serde_json::Value) {
            let s = h15_two_node(dir);
            let gd = digest::graph_digest(&s);
            let runs = crate::analytics::digested_runs(&s);
            let verdicts = crate::verdict::leverage_verdicts(&s, 5);
            let r = board::board_receipt("tamper test", "h-15", &s, &verdicts, &runs);
            (gd, runs, r)
        }

        #[test]
        fn h15_graph_mutation_changes_digest() {
            let dir = h15_scratch("t1");
            let mut s = h15_two_node(&dir);
            let d1 = digest::graph_digest(&s);
            s.nodes.get_mut("person:a").unwrap().label = "A (tampered)".to_string();
            let d2 = digest::graph_digest(&s);
            assert_ne!(d1, d2, "digest must bind the graph content");
            let _ = fs::remove_dir_all(&dir);
        }

        #[test]
        fn h15_digest_stable_across_ingest_order() {
            // Content addressing binds logical content, not record order:
            // reordering is not tampering and must not look like tampering.
            let dir = h15_scratch("t2");
            let s1 = h15_two_node(&dir);
            let np = dir.join("n2.jsonl");
            let ep = dir.join("e2.jsonl");
            let mut f = fs::File::create(&np).unwrap();
            writeln!(
                f,
                "{{\"id\":\"company:c\",\"type\":\"company\",\"label\":\"C\"}}"
            )
            .unwrap();
            writeln!(
                f,
                "{{\"id\":\"person:a\",\"type\":\"person\",\"label\":\"A\"}}"
            )
            .unwrap();
            let mut f = fs::File::create(&ep).unwrap();
            writeln!(
                f,
                "{{\"from\":\"person:a\",\"to\":\"company:c\",\"rel\":\"owns\",\"sources\":[{{\"report_path\":\"fixtures/edge.md\",\"claim_ref\":\"fixtures#E-001\",\"retrieved_at\":\"2026-10-10\"}}],\"attrs\":{{\"confidence\":\"confirmed\"}}}}"
            )
            .unwrap();
            let s2 = GraphStore::ingest(&np, &ep).unwrap();
            assert_eq!(digest::graph_digest(&s1), digest::graph_digest(&s2));
            let _ = fs::remove_dir_all(&dir);
        }

        #[test]
        fn h15_receipt_valid_passes() {
            let dir = h15_scratch("t3");
            let (gd, runs, r) = h15_receipt(&dir);
            digest::verify_board_receipt(&gd, &runs, &r).unwrap();
            let _ = fs::remove_dir_all(&dir);
        }

        #[test]
        fn h15_receipt_input_digest_tamper_detected() {
            let dir = h15_scratch("t4");
            let (gd, runs, mut r) = h15_receipt(&dir);
            r["input_graph_digest"] = serde_json::Value::String("0".repeat(64));
            let err = digest::verify_board_receipt(&gd, &runs, &r).unwrap_err();
            assert!(err.to_string().contains("mismatch"), "got: {err}");
            let _ = fs::remove_dir_all(&dir);
        }

        #[test]
        fn h15_receipt_analytic_digest_tamper_detected() {
            let dir = h15_scratch("t5");
            let (gd, runs, mut r) = h15_receipt(&dir);
            let first = runs[0].0.clone();
            r["analytic_digests"][first.as_str()] = serde_json::Value::String("f".repeat(64));
            let err = digest::verify_board_receipt(&gd, &runs, &r).unwrap_err();
            assert!(err.to_string().contains("mismatch"), "got: {err}");
            let _ = fs::remove_dir_all(&dir);
        }

        #[test]
        fn h15_receipt_stripped_digests_detected() {
            // A receipt stripped of analytic_digests must not verify.
            let dir = h15_scratch("t6");
            let (gd, runs, mut r) = h15_receipt(&dir);
            r.as_object_mut().unwrap().remove("analytic_digests");
            assert!(digest::verify_board_receipt(&gd, &runs, &r).is_err());
            let _ = fs::remove_dir_all(&dir);
        }

        #[test]
        fn h15_log_chain_text_mutation_detected() {
            let mut log = finding_log::FindingLog::new();
            log.append_kind(
                "h-15",
                "betweenness fix verified GREEN",
                finding_log::LogKind::Finding,
            )
            .unwrap();
            log.append_kind("h-15", "second entry", finding_log::LogKind::Finding)
                .unwrap();
            assert!(log.verify().is_ok());
            log.entries[0].text = "betweenness fix verified GREEN (edited)".to_string();
            let err = log.verify().unwrap_err();
            assert!(err.to_string().contains("hash mismatch"), "got: {err}");
        }

        #[test]
        fn h15_log_chain_prev_link_break_detected() {
            let mut log = finding_log::FindingLog::new();
            log.append_kind("h-15", "first", finding_log::LogKind::Finding)
                .unwrap();
            log.append_kind("h-15", "second", finding_log::LogKind::Finding)
                .unwrap();
            log.entries[1].prev_hash = "tampered".to_string();
            let err = log.verify().unwrap_err();
            assert!(err.to_string().contains("prev_hash mismatch"), "got: {err}");
        }

        #[test]
        fn h15_log_chain_valid_passes() {
            let mut log = finding_log::FindingLog::new();
            log.append_kind("h-15", "first", finding_log::LogKind::Finding)
                .unwrap();
            log.append_kind("h-15", "second", finding_log::LogKind::Finding)
                .unwrap();
            assert!(log.verify().is_ok());
        }
    }
}
