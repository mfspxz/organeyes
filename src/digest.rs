//! Content-addressed analytics (audit R-2).
//!
//! We do NOT build deep runtime-adversary machinery around the analytics.
//! Instead every analytic output is content-addressed: it carries the
//! SHA-256 of the input graph, the algorithm name, and the code version, so
//! "this board came from that graph" is checkable by recomputation.
//! The `verify` CLI subcommand recomputes the digest chain and re-runs the
//! analytics deterministically.

use crate::store::GraphStore;
use anyhow::{Context, Result};
use sha2::{Digest, Sha256};

/// Code version baked into every analytic receipt. Bumped by Cargo.
pub const CODE_VERSION: &str = env!("CARGO_PKG_VERSION");

pub(crate) fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

pub fn sha256_hex(input: &str) -> String {
    let mut h = Sha256::new();
    h.update(input.as_bytes());
    hex_encode(&h.finalize())
}

/// UTC ISO-8601 timestamp, std-only (no chrono/time dependency).
pub fn utc_now_iso() -> Result<String> {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("system clock before epoch")?
        .as_secs();
    Ok(format_epoch_utc(secs))
}

/// Format unix seconds as `YYYY-MM-DDTHH:MM:SSZ` (Howard Hinnant's algorithm).
pub fn format_epoch_utc(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    let year = if m <= 2 { y + 1 } else { y };
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        year,
        m,
        d,
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

/// Canonical serialization of the graph: nodes sorted by id, edges sorted
/// by (from, to, rel), attrs as sorted JSON. Two stores with the same
/// logical graph produce the same digest regardless of ingest order.
pub fn canonical_graph(store: &GraphStore) -> String {
    let mut ids: Vec<&String> = store.nodes.keys().collect();
    ids.sort();
    let mut out = String::from("organeyes-graph/1\n");
    for id in ids {
        let n = &store.nodes[id.as_str()];
        let mut attrs: Vec<(&String, &serde_json::Value)> = n.attrs.iter().collect();
        attrs.sort_by(|a, b| a.0.cmp(b.0));
        let attrs_json: Vec<String> = attrs.iter().map(|(k, v)| format!("{k}={}", v)).collect();
        out.push_str(&format!(
            "n|{}|{:?}|{}|{}|{}\n",
            n.id,
            n.node_type,
            n.label,
            n.layer,
            attrs_json.join(",")
        ));
    }
    let mut edges: Vec<&crate::model::Edge> = store.edges.iter().collect();
    edges.sort_by(|a, b| {
        a.from
            .cmp(&b.from)
            .then(a.to.cmp(&b.to))
            .then(a.rel.cmp(&b.rel))
    });
    for e in edges {
        let mut attrs: Vec<(&String, &serde_json::Value)> = e.attrs.iter().collect();
        attrs.sort_by(|a, b| a.0.cmp(b.0));
        let attrs_json: Vec<String> = attrs.iter().map(|(k, v)| format!("{k}={}", v)).collect();
        out.push_str(&format!(
            "e|{}|{}|{}|{}\n",
            e.from,
            e.to,
            e.rel,
            attrs_json.join(",")
        ));
    }
    out
}

/// SHA-256 of the canonical graph. This is the content address of the input:
/// any analytic output names this digest, so a board can be checked against
/// the graph it claims to come from.
pub fn graph_digest(store: &GraphStore) -> String {
    sha256_hex(&canonical_graph(store))
}

/// Digest binding one analytic run to its input: algorithm name +
/// input-graph digest + code version + canonical output. Re-running the
/// same algorithm on the same graph with the same code must reproduce this
/// digest exactly — that is what `verify` checks.
pub fn analytic_digest(
    algorithm: &str,
    input_graph_digest: &str,
    code_version: &str,
    canonical_output: &str,
) -> String {
    sha256_hex(&format!(
        "organeyes-analytic/1\n{algorithm}\n{input_graph_digest}\n{code_version}\n{canonical_output}"
    ))
}

/// Check a board receipt against recomputation: the receipt's
/// `input_graph_digest` and every `analytic_digests` entry must match what
/// the current code recomputes from the store. Any tampering with the
/// receipt — or with the graph after the receipt was cut — fails closed.
/// This is the exact comparison the `verify --receipt` CLI path runs; the
/// adversarial tamper suite (H-15) tests this function directly.
pub fn verify_board_receipt(
    graph_digest: &str,
    runs: &[(String, String)],
    receipt: &serde_json::Value,
) -> Result<()> {
    let rgd = receipt
        .get("input_graph_digest")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if rgd != graph_digest {
        anyhow::bail!(
            "receipt input_graph_digest mismatch: receipt {rgd} vs recomputed {graph_digest}"
        );
    }
    for (name, d) in runs {
        let rd = receipt
            .get("analytic_digests")
            .and_then(|o| o.get(name))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if rd != d.as_str() {
            anyhow::bail!("receipt analytic digest mismatch for '{name}'");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::GraphStore;
    use std::io::Write;

    fn two_node_store() -> GraphStore {
        // Unique dir per call: parallel tests must never share a temp dir.
        static CTR: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = CTR.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("organeyes-digest-{n}"));
        let _ = std::fs::create_dir_all(&dir);
        let np = dir.join("n.jsonl");
        let ep = dir.join("e.jsonl");
        let mut f = std::fs::File::create(&np).unwrap();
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
        let mut f = std::fs::File::create(&ep).unwrap();
        writeln!(
            f,
            "{{\"from\":\"person:a\",\"to\":\"person:b\",\"rel\":\"owns\",\"sources\":[{{\"report_path\":\"fixtures/edge.md\",\"claim_ref\":\"fixtures#E-001\",\"retrieved_at\":\"2026-10-10\"}}],\"attrs\":{{\"confidence\":\"confirmed\"}}}}"
        )
        .unwrap();
        let s = GraphStore::ingest(&np, &ep).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        s
    }

    #[test]
    fn graph_digest_is_stable() {
        let a = two_node_store();
        let b = two_node_store();
        assert_eq!(graph_digest(&a), graph_digest(&b));
        assert_eq!(graph_digest(&a).len(), 64);
    }

    #[test]
    fn graph_digest_changes_with_graph() {
        let a = two_node_store();
        let mut b = two_node_store();
        // mutate: same ids, different label -> different canonical form
        if let Some(n) = b.nodes.get_mut("person:a") {
            n.label = "A (renamed)".to_string();
        }
        assert_ne!(graph_digest(&a), graph_digest(&b));
    }

    #[test]
    fn analytic_digest_is_deterministic() {
        let d1 = analytic_digest("betweenness", "abc", "0.1.0", "[(\"x\",1.0)]");
        let d2 = analytic_digest("betweenness", "abc", "0.1.0", "[(\"x\",1.0)]");
        assert_eq!(d1, d2);
        // different algorithm or code version -> different digest
        assert_ne!(
            d1,
            analytic_digest("cut_vertices", "abc", "0.1.0", "[(\"x\",1.0)]")
        );
        assert_ne!(
            d1,
            analytic_digest("betweenness", "abc", "0.2.0", "[(\"x\",1.0)]")
        );
    }

    #[test]
    fn epoch_formatting_matches_finding_log() {
        assert_eq!(format_epoch_utc(1_791_590_400), "2026-10-10T00:00:00Z");
    }
}
