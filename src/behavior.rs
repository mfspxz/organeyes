//! Model-behavior ledger for Judge calls (Zack's standing order).
//!
//! Every Judge/model call appends one JSONL line: model name, prompt and
//! output token estimates, and BEHAVIOR notes (clean? CoT leak? empty?).
//! Field layout mirrors `~/workspace/model-behavior/LEDGER.md` (date,
//! model, behavior, evidence, routing implication) so the registry stays
//! consultable — routing consults measured behavior, not spec sheets.
//! A model earns its place by measured behavior.

use crate::digest::utc_now_iso;
use anyhow::{Context, Result};
use std::fs::OpenOptions;
use std::io::Write;

#[cfg(not(test))]
fn ledger_path() -> String {
    std::env::var("ORGANEYES_BEHAVIOR_LEDGER").unwrap_or_else(|_| {
        "/home/hatch/workspace/model-behavior/organeyes-judge.jsonl".to_string()
    })
}

#[cfg(test)]
fn ledger_path() -> String {
    // Tests never touch the real registry; appends are line-atomic.
    std::env::temp_dir()
        .join("organeyes-behavior-test.jsonl")
        .to_string_lossy()
        .to_string()
}

/// Rough token estimate: ceil(chars / 4). Labeled `_est` in the record —
/// never presented as a measured provider count.
pub fn estimate_tokens(text: &str) -> u64 {
    (text.chars().count() as u64 + 3) / 4
}

/// Heuristic CoT-leak sniff over common reasoning-dump markers.
/// Keyword-based and labeled `suspected` — a note, not a detector.
fn cot_leak_suspected(output: &str) -> bool {
    let o = output.to_lowercase();
    [
        "<think>",
        "chain of thought",
        "let me think",
        "my reasoning",
        "thinking:",
    ]
    .iter()
    .any(|m| o.contains(m))
}

/// Append one per-call record to the behavior ledger. Failures of the
/// ledger write propagate — a silent gap in the behavior record is worse
/// than a failed call.
pub fn log_judge_call(model: &str, prompt: &str, output: &str, notes: &str) -> Result<()> {
    let entry = serde_json::json!({
        "ts_utc": utc_now_iso()?,
        "model": model,
        "prompt_tokens_est": estimate_tokens(prompt),
        "output_tokens_est": estimate_tokens(output),
        "behavior": {
            "clean": !output.is_empty() && !cot_leak_suspected(output),
            "empty": output.is_empty(),
            "cot_leak_suspected": cot_leak_suspected(output),
            "notes": notes,
        },
        "evidence": "judge call via organeyes (ProviderJudge or NullJudge)",
        "routing_implication": "per-call record; consult ~/workspace/model-behavior/LEDGER.md for routing",
    });
    let path = ledger_path();
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .with_context(|| format!("opening behavior ledger {path}"))?;
    writeln!(f, "{}", serde_json::to_string(&entry)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_estimate_is_labeled_heuristic() {
        assert_eq!(estimate_tokens(""), 0);
        assert_eq!(estimate_tokens("abcd"), 1); // 4 chars -> 1
        assert_eq!(estimate_tokens("abcde"), 2); // ceil(5/4)
    }

    #[test]
    fn cot_leak_sniff_flags_think_blocks() {
        assert!(cot_leak_suspected("<think>hmm</think> final answer"));
        assert!(cot_leak_suspected("Chain of thought: first..."));
        assert!(!cot_leak_suspected(
            "SCORE: 0.8\nVERDICT: supported\nBASIS: x"
        ));
    }

    #[test]
    fn ledger_line_carries_all_required_fields() {
        let _ = std::fs::remove_file(ledger_path()); // fresh per run
        log_judge_call("test-model", "prompt text", "SCORE: 1.0", "unit test").unwrap();
        let text = std::fs::read_to_string(ledger_path()).unwrap();
        let v: serde_json::Value = serde_json::from_str(text.lines().last().unwrap()).unwrap();
        assert_eq!(v["model"], "test-model");
        assert!(v["prompt_tokens_est"].as_u64().unwrap() > 0);
        assert!(v["output_tokens_est"].as_u64().unwrap() > 0);
        assert_eq!(v["behavior"]["clean"], true);
        assert_eq!(v["behavior"]["empty"], false);
        assert_eq!(v["behavior"]["cot_leak_suspected"], false);
        assert!(v["ts_utc"].as_str().unwrap().ends_with('Z'));
        assert!(v["evidence"].as_str().is_some());
        assert!(v["routing_implication"].as_str().is_some());
    }

    #[test]
    fn empty_output_is_recorded_as_empty_not_clean() {
        let _ = std::fs::remove_file(ledger_path());
        log_judge_call("test-model", "p", "", "provider returned nothing").unwrap();
        let text = std::fs::read_to_string(ledger_path()).unwrap();
        let v: serde_json::Value = serde_json::from_str(text.lines().last().unwrap()).unwrap();
        assert_eq!(v["behavior"]["empty"], true);
        assert_eq!(v["behavior"]["clean"], false);
    }
}
