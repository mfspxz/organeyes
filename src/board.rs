//! The board view: the organization as a cute little boardgame.
//!
//! Emits one self-contained HTML file (inline SVG, no external assets, no
//! network): nodes are pieces colored by layer, edges are routes colored by
//! relationship. Neutrality holds here too — the board shows sourced facts
//! and confidence, never editorial adjectives.

use crate::model::{Confidence, Layer};
use crate::store::GraphStore;
use crate::verdict::AnalyticVerdict;
use std::collections::HashMap;

/// Deterministic palette for relationships: hash the rel name into a fixed
/// set of distinguishable hues. Same rel -> same color, forever.
fn rel_color(rel: &str) -> String {
    const PALETTE: &[&str] = &[
        "#5b8dd9", "#d95b5b", "#5bd98a", "#d9a45b", "#9a5bd9", "#5bd9d0", "#d95ba4", "#8ad95b",
        "#5b7bd9", "#d97f5b",
    ];
    let mut h: u64 = 0xcbf29ce484222325;
    for b in rel.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    PALETTE[(h as usize) % PALETTE.len()].to_string()
}

fn edge_style(conf: Confidence) -> (&'static str, f64) {
    match conf {
        Confidence::Confirmed => ("none", 1.0),
        _ => ("4 3", 0.55), // unconfirmed links are dashed and dimmed
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Truncate a label for board display. Truncation is by CHARACTERS, never
/// bytes: byte-slicing a label with multi-byte UTF-8 at the cut point
/// panics, and panics on user input are forbidden (docs/contracts/errors.md).
pub(crate) fn truncate_label(label: &str) -> String {
    const MAX_CHARS: usize = 34;
    if label.chars().count() > MAX_CHARS {
        let kept: String = label.chars().take(MAX_CHARS - 1).collect();
        format!("{kept}…")
    } else {
        label.to_string()
    }
}

/// Render the whole store as a self-contained HTML board.
///
/// `verdicts` are the claim verdicts (SOURCED/INFERRED/UNKNOWN) for the
/// analytic outputs, rendered as badges — the board never shows a number
/// without saying what backs it. `graph_digest` is the content address of
/// the input graph.
pub fn render_board(
    store: &GraphStore,
    title: &str,
    verdicts: &[AnalyticVerdict],
    graph_digest: &str,
) -> String {
    // Layout: four columns, one per layer; nodes stacked deterministically.
    const COL_W: f64 = 340.0;
    const ROW_H: f64 = 64.0;
    const NODE_W: f64 = 280.0;
    const NODE_H: f64 = 40.0;
    const TOP: f64 = 90.0;
    const PAD: f64 = 40.0;

    let mut cols: HashMap<Layer, Vec<String>> = HashMap::new();
    for layer in Layer::all() {
        let mut ids: Vec<String> = store
            .nodes
            .iter()
            .filter(|(_, n)| n.layer == layer)
            .map(|(id, _)| id.clone())
            .collect();
        ids.sort();
        cols.insert(layer, ids);
    }
    let max_rows = cols.values().map(|v| v.len()).max().unwrap_or(0);
    let width = COL_W * 4.0 + PAD * 2.0;
    let height = TOP + max_rows as f64 * ROW_H + 120.0;

    // Node centers.
    let mut pos: HashMap<&str, (f64, f64)> = HashMap::new();
    for (ci, layer) in Layer::all().iter().enumerate() {
        for (ri, id) in cols[layer].iter().enumerate() {
            let x = PAD + ci as f64 * COL_W + COL_W / 2.0;
            let y = TOP + ri as f64 * ROW_H + ROW_H / 2.0;
            pos.insert(id.as_str(), (x, y));
        }
    }

    let mut svg = String::new();

    // Edges first (under the pieces). Deterministic order.
    let mut edges: Vec<_> = store.edges.iter().collect();
    edges.sort_by(|a, b| {
        a.from
            .cmp(&b.from)
            .then(a.to.cmp(&b.to))
            .then(a.rel.cmp(&b.rel))
    });
    // Arrowhead defs, one per rel color used.
    let mut seen_colors: Vec<String> = vec![];
    for e in &edges {
        let c = rel_color(&e.rel);
        if !seen_colors.contains(&c) {
            seen_colors.push(c);
        }
    }
    svg.push_str("<defs>");
    for (i, c) in seen_colors.iter().enumerate() {
        svg.push_str(&format!(
            "<marker id=\"ar{i}\" viewBox=\"0 0 10 10\" refX=\"9\" refY=\"5\" \
             markerWidth=\"7\" markerHeight=\"7\" orient=\"auto-start-reverse\">\
             <path d=\"M 0 1 L 9 5 L 0 9 z\" fill=\"{c}\"/></marker>"
        ));
    }
    let color_idx = |c: &str| seen_colors.iter().position(|x| x == c).unwrap_or(0);
    svg.push_str("</defs>");

    for e in &edges {
        let (x1, y1) = pos[e.from.as_str()];
        let (x2, y2) = pos[e.to.as_str()];
        let c = rel_color(&e.rel);
        let (dash, op) = edge_style(e.confidence());
        // Trim the line so it stops at the piece edges.
        let dx = x2 - x1;
        let dy = y2 - y1;
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        let trim = NODE_W / 2.0 + 4.0;
        let sx = x1 + dx / len * trim.min(len / 2.0 - 1.0);
        let sy = y1 + dy / len * (NODE_H / 2.0 + 2.0).min(len / 2.0 - 1.0);
        let ex = x2 - dx / len * trim.min(len / 2.0 - 1.0);
        let ey = y2 - dy / len * (NODE_H / 2.0 + 2.0).min(len / 2.0 - 1.0);
        svg.push_str(&format!(
            "<line x1=\"{sx:.1}\" y1=\"{sy:.1}\" x2=\"{ex:.1}\" y2=\"{ey:.1}\" \
             stroke=\"{c}\" stroke-width=\"1.6\" opacity=\"{op}\" \
             stroke-dasharray=\"{dash}\" marker-end=\"url(#ar{})\">",
            color_idx(&c)
        ));
        svg.push_str(&format!(
            "<title>{} —[{}]→ {} (confidence: {}, source: {})</title></line>",
            esc(&e.from),
            esc(&e.rel),
            esc(&e.to),
            e.confidence(),
            esc(e.source())
        ));
    }

    // Column headers.
    for (ci, layer) in Layer::all().iter().enumerate() {
        let x = PAD + ci as f64 * COL_W + COL_W / 2.0;
        let n = cols[layer].len();
        svg.push_str(&format!(
            "<rect x=\"{:.1}\" y=\"18\" width=\"{:.1}\" height=\"44\" rx=\"10\" fill=\"{}\" opacity=\"0.85\"/>",
            x - 130.0,
            260.0,
            layer.color()
        ));
        svg.push_str(&format!(
            "<text x=\"{x:.1}\" y=\"46\" text-anchor=\"middle\" font-size=\"17\" \
             font-weight=\"bold\" fill=\"#222\" font-family=\"sans-serif\">{} · {n}</text>",
            format!("{layer:?}").to_uppercase()
        ));
    }

    // Pieces.
    for (ci, layer) in Layer::all().iter().enumerate() {
        let _ = ci;
        for id in &cols[layer] {
            let node = &store.nodes[id.as_str()];
            let (x, y) = pos[id.as_str()];
            let short = truncate_label(&node.label);
            svg.push_str(&format!(
                "<g><rect x=\"{:.1}\" y=\"{:.1}\" width=\"{NODE_W}\" height=\"{NODE_H}\" rx=\"12\" \
                 fill=\"{}\" stroke=\"#333\" stroke-width=\"1.2\"/>",
                x - NODE_W / 2.0,
                y - NODE_H / 2.0,
                layer.color()
            ));
            svg.push_str(&format!(
                "<text x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"12.5\" \
                 fill=\"#1a1a1a\" font-family=\"sans-serif\">{}</text>",
                y + 4.5,
                esc(&short)
            ));
            svg.push_str(&format!(
                "<title>{} ({})\ntype: {:?} · layer: {}</title></g>",
                esc(&node.label),
                esc(&node.id),
                node.node_type,
                node.layer
            ));
        }
    }

    // Legend: relationship colors.
    let mut rels: Vec<&str> = store
        .edges
        .iter()
        .map(|e| e.rel.as_str())
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();
    rels.sort();
    let ly = height - 70.0;
    svg.push_str(&format!(
        "<text x=\"{PAD}\" y=\"{:.1}\" font-size=\"13\" font-weight=\"bold\" \
         font-family=\"sans-serif\" fill=\"#333\">routes (solid = confirmed, dashed = below confirmed):</text>",
        ly - 14.0
    ));
    let mut lx = PAD;
    for r in rels {
        let c = rel_color(r);
        let w = r.len() as f64 * 7.0 + 26.0;
        if lx + w > width - PAD {
            break; // legend overflow: keep the board clean, full list in title
        }
        svg.push_str(&format!(
            "<line x1=\"{lx:.1}\" y1=\"{ly:.1}\" x2=\"{:.1}\" y2=\"{ly:.1}\" \
             stroke=\"{c}\" stroke-width=\"3\"/>",
            lx + 22.0
        ));
        svg.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"11.5\" font-family=\"sans-serif\" fill=\"#333\">{}</text>",
            lx + 27.0,
            ly + 4.0,
            esc(r)
        ));
        lx += w + 14.0;
    }

    // Claim-verdict badge panel: every analytic number says what backs it.
    let mut panel = String::new();
    panel.push_str("<div class=\"verdicts\"><h2>claim verdicts</h2>");
    if verdicts.is_empty() {
        panel.push_str(
            "<div class=\"vrow\"><span class=\"badge\" style=\"background:#616161\">UNKNOWN</span> \
             <span>no analytics run — insufficient graph</span></div>",
        );
    }
    for v in verdicts {
        let color = v.verdict.badge_color();
        panel.push_str(&format!(
            "<div class=\"vrow\"><span class=\"badge\" style=\"background:{color}\">{}</span> \
             <b>{}</b> — {}<br><span class=\"why\">{}</span></div>",
            v.verdict,
            esc(&v.analytic),
            esc(&v.subject),
            esc(&v.reason)
        ));
    }
    panel.push_str("</div>");

    format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{}</title>\n\
         <style>body{{margin:0;background:#f6f1e7;font-family:sans-serif}}\
         .wrap{{padding:24px}}h1{{margin:0 0 4px}}p.sub{{margin:0 0 16px;color:#555}}\
         svg{{background:#fffdf7;border:2px solid #333;border-radius:16px;max-width:100%;height:auto}}\
         .verdicts{{margin:0 0 16px;padding:12px 16px;background:#fffdf7;border:2px solid #333;border-radius:16px}}\
         .verdicts h2{{margin:0 0 8px;font-size:15px}}\
         .vrow{{margin:6px 0;font-size:13px}}\
         .badge{{display:inline-block;min-width:74px;text-align:center;color:#fff;font-weight:bold;\
         font-size:11px;padding:2px 8px;border-radius:10px;margin-right:8px}}\
         .why{{color:#555;font-size:12px}}\
         code.dig{{font-size:11px;color:#555}}\
         </style>\n</head>\n<body>\n<div class=\"wrap\">\n\
         <h1>🎲 {}</h1>\n\
         <p class=\"sub\">{} nodes · {} edges · neutral map: sourced facts with confidence levels. \
         Hover any piece or route for detail. Dashed routes are below confirmed confidence.<br>\
         <code class=\"dig\">graph sha256: {}</code></p>\n\
         {panel}\
         <svg viewBox=\"0 0 {width:.0} {height:.0}\">\n{svg}</svg>\n\
         </div>\n</body>\n</html>",
        esc(title),
        esc(title),
        store.nodes.len(),
        store.edges.len(),
        esc(graph_digest),
    )
}

/// Fixed-shape receipt envelope for a board render. Same boring shape
/// every time: input-graph digest, analytic digests, verdicts, timestamp,
/// actor. (Audit R-5: unsigned receipts get the envelope treatment; no
/// signature is claimed, so none can be misread.)
pub fn board_receipt(
    title: &str,
    actor: &str,
    store: &GraphStore,
    verdicts: &[AnalyticVerdict],
    runs: &[(String, String)],
) -> serde_json::Value {
    let mut digests = serde_json::Map::new();
    for (alg, d) in runs {
        digests.insert(alg.clone(), serde_json::Value::String(d.clone()));
    }
    serde_json::json!({
        "envelope": "organeyes-board-receipt/1",
        "title": title,
        "actor": actor,
        "timestamp": crate::digest::utc_now_iso().unwrap_or_default(),
        "code_version": crate::digest::CODE_VERSION,
        "input_graph_digest": crate::digest::graph_digest(store),
        "analytic_digests": digests,
        "verdicts": verdicts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analytics::digested_runs;
    use crate::store::GraphStore;
    use std::io::Write;

    #[test]
    fn board_renders_self_contained_html() {
        let dir = std::env::temp_dir().join("organeyes-board-1");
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
            "{{\"id\":\"company:c\",\"type\":\"company\",\"label\":\"C <&>\"}}"
        )
        .unwrap();
        let mut f = std::fs::File::create(&ep).unwrap();
        writeln!(
            f,
            "{{\"from\":\"person:a\",\"to\":\"company:c\",\"rel\":\"owns\",\"sources\":[{{\"report_path\":\"fixtures/edge.md\",\"claim_ref\":\"fixtures#E-001\",\"retrieved_at\":\"2026-10-10\"}}],\"attrs\":{{\"confidence\":\"likely\"}}}}"
        )
        .unwrap();
        let s = GraphStore::ingest(&np, &ep).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let gd = crate::digest::graph_digest(&s);
        let verdicts = crate::verdict::leverage_verdicts(&s, 5);
        let html = render_board(&s, "Test Board", &verdicts, &gd);
        assert!(html.contains("<!DOCTYPE html>"));
        assert!(html.contains("<svg"));
        assert!(html.contains("HUMAN"));
        assert!(html.contains("JURISDICTIONAL"));
        // escaping: label "C <&>" must not break the document
        assert!(html.contains("C &lt;&amp;&gt;"));
        // no external references
        assert!(!html.contains("http://") && !html.contains("https://"));
        // verdict badges + graph digest are rendered
        assert!(html.contains("claim verdicts"));
        assert!(html.contains("SOURCED")); // likely-confidence edge -> SOURCED
        assert!(html.contains(&gd[..16]));
    }

    #[test]
    fn rel_colors_are_deterministic() {
        assert_eq!(rel_color("owns"), rel_color("owns"));
        assert!(!rel_color("owns").is_empty());
    }

    #[test]
    fn board_receipt_envelope_shape() {
        let dir = std::env::temp_dir().join("organeyes-board-2");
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
        let verdicts = crate::verdict::leverage_verdicts(&s, 5);
        let runs = digested_runs(&s);
        let r = board_receipt("T", "tester", &s, &verdicts, &runs);
        assert_eq!(r["envelope"], "organeyes-board-receipt/1");
        assert_eq!(r["actor"], "tester");
        assert_eq!(r["code_version"], crate::digest::CODE_VERSION);
        assert_eq!(
            r["input_graph_digest"].as_str().unwrap(),
            crate::digest::graph_digest(&s)
        );
        // every digested run is named in the envelope
        for (name, d) in &runs {
            assert_eq!(r["analytic_digests"][name].as_str().unwrap(), d);
        }
        assert!(r["verdicts"].as_array().unwrap().len() == verdicts.len());
        assert!(r["timestamp"].as_str().unwrap().ends_with('Z'));
    }
}
