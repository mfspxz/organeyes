//! organeyes — deterministic 95/5 org-mapping.
//!
//! Four first-class mapping layers (HUMAN, TECHNICAL, JURISDICTIONAL, MARKET),
//! a deterministic core (graph store, queries, analytics, hash-chained log)
//! that never touches the network and never consults an LLM, and exactly two
//! AI judgment points — hypothesis scoring and brief prose — behind the
//! `Judge` trait, invoked only by `brief --judge`.
//!
//! Neutrality doctrine: the core asserts only sourced facts with confidence
//! levels. The map is the board; the operator plays.

mod analytics;
mod behavior;
mod board;
mod digest;
mod finding_log;
mod judge;
mod lanked;
mod model;
mod query;
mod store;
mod verdict;

#[cfg(test)]
mod adversarial;

use analytics::{betweenness, cut_vertices, layer_cut_vertices, layer_nodes, shortest_path};
use anyhow::{Context, Result};
use board::render_board;
use clap::{Parser, Subcommand};
use finding_log::FindingLog;
use judge::judge_from_flag;
use model::{Confidence, Layer};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use store::GraphStore;

#[derive(Parser)]
#[command(name = "organeyes", about = "Deterministic 95/5 org-mapping")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Validate nodes.jsonl + edges.jsonl and write the database file.
    Ingest {
        #[arg(long)]
        nodes: PathBuf,
        #[arg(long)]
        edges: PathBuf,
        #[arg(long)]
        db: PathBuf,
    },
    /// Reachability / neighborhood from a node.
    Query {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        from: String,
        /// Comma-separated relations to traverse (default: all).
        #[arg(long)]
        rel: Option<String>,
        #[arg(long, default_value_t = 2)]
        depth: usize,
        /// out | in | both
        #[arg(long, default_value = "out")]
        direction: String,
    },
    /// Edges below a confidence threshold (default: everything unconfirmed).
    Gaps {
        #[arg(long)]
        db: PathBuf,
        #[arg(long, default_value = "confirmed")]
        below: String,
    },
    /// Leverage chains (finding→finding paths) ending at a target node.
    Chains {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        target: String,
        #[arg(long, default_value_t = 4)]
        max_depth: usize,
    },
    /// Deterministic brief on a node: facts + findings + gaps + chains.
    /// Add --judge groq|deepseek for the two AI judgment points.
    Brief {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        target: String,
        #[arg(long, default_value = "none")]
        judge: String,
        /// Optional hypothesis for the scoring judgment point.
        #[arg(long)]
        hypothesis: Option<String>,
    },
    /// Append to (or verify / list / export) the hash-chained finding log.
    /// Kinds: finding | fix-verification | reversal. Reversals name the
    /// seq they supersede plus old claim, evidence, new claim.
    Log {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        add: Option<String>,
        #[arg(long, default_value = "operator")]
        actor: String,
        #[arg(long, default_value = "finding")]
        kind: String,
        #[arg(long)]
        supersedes: Option<u64>,
        #[arg(long)]
        old_claim: Option<String>,
        #[arg(long)]
        evidence: Option<String>,
        #[arg(long)]
        new_claim: Option<String>,
        #[arg(long)]
        claim: Option<String>,
        #[arg(long)]
        proof: Option<String>,
        #[arg(long, default_value = "instance-only")]
        class_scope: String,
        #[arg(long, default_value_t = false)]
        list: bool,
        #[arg(long, default_value_t = false)]
        verify: bool,
        /// Emit an in-toto Statement v1 export of the log (DECLARED-UNSIGNED).
        #[arg(long, default_value_t = false)]
        intoto: bool,
        /// Output file for --intoto (default: stdout).
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// The four mapping layers: node counts and members per layer.
    Layers {
        #[arg(long)]
        db: PathBuf,
    },
    /// Leverage points: top nodes by betweenness centrality.
    Leverage {
        #[arg(long)]
        db: PathBuf,
        #[arg(long, default_value_t = 10)]
        top: usize,
    },
    /// Frictions: cut vertices (removal fragments the graph), overall and
    /// per layer (single points of failure).
    Friction {
        #[arg(long)]
        db: PathBuf,
    },
    /// Pressure path: shortest directed path between two nodes.
    Path {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        from: String,
        #[arg(long)]
        to: String,
    },
    /// Render the organization as a self-contained HTML board view.
    /// Also writes a fixed-shape receipt envelope (<out>.receipt.json).
    Board {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value = "OrganEyes board")]
        title: String,
        #[arg(long, default_value = "operator")]
        actor: String,
    },
    /// Recompute the content-address chain: graph digest, log chain, and
    /// deterministic re-run of the analytics. Optionally check a board
    /// receipt against recomputation.
    Verify {
        #[arg(long)]
        db: PathBuf,
        /// Path to a board receipt JSON to check.
        #[arg(long)]
        receipt: Option<PathBuf>,
    },
    /// Validate the store with pass/warn/fail severities. fail = structural
    /// (dangling endpoints, unknown relations, id-prefix mismatch);
    /// warn = soft (duplicate edges, self-loops, speculative nodes feeding
    /// analytics, single-source leverage claims). Exit 1 on any fail.
    Validate {
        #[arg(long)]
        db: PathBuf,
    },
    /// Export the store as panopticon-schema JSONL (nodes.jsonl/edges.jsonl).
    /// Round-trips through ingest with an identical graph digest.
    ExportGraph {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        nodes_out: PathBuf,
        #[arg(long)]
        edges_out: PathBuf,
    },
    /// Lanked: the sovereign professional-network graph (plugin module).
    /// Local JSON db, deterministic tie strengths, offline HTML render.
    Lanked {
        #[command(subcommand)]
        cmd: lanked::LankedCmd,
    },
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Db {
    store: GraphStore,
    log: FindingLog,
}

fn load_db(path: &PathBuf) -> Result<Db> {
    let text =
        fs::read_to_string(path).with_context(|| format!("reading db {}", path.display()))?;
    let mut db: Db = serde_json::from_str(&text).context("parsing db JSON")?;
    db.store.rebuild_index();
    Ok(db)
}

fn save_db(path: &PathBuf, db: &Db) -> Result<()> {
    let text = serde_json::to_string_pretty(db)?;
    fs::write(path, text).with_context(|| format!("writing db {}", path.display()))?;
    Ok(())
}

fn label(store: &GraphStore, id: &str) -> String {
    store
        .node(id)
        .map(|n| format!("{} ({})", n.label, id))
        .unwrap_or_else(|| id.to_string())
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Ingest { nodes, edges, db } => {
            let store = GraphStore::ingest(&nodes, &edges)?;
            let hist = store.confidence_histogram();
            let dbv = Db {
                store,
                log: FindingLog::new(),
            };
            save_db(&db, &dbv)?;
            println!(
                "ingested {} nodes, {} edges -> {}",
                dbv.store.nodes.len(),
                dbv.store.edges.len(),
                db.display()
            );
            let mut keys: Vec<Confidence> = hist.keys().copied().collect();
            keys.sort();
            for k in keys {
                println!("  confidence {k}: {}", hist[&k]);
            }
        }

        Cmd::Query {
            db,
            from,
            rel,
            depth,
            direction,
        } => {
            let dbv = load_db(&db)?;
            let store = &dbv.store;
            if store.node(&from).is_none() {
                anyhow::bail!("unknown node '{from}'");
            }
            let rels: Option<HashSet<String>> = rel
                .as_ref()
                .map(|r| r.split(',').map(|s| s.trim().to_string()).collect());
            match direction.as_str() {
                "both" => {
                    for (id, d) in query::neighborhood(store, &from, depth) {
                        println!("depth {d}: {}", label(store, &id));
                    }
                }
                "in" => {
                    let mut seen: HashSet<String> = HashSet::new();
                    let mut stack = vec![(from.clone(), 0usize)];
                    seen.insert(from.clone());
                    let mut out = vec![(from.clone(), 0)];
                    while let Some((cur, d)) = stack.pop() {
                        if d >= depth {
                            continue;
                        }
                        for e in store.in_edges(&cur) {
                            if let Some(r) = &rels {
                                if !r.contains(&e.rel) {
                                    continue;
                                }
                            }
                            if seen.insert(e.from.clone()) {
                                out.push((e.from.clone(), d + 1));
                                stack.push((e.from.clone(), d + 1));
                            }
                        }
                    }
                    out.sort();
                    for (id, d) in out {
                        println!("depth {d}: {}", label(store, &id));
                    }
                }
                _ => {
                    for (id, d) in query::reachable(store, &from, rels.as_ref(), depth) {
                        println!("depth {d}: {}", label(store, &id));
                    }
                }
            }
        }

        Cmd::Gaps { db, below } => {
            let dbv = load_db(&db)?;
            let threshold = Confidence::from_str(&below)
                .with_context(|| format!("bad confidence '{below}'"))?;
            let gaps = query::diligence_gaps(&dbv.store, threshold);
            if gaps.is_empty() {
                println!("no edges below {threshold}");
            }
            for e in gaps {
                println!(
                    "[{}] {} -[{}]-> {}  (source: {})",
                    e.confidence(),
                    e.from,
                    e.rel,
                    e.to,
                    e.source()
                );
            }
        }

        Cmd::Chains {
            db,
            target,
            max_depth,
        } => {
            let dbv = load_db(&db)?;
            let store = &dbv.store;
            if store.node(&target).is_none() {
                anyhow::bail!("unknown node '{target}'");
            }
            let chains = query::leverage_chains(store, &target, max_depth);
            if chains.is_empty() {
                println!("no leverage chains ending at {}", label(store, &target));
            }
            for (i, p) in chains.iter().enumerate() {
                println!(
                    "chain {} [weakest: {}]: {}",
                    i + 1,
                    p.weakest(),
                    query::format_path(p)
                );
            }
        }

        Cmd::Brief {
            db,
            target,
            judge,
            hypothesis,
        } => {
            let dbv = load_db(&db)?;
            let store = &dbv.store;
            let node = store
                .node(&target)
                .with_context(|| format!("unknown node '{target}'"))?;

            // ---- deterministic facts (the 95%) ----
            let mut facts = String::new();
            facts.push_str(&format!("SUBJECT: {} ({})\n", node.label, node.id));
            facts.push_str(&format!("TYPE: {:?}\n", node.node_type));
            if !node.attrs.is_empty() {
                facts.push_str(&format!(
                    "ATTRS: {}\n",
                    serde_json::to_string(&node.attrs).unwrap_or_default()
                ));
            }
            facts.push_str("\nDIRECT FINDINGS:\n");
            let mut findings: Vec<(&str, &str, Confidence)> = vec![];
            for e in store.out_edges(&target) {
                if e.rel == "has_finding" {
                    if let Some(f) = store.node(&e.to) {
                        findings.push((f.id.as_str(), f.label.as_str(), e.confidence()));
                    }
                }
            }
            findings.sort();
            if findings.is_empty() {
                facts.push_str("  (none)\n");
            }
            for (id, lab, c) in &findings {
                facts.push_str(&format!("  [{c}] {lab} ({id})\n"));
            }

            facts.push_str("\nLEVERAGE CHAINS ENDING HERE:\n");
            let chains = query::leverage_chains(store, &target, 4);
            if chains.is_empty() {
                facts.push_str("  (none)\n");
            }
            for p in chains.iter().take(10) {
                facts.push_str(&format!(
                    "  [weakest: {}] {}\n",
                    p.weakest(),
                    query::format_path(p)
                ));
            }

            facts.push_str("\nDILIGENCE GAPS TOUCHING SUBJECT:\n");
            let mut touched = 0;
            for e in query::diligence_gaps(store, Confidence::Confirmed) {
                if e.from == target || e.to == target {
                    facts.push_str(&format!(
                        "  [{}] {} -[{}]-> {} (source: {})\n",
                        e.confidence(),
                        e.from,
                        e.rel,
                        e.to,
                        e.source()
                    ));
                    touched += 1;
                }
            }
            if touched == 0 {
                facts.push_str("  (none)\n");
            }

            // ---- the 5%: judgment points behind the trait ----
            let j = judge_from_flag(&judge)?;
            println!("{facts}");
            if let Some(h) = hypothesis {
                let s = j.score_hypothesis(&h, &facts)?;
                println!("--- HYPOTHESIS SCORE [{}] ---", s.judge);
                println!("score: {:.2}", s.score);
                println!("verdict: {}", s.verdict);
                println!("basis: {}", s.basis);
            }
            if judge.to_ascii_lowercase() != "none" {
                let brief = j.write_brief(&format!("{} ({})", node.label, node.id), &facts)?;
                println!("\n{brief}");
            }
        }

        Cmd::Log {
            db,
            add,
            actor,
            kind,
            supersedes,
            old_claim,
            evidence,
            new_claim,
            claim,
            proof,
            class_scope,
            list,
            verify,
            intoto,
            out,
        } => {
            let mut dbv = load_db(&db)?;
            let did_add = add.is_some();
            if let Some(text) = add {
                let k = match kind.as_str() {
                    "finding" => finding_log::LogKind::Finding,
                    "fix-verification" => finding_log::LogKind::FixVerification {
                        claim: claim.clone().unwrap_or_else(|| text.clone()),
                        proof: proof.clone().unwrap_or_default(),
                        class_scope: class_scope.clone(),
                    },
                    "reversal" => finding_log::LogKind::Reversal {
                        supersedes_seq: supersedes
                            .with_context(|| "reversal requires --supersedes <seq>")?,
                        old_claim: old_claim
                            .clone()
                            .with_context(|| "reversal requires --old-claim")?,
                        evidence: evidence
                            .clone()
                            .with_context(|| "reversal requires --evidence")?,
                        new_claim: new_claim
                            .clone()
                            .with_context(|| "reversal requires --new-claim")?,
                    },
                    other => anyhow::bail!("unknown log kind '{other}'"),
                };
                let seq = dbv.log.append_kind(&actor, &text, k)?;
                save_db(&db, &dbv)?;
                println!("logged seq {seq} (kind {kind})");
            }
            if verify {
                dbv.log.verify()?;
                println!("chain OK ({} entries)", dbv.log.entries.len());
            }
            if list {
                for e in &dbv.log.entries {
                    let kind = match &e.kind {
                        finding_log::LogKind::Finding => "finding".to_string(),
                        finding_log::LogKind::FixVerification { class_scope, .. } => {
                            format!("fix-verification[{class_scope}]")
                        }
                        finding_log::LogKind::Reversal { supersedes_seq, .. } => {
                            format!("reversal->#{supersedes_seq}")
                        }
                    };
                    println!(
                        "#{} {} [{}] <{}> {} (hash {})",
                        e.seq,
                        e.ts_utc,
                        e.actor,
                        kind,
                        e.text,
                        &e.hash[..12]
                    );
                }
            }
            if !did_add && !list && !verify && !intoto {
                println!("nothing to do: pass --add, --list, --verify, or --intoto");
            }
            if intoto {
                let text = dbv.log.intoto_export()?;
                match &out {
                    Some(p) => {
                        fs::write(p, &text).with_context(|| format!("writing {}", p.display()))?;
                        println!("in-toto export written: {}", p.display());
                    }
                    None => println!("{text}"),
                }
            }
        }

        Cmd::Layers { db } => {
            let dbv = load_db(&db)?;
            for layer in Layer::all() {
                let nodes = layer_nodes(&dbv.store, layer);
                println!("{layer} ({} nodes)", nodes.len());
                for id in nodes {
                    println!("  {}", label(&dbv.store, &id));
                }
            }
        }

        Cmd::Leverage { db, top } => {
            let dbv = load_db(&db)?;
            println!("leverage points (betweenness centrality, directed):");
            for (id, score) in betweenness(&dbv.store).into_iter().take(top) {
                println!("  {score:8.2}  {}", label(&dbv.store, &id));
            }
        }

        Cmd::Friction { db } => {
            let dbv = load_db(&db)?;
            let cuts = cut_vertices(&dbv.store);
            println!("frictions — cut vertices (whole graph):");
            if cuts.is_empty() {
                println!("  (none: graph stays connected under any single removal)");
            }
            for id in cuts {
                println!("  {}", label(&dbv.store, &id));
            }
            println!("\nsingle points of failure per layer:");
            for layer in Layer::all() {
                let spof = layer_cut_vertices(&dbv.store, layer);
                println!("  {layer}: {}", spof.len());
                for id in spof {
                    println!("    {}", label(&dbv.store, &id));
                }
            }
        }

        Cmd::Path { db, from, to } => {
            let dbv = load_db(&db)?;
            match shortest_path(&dbv.store, &from, &to) {
                Some(nodes) => {
                    println!("pressure path ({} hops):", nodes.len() - 1);
                    for w in nodes.windows(2) {
                        let out = dbv.store.out_edges(&w[0]);
                        let rel = out.iter().find(|e| e.to == w[1]);
                        match rel {
                            Some(e) => println!(
                                "  {} -[{}]-> {}",
                                label(&dbv.store, &w[0]),
                                e.rel,
                                label(&dbv.store, &w[1])
                            ),
                            None => println!("  {}", label(&dbv.store, &w[0])),
                        }
                    }
                    println!("  {}", label(&dbv.store, nodes.last().unwrap()));
                }
                None => println!("no directed path from {from} to {to}"),
            }
        }

        Cmd::Board {
            db,
            out,
            title,
            actor,
        } => {
            let dbv = load_db(&db)?;
            let store = &dbv.store;
            let mut verdicts = verdict::leverage_verdicts(store, 5);
            verdicts.extend(verdict::friction_verdicts(store, &cut_vertices(store)));
            let gd = digest::graph_digest(store);
            let html = render_board(store, &title, &verdicts, &gd);
            fs::write(&out, html).with_context(|| format!("writing board {}", out.display()))?;
            let runs = analytics::digested_runs(store);
            let receipt = board::board_receipt(&title, &actor, store, &verdicts, &runs);
            let receipt_path = format!("{}.receipt.json", out.display());
            fs::write(&receipt_path, serde_json::to_string_pretty(&receipt)?)
                .with_context(|| format!("writing receipt {receipt_path}"))?;
            println!(
                "board written: {} ({} nodes, {} edges) + receipt {}",
                out.display(),
                dbv.store.nodes.len(),
                dbv.store.edges.len(),
                receipt_path
            );
        }

        Cmd::Verify { db, receipt } => {
            let dbv = load_db(&db)?;
            let store = &dbv.store;
            // 1. log chain
            dbv.log.verify()?;
            println!(
                "log chain OK ({} entries, head {})",
                dbv.log.entries.len(),
                dbv.log
                    .entries
                    .last()
                    .map(|e| e.hash[..12].to_string())
                    .unwrap_or_else(|| "GENESIS".to_string())
            );
            // 2. content address of the input graph
            let gd = digest::graph_digest(store);
            println!(
                "graph digest: {gd} ({} nodes, {} edges)",
                store.nodes.len(),
                store.edges.len()
            );
            // 3. deterministic re-run of the analytics, digested
            let runs = analytics::digested_runs(store);
            println!(
                "graph digest: {gd} ({} nodes, {} edges)",
                store.nodes.len(),
                store.edges.len()
            );
            for (name, d) in &runs {
                println!("{name} digest: {d}");
            }
            // 4. optional receipt check (shared with the H-15 tamper suite)
            if let Some(rp) = receipt {
                let text = fs::read_to_string(&rp)
                    .with_context(|| format!("reading receipt {}", rp.display()))?;
                let r: serde_json::Value = serde_json::from_str(&text)?;
                digest::verify_board_receipt(&gd, &runs, &r)?;
                println!("receipt {} matches recomputation", rp.display());
            }
            println!("VERIFY OK (code version {})", digest::CODE_VERSION);
        }

        Cmd::Validate { db } => {
            let dbv = load_db(&db)?;
            let store = &dbv.store;
            let mut fails: Vec<String> = vec![];

            // ---- fail: structural (fail-closed at ingest; re-checked here
            // against hand-edited db files) ----
            for (id, n) in &store.nodes {
                if !id.starts_with(n.node_type.id_prefix()) {
                    fails.push(format!("id '{id}' does not match type prefix"));
                }
            }
            for e in &store.edges {
                if !model::is_relation(&e.rel) {
                    fails.push(format!(
                        "edge {} -[{}]-> {}: unknown relation",
                        e.from, e.rel, e.to
                    ));
                }
                if store.node(&e.from).is_none() {
                    fails.push(format!("dangling edge endpoint '{}'", e.from));
                }
                if store.node(&e.to).is_none() {
                    fails.push(format!("dangling edge endpoint '{}'", e.to));
                }
            }

            // ---- warn: soft (named consumers live in store/verdict) ----
            let mut warns = store.soft_warnings();
            warns.extend(verdict::analytic_warnings(store));

            for f in &fails {
                println!("FAIL: {f}");
            }
            for w in &warns {
                println!("WARN: {w}");
            }
            println!(
                "validate: {} fail, {} warn ({} nodes, {} edges)",
                fails.len(),
                warns.len(),
                store.nodes.len(),
                store.edges.len()
            );
            if !fails.is_empty() {
                std::process::exit(1);
            }
        }

        Cmd::ExportGraph {
            db,
            nodes_out,
            edges_out,
        } => {
            let dbv = load_db(&db)?;
            let store = &dbv.store;
            let (nodes_text, edges_text) = store.to_panopticon();
            fs::write(&nodes_out, &nodes_text)
                .with_context(|| format!("writing {}", nodes_out.display()))?;
            fs::write(&edges_out, &edges_text)
                .with_context(|| format!("writing {}", edges_out.display()))?;
            println!(
                "exported {} nodes -> {}, {} edges -> {} (panopticon schema)",
                store.nodes.len(),
                nodes_out.display(),
                store.edges.len(),
                edges_out.display()
            );
        }

        Cmd::Lanked { cmd } => lanked::run(cmd)?,
    }
    Ok(())
}
