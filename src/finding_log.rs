//! Append-only, hash-chained finding log.
//!
//! Every recorded finding links to the previous entry's hash, so the log is
//! tamper-evident: any edit or deletion breaks the chain. SHA-256 via the
//! `sha2` crate — no hand-rolled crypto, ever.

use crate::digest::{hex_encode, utc_now_iso};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Entry kind. The audit (R-1, R-9) found fix-verification entries that
/// claimed PROVEN while the defect register filed the bypass, and a ledger
/// whose schema could not express "we were wrong". Reversals are
/// first-class here, not defects: a wrong claim gets a reversal entry
/// naming what changed and why, linked to the original sequence number.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LogKind {
    /// An ordinary recorded finding.
    Finding,
    /// A fix claim. `class_scope` is `instance-only` until a dedicated
    /// re-attack signs off on the class; no entry may claim PROVEN before
    /// that. (R-1: proofs verify the instance, never the class.)
    FixVerification {
        claim: String,
        proof: String,
        #[serde(default = "default_class_scope")]
        class_scope: String,
    },
    /// Reversal of a wrong claim. `supersedes_seq` points at the original
    /// entry; the old claim, the evidence against it, and the new claim are
    /// all recorded. One book for claims and defeats.
    Reversal {
        supersedes_seq: u64,
        old_claim: String,
        evidence: String,
        new_claim: String,
    },
}

fn default_class_scope() -> String {
    "instance-only".to_string()
}

impl Default for LogKind {
    fn default() -> Self {
        LogKind::Finding
    }
}

/// One entry in the finding log.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub seq: u64,
    /// UTC ISO-8601 timestamp, set at append time.
    pub ts_utc: String,
    pub actor: String,
    pub text: String,
    #[serde(default)]
    pub kind: LogKind,
    pub prev_hash: String,
    pub hash: String,
}

impl LogEntry {
    fn compute_hash(
        seq: u64,
        ts_utc: &str,
        actor: &str,
        text: &str,
        kind: &LogKind,
        prev_hash: &str,
    ) -> String {
        let mut h = Sha256::new();
        h.update(prev_hash.as_bytes());
        h.update(seq.to_be_bytes());
        h.update(ts_utc.as_bytes());
        h.update(actor.as_bytes());
        h.update(text.as_bytes());
        // The kind is part of the hashed material: a finding silently
        // re-labeled as a fix-verification breaks the chain.
        let kind_json = serde_json::to_string(kind).unwrap_or_default();
        h.update(kind_json.as_bytes());
        hex_encode(&h.finalize())
    }

    fn new(
        seq: u64,
        ts_utc: String,
        actor: String,
        text: String,
        kind: LogKind,
        prev_hash: String,
    ) -> Self {
        let hash = Self::compute_hash(seq, &ts_utc, &actor, &text, &kind, &prev_hash);
        LogEntry {
            seq,
            ts_utc,
            actor,
            text,
            kind,
            prev_hash,
            hash,
        }
    }
}

/// The append-only log. Entries are never mutated in place.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FindingLog {
    pub entries: Vec<LogEntry>,
}

impl FindingLog {
    pub fn new() -> Self {
        FindingLog { entries: vec![] }
    }

    /// Append an entry of any kind. A reversal must name an existing
    /// sequence number; a fix-verification carries instance-only scope
    /// unless the caller explicitly widens it after a re-attack sign-off.
    pub fn append_kind(&mut self, actor: &str, text: &str, kind: LogKind) -> Result<u64> {
        if let LogKind::Reversal { supersedes_seq, .. } = &kind {
            if *supersedes_seq as usize >= self.entries.len() {
                anyhow::bail!(
                    "reversal names nonexistent seq {supersedes_seq} (log has {} entries)",
                    self.entries.len()
                );
            }
        }
        let seq = self.entries.len() as u64;
        let prev_hash = self
            .entries
            .last()
            .map(|e| e.hash.clone())
            .unwrap_or_else(|| "GENESIS".to_string());
        let entry = LogEntry::new(
            seq,
            utc_now_iso()?,
            actor.to_string(),
            text.to_string(),
            kind,
            prev_hash,
        );
        self.entries.push(entry);
        Ok(seq)
    }

    /// Verify the whole chain. Returns the first broken sequence number, if any.
    pub fn verify(&self) -> Result<()> {
        let mut prev = "GENESIS".to_string();
        for e in &self.entries {
            if e.prev_hash != prev {
                anyhow::bail!("chain broken at seq {}: prev_hash mismatch", e.seq);
            }
            let recomputed =
                LogEntry::compute_hash(e.seq, &e.ts_utc, &e.actor, &e.text, &e.kind, &e.prev_hash);
            if recomputed != e.hash {
                anyhow::bail!("chain broken at seq {}: hash mismatch (tampered?)", e.seq);
            }
            prev = e.hash.clone();
        }
        Ok(())
    }

    /// in-toto Statement v1 export of the log (audit R-3).
    ///
    /// Dual sha256 subjects: the canonical entry list and the chain head.
    /// UNSIGNED — `signature_scheme: "ed25519"` is declared honestly as
    /// DECLARED-UNSIGNED via `signed: false` and the honesty note. This
    /// export adds zero verification power beyond the hash chain it
    /// re-states; claiming otherwise would be the adoption-sprint cosign
    /// lie (audit R-8), and we do not do that here.
    pub fn intoto_export(&self) -> Result<String> {
        use crate::digest::{sha256_hex, utc_now_iso};
        let entries_json = serde_json::to_string(&self.entries)?;
        let head = self
            .entries
            .last()
            .map(|e| e.hash.clone())
            .unwrap_or_else(|| "GENESIS".to_string());
        let stmt = serde_json::json!({
            "_type": "https://in-toto.io/Statement/v1",
            "signature_scheme": "ed25519",
            "signed": false,
            "honesty_note": "DECLARED-UNSIGNED: no signature is attached and none is claimed. This export carries zero verification power beyond the hash chain it re-states.",
            "subject": [
                {"name": "finding-log-entries", "digest": {"sha256": sha256_hex(&entries_json)}},
                {"name": "chain-head", "digest": {"sha256": sha256_hex(&head)}},
            ],
            "predicateType": "https://organeyes.dev/finding-log/v1",
            "predicate": {
                "entries": self.entries.len(),
                "head_hash": head,
                "exported_at": utc_now_iso()?,
            }
        });
        Ok(serde_json::to_string_pretty(&stmt)?)
    }
}

// ============================================================================
// Contract finding record (workstream F, RFC-001).
//
// `docs/contracts/chain-format.md` is the single contract for hash-chained
// finding records. This section implements §2 byte-identically in Rust:
//
//   * same field names (`_seq`, `_prev_hash`, `_record_hash`)
//   * same genesis anchors (`GENESIS:empty`, `GENESIS:sha256:<hex>`)
//   * same canonicalization: sorted keys, compact separators, raw UTF-8
//     (`serde_json::to_string` without the `preserve_order` feature uses a
//     BTreeMap — byte-identical to Python
//     `json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False)`)
//   * same payload `"{prev}:{seq}:{canonical}"`, SHA-256 hex
//
// The legacy `LogEntry`/`FindingLog` above predate the contract and use a
// different hash construction; they are NOT the contract chain and are
// untouched by this section (main.rs and adversarial.rs still use them).
// The Python `integrity.py::verify_chain` is the arbiter (§3); the
// `finding_log::record` tests pin byte-identity against it.
// ============================================================================

use serde_json::Value;

/// Severity of a finding. snake_case on the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

/// Lifecycle status of a finding claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingStatus {
    /// Freshly recorded, not yet corroborated.
    Open,
    /// Corroborated by evidence.
    Verified,
    /// Superseded by a reversal entry.
    Reversed,
}

/// One finding record: id, timestamp, actor, claim text, severity, status,
/// plus the contract §2.1 prev-hash link and chain fields.
///
/// Underscore-prefixed chain fields are stripped before hashing (§2.1
/// `_strip_meta`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    pub id: String,
    /// UTC ISO-8601 timestamp (contract §1.2 field vocabulary).
    pub ts: String,
    pub actor: String,
    /// The claim text.
    pub claim: String,
    pub severity: Severity,
    pub status: FindingStatus,
    // --- contract §2.1 chain fields ---
    pub _seq: u64,
    /// `_record_hash` of the previous chained record, or a genesis anchor.
    pub _prev_hash: String,
    /// `sha256_hex(f"{_prev_hash}:{_seq}:{canonical}")`
    pub _record_hash: String,
}

impl Finding {
    /// Serialize without the `_`-prefixed chain fields (§2.1 `_strip_meta`).
    fn stripped(&self) -> Result<Value> {
        let v = serde_json::to_value(self)?;
        let mut map = match v {
            Value::Object(map) => map,
            _ => anyhow::bail!("finding serialized to a non-object"),
        };
        map.retain(|k, _| !k.starts_with('_'));
        Ok(Value::Object(map))
    }

    /// Contract §2.3 canonicalization. serde_json without `preserve_order`
    /// uses a BTreeMap: keys sort, separators are compact, non-ASCII stays
    /// raw UTF-8 — byte-identical to Python
    /// `json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False)`.
    ///
    /// Note: this struct carries no floats; the §2.4
    /// `{"$float": repr(f)}` normalization is N/A here.
    pub fn canonical(&self) -> Result<String> {
        Ok(serde_json::to_string(&self.stripped()?)?)
    }

    /// Contract §2.1 digest: `sha256_hex(f"{prev}:{seq}:{canonical}")`.
    pub fn record_hash(seq: u64, prev_hash: &str, canonical: &str) -> String {
        crate::digest::sha256_hex(&format!("{prev_hash}:{seq}:{canonical}"))
    }

    /// Build a record at `seq`, hashing over `prev_hash`.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: impl Into<String>,
        ts: impl Into<String>,
        actor: impl Into<String>,
        claim: impl Into<String>,
        severity: Severity,
        status: FindingStatus,
        seq: u64,
        prev_hash: impl Into<String>,
    ) -> Result<Self> {
        let prev_hash = prev_hash.into();
        let mut f = Finding {
            id: id.into(),
            ts: ts.into(),
            actor: actor.into(),
            claim: claim.into(),
            severity,
            status,
            _seq: seq,
            _prev_hash: prev_hash.clone(),
            _record_hash: String::new(),
        };
        let canonical = f.canonical()?;
        f._record_hash = Self::record_hash(seq, &prev_hash, &canonical);
        Ok(f)
    }

    /// First record of a fresh chain (§2.2: `_prev_hash = "GENESIS:empty"`).
    pub fn genesis(
        id: impl Into<String>,
        ts: impl Into<String>,
        actor: impl Into<String>,
        claim: impl Into<String>,
        severity: Severity,
        status: FindingStatus,
    ) -> Result<Self> {
        Self::new(id, ts, actor, claim, severity, status, 0, "GENESIS:empty")
    }

    /// Append to an in-memory chain. `_seq` = chain length; `_prev_hash` =
    /// the previous `_record_hash`, or `GENESIS:empty` for the first record.
    /// Returns the new record's sequence number.
    #[allow(clippy::too_many_arguments)]
    pub fn append_to(
        chain: &mut Vec<Finding>,
        id: impl Into<String>,
        ts: impl Into<String>,
        actor: impl Into<String>,
        claim: impl Into<String>,
        severity: Severity,
        status: FindingStatus,
    ) -> Result<u64> {
        let seq = chain.len() as u64;
        let prev_hash = chain
            .last()
            .map(|f| f._record_hash.clone())
            .unwrap_or_else(|| "GENESIS:empty".to_string());
        chain.push(Self::new(
            id, ts, actor, claim, severity, status, seq, prev_hash,
        )?);
        Ok(seq)
    }

    /// Contract §2.5 `verify_chain`: every record's `_seq` equals its
    /// 0-based index, `_prev_hash` links to the previous `_record_hash`
    /// (or a `GENESIS:` anchor at the head), and `_record_hash`
    /// recomputes. Fails on the first bad record.
    pub fn verify_chain(chain: &[Finding]) -> Result<()> {
        for (i, f) in chain.iter().enumerate() {
            let want_seq = i as u64;
            if f._seq != want_seq {
                anyhow::bail!(
                    "chain broken at index {i}: _seq is {} (expected {want_seq})",
                    f._seq
                );
            }
            let prev_ok = if i == 0 {
                f._prev_hash.starts_with("GENESIS:")
            } else {
                f._prev_hash == chain[i - 1]._record_hash
            };
            if !prev_ok {
                anyhow::bail!("chain broken at index {i}: _prev_hash mismatch");
            }
            let canonical = f.canonical()?;
            let recomputed = Self::record_hash(f._seq, &f._prev_hash, &canonical);
            if recomputed != f._record_hash {
                anyhow::bail!("chain broken at index {i}: _record_hash mismatch (tampered?)");
            }
        }
        Ok(())
    }
}

/// Contract record tests — run with `cargo test finding_log::record`.
#[cfg(test)]
mod record {
    use super::*;

    fn sample() -> Finding {
        Finding::genesis(
            "finding:test-001",
            "2026-10-10T00:00:00Z",
            "tester",
            "claim text",
            Severity::High,
            FindingStatus::Open,
        )
        .unwrap()
    }

    #[test]
    fn record_struct_matches_spec_fields() {
        // Mission fields: id, timestamp, actor, claim text, severity,
        // status, prev-hash link — plus the §2.1 chain fields.
        let v = serde_json::to_value(sample()).unwrap();
        let obj = v.as_object().unwrap();
        let mut keys: Vec<&str> = obj.keys().map(|k| k.as_str()).collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            vec![
                "_prev_hash",
                "_record_hash",
                "_seq",
                "actor",
                "claim",
                "id",
                "severity",
                "status",
                "ts"
            ]
        );
        assert_eq!(obj["severity"], "high");
        assert_eq!(obj["status"], "open");
        assert_eq!(obj["_seq"], 0);
        assert_eq!(obj["_prev_hash"], "GENESIS:empty");
        assert_eq!(obj["_record_hash"].as_str().unwrap().len(), 64);
    }

    #[test]
    fn record_canonical_is_byte_identical_to_python() {
        // Pinned against ~/workspace/compute/integrity.py `_canonical`:
        // json.dumps(obj, sort_keys=True, separators=(",", ":"),
        //            ensure_ascii=False). Any escaping/order difference
        // (e.g. serde_json `preserve_order`) fails this.
        let f = sample();
        assert_eq!(
            f.canonical().unwrap(),
            "{\"actor\":\"tester\",\"claim\":\"claim text\",\"id\":\"finding:test-001\",\"severity\":\"high\",\"status\":\"open\",\"ts\":\"2026-10-10T00:00:00Z\"}"
        );
    }

    #[test]
    fn record_hash_matches_python_arbiter() {
        // Pinned against integrity.py `append_chained` on the same record:
        // sha256_hex("GENESIS:empty:0:" + canonical).
        let f = sample();
        assert_eq!(
            f._record_hash,
            "909e8b7ab628611f73e3ce3a9a4b58dae98e1ce1a5968140d6f9a252bee04b74"
        );
    }

    #[test]
    fn record_unicode_stays_raw_utf8() {
        // §2.3: raw UTF-8, NOT \uXXXX-escaped. Pinned canonical + hash from
        // the Python arbiter.
        let f = Finding::genesis(
            "finding:test-002",
            "2026-10-10T00:00:01Z",
            "tester",
            "héllo wörld ☃",
            Severity::Critical,
            FindingStatus::Verified,
        )
        .unwrap();
        let canonical = f.canonical().unwrap();
        assert_eq!(
            canonical,
            "{\"actor\":\"tester\",\"claim\":\"héllo wörld ☃\",\"id\":\"finding:test-002\",\"severity\":\"critical\",\"status\":\"verified\",\"ts\":\"2026-10-10T00:00:01Z\"}"
        );
        assert_eq!(
            f._record_hash,
            "656385bc8a96d59f556508c5844f689b49f105dd3ea0e22ca2946c1f235726bb"
        );
    }

    #[test]
    fn record_chain_roundtrip_and_linkage() {
        let mut chain: Vec<Finding> = Vec::new();
        let seqs = [
            Finding::append_to(
                &mut chain,
                "finding:a",
                "2026-10-10T00:00:00Z",
                "alice",
                "first claim",
                Severity::Low,
                FindingStatus::Open,
            )
            .unwrap(),
            Finding::append_to(
                &mut chain,
                "finding:b",
                "2026-10-10T00:00:01Z",
                "bob",
                "second claim",
                Severity::Critical,
                FindingStatus::Verified,
            )
            .unwrap(),
            Finding::append_to(
                &mut chain,
                "finding:c",
                "2026-10-10T00:00:02Z",
                "carol",
                "third claim",
                Severity::Medium,
                FindingStatus::Reversed,
            )
            .unwrap(),
        ];
        assert_eq!(seqs, [0, 1, 2]);
        assert_eq!(chain[0]._prev_hash, "GENESIS:empty");
        assert_eq!(chain[1]._prev_hash, chain[0]._record_hash);
        assert_eq!(chain[2]._prev_hash, chain[1]._record_hash);
        assert!(Finding::verify_chain(&chain).is_ok());
    }

    #[test]
    fn record_tampered_claim_breaks_chain() {
        let mut chain: Vec<Finding> = Vec::new();
        Finding::append_to(
            &mut chain,
            "finding:a",
            "2026-10-10T00:00:00Z",
            "alice",
            "first claim",
            Severity::Low,
            FindingStatus::Open,
        )
        .unwrap();
        chain[0].claim = "edited claim".to_string();
        assert!(Finding::verify_chain(&chain).is_err());
    }

    #[test]
    fn record_tampered_seq_breaks_chain() {
        let mut chain: Vec<Finding> = Vec::new();
        Finding::append_to(
            &mut chain,
            "finding:a",
            "2026-10-10T00:00:00Z",
            "alice",
            "first claim",
            Severity::Low,
            FindingStatus::Open,
        )
        .unwrap();
        chain[0]._seq = 9;
        assert!(Finding::verify_chain(&chain).is_err());
    }

    #[test]
    fn record_tampered_prev_hash_breaks_chain() {
        let mut chain: Vec<Finding> = Vec::new();
        for id in ["finding:a", "finding:b"] {
            Finding::append_to(
                &mut chain,
                id,
                "2026-10-10T00:00:00Z",
                "alice",
                "claim",
                Severity::Low,
                FindingStatus::Open,
            )
            .unwrap();
        }
        chain[1]._prev_hash = "forged".to_string();
        assert!(Finding::verify_chain(&chain).is_err());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::digest::format_epoch_utc;

    #[test]
    fn append_and_verify_roundtrip() {
        let mut log = FindingLog::new();
        log.append_kind("tester", "first finding", LogKind::Finding)
            .unwrap();
        log.append_kind("tester", "second finding", LogKind::Finding)
            .unwrap();
        assert!(log.verify().is_ok());
        assert_eq!(log.entries.len(), 2);
        assert_eq!(log.entries[0].seq, 0);
        assert_eq!(log.entries[1].prev_hash, log.entries[0].hash);
    }

    #[test]
    fn tampering_breaks_verification() {
        let mut log = FindingLog::new();
        log.append_kind("tester", "first finding", LogKind::Finding)
            .unwrap();
        log.entries[0].text = "edited finding".to_string();
        assert!(log.verify().is_err());
    }

    #[test]
    fn epoch_formatting_spot_check() {
        // 2026-10-10T00:00:00Z
        assert_eq!(format_epoch_utc(1_791_590_400), "2026-10-10T00:00:00Z");
    }

    #[test]
    fn reversal_links_to_original_claim() {
        let mut log = FindingLog::new();
        log.append_kind("tester", "betweenness fix verified GREEN", LogKind::Finding)
            .unwrap();
        let seq = log
            .append_kind(
                "tester",
                "reversal: fix bypassed by duplicate-edge variant",
                LogKind::Reversal {
                    supersedes_seq: 0,
                    old_claim: "betweenness fix verified GREEN".to_string(),
                    evidence: "red-team variant with duplicate edges re-inflated the score"
                        .to_string(),
                    new_claim: "fix holds the instance only; class still open".to_string(),
                },
            )
            .unwrap();
        assert_eq!(seq, 1);
        assert!(log.verify().is_ok());
        match &log.entries[1].kind {
            LogKind::Reversal { supersedes_seq, .. } => assert_eq!(*supersedes_seq, 0),
            k => panic!("expected reversal, got {k:?}"),
        }
    }

    #[test]
    fn reversal_of_nonexistent_seq_rejected() {
        let mut log = FindingLog::new();
        let err = log
            .append_kind(
                "tester",
                "bogus reversal",
                LogKind::Reversal {
                    supersedes_seq: 7,
                    old_claim: "x".into(),
                    evidence: "y".into(),
                    new_claim: "z".into(),
                },
            )
            .unwrap_err();
        assert!(err.to_string().contains("nonexistent seq"));
    }

    #[test]
    fn fix_verification_defaults_to_instance_scope() {
        let mut log = FindingLog::new();
        log.append_kind(
            "tester",
            "cut-vertex guard landed",
            LogKind::FixVerification {
                claim: "cut-vertex guard landed".to_string(),
                proof: "adversarial suite 12/12".to_string(),
                class_scope: default_class_scope(),
            },
        )
        .unwrap();
        assert!(log.verify().is_ok());
        match &log.entries[0].kind {
            LogKind::FixVerification { class_scope, .. } => {
                assert_eq!(class_scope, "instance-only")
            }
            k => panic!("expected fix-verification, got {k:?}"),
        }
    }

    #[test]
    fn kind_change_breaks_chain() {
        // Re-labeling a finding as a verified fix must not verify clean.
        let mut log = FindingLog::new();
        log.append_kind("tester", "first finding", LogKind::Finding)
            .unwrap();
        log.entries[0].kind = LogKind::FixVerification {
            claim: "sneaky".into(),
            proof: "none".into(),
            class_scope: "class".into(),
        };
        assert!(log.verify().is_err());
    }

    #[test]
    fn legacy_entries_without_kind_still_load() {
        // Entries written before kinds existed deserialize as findings.
        let json = r#"{"seq":0,"ts_utc":"2026-10-10T00:00:00Z","actor":"op","text":"old","prev_hash":"GENESIS","hash":"abc"}"#;
        let e: LogEntry = serde_json::from_str(json).unwrap();
        assert!(matches!(e.kind, LogKind::Finding));
    }

    #[test]
    fn intoto_export_is_honestly_unsigned() {
        let mut log = FindingLog::new();
        log.append_kind("tester", "first finding", LogKind::Finding)
            .unwrap();
        let text = log.intoto_export().unwrap();
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["_type"], "https://in-toto.io/Statement/v1");
        assert_eq!(v["signature_scheme"], "ed25519");
        // the honesty that matters: no signature claimed, none implied
        assert_eq!(v["signed"], false);
        assert!(
            v["honesty_note"]
                .as_str()
                .unwrap()
                .contains("DECLARED-UNSIGNED")
        );
        assert!(
            v["honesty_note"]
                .as_str()
                .unwrap()
                .contains("zero verification power")
        );
        let subjects = v["subject"].as_array().unwrap();
        assert_eq!(subjects.len(), 2);
        for s in subjects {
            let d = s["digest"]["sha256"].as_str().unwrap();
            assert_eq!(d.len(), 64); // dual sha256 subjects
        }
        assert_eq!(v["predicate"]["entries"], 1);
    }
}
