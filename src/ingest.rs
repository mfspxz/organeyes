//! Node JSONL file ingest — work order B-07.
//!
//! Reads a node-JSONL file from disk and parses it with
//! [`crate::model::node_jsonl`]. Parse failures are
//! [`NodeParseError`](crate::model::node_jsonl::NodeParseError)s carrying the
//! 1-based line number, the E_ code, and the file path (bound here); IO
//! failures surface as `E_IO` per `docs/contracts/errors.md`.

pub use crate::model::node_jsonl::NodeParseError;

use crate::model::node_jsonl;
use crate::model::Node;
use anyhow::{Context, Result};
use std::path::Path;

/// Parse every node line in the file at `path`.
///
/// Blank lines are skipped but keep their numbers; a duplicate id within
/// the file is `E_DUP` on the second occurrence's line; any malformed line
/// fails with its E_ code and 1-based line number. Errors print in the
/// errors.md human form, e.g.
/// `organeyes: data/nodes.jsonl:41: error[E_DUP]: duplicate id 'acme-corp'`.
pub fn parse_nodes_file(path: &Path) -> Result<Vec<Node>> {
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("E_IO: cannot read nodes file '{}'", path.display()))?;
    node_jsonl::parse_nodes_doc(&text)
        .map_err(|e| anyhow::Error::new(e.with_file(path.display().to_string())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn file_parse_binds_errors_to_path_and_line() {
        let dir = std::env::temp_dir().join("organeyes-b07-ingest-test");
        let _ = std::fs::create_dir_all(&dir);
        let p = dir.join("nodes.jsonl");
        let mut f = std::fs::File::create(&p).unwrap();
        writeln!(
            f,
            "{{\"id\":\"person:a\",\"type\":\"person\",\"label\":\"A\",\"layer\":\"human\"}}"
        )
        .unwrap();
        writeln!(f).unwrap(); // blank line 2 keeps its number
        writeln!(f, "{{\"id\":\"person:\",\"type\":\"person\",\"label\":\"B\"}}").unwrap();
        let err = parse_nodes_file(&p).unwrap_err();
        let msg = format!("{err:?}");
        assert!(msg.contains("error[E_SCHEMA]"), "got: {msg}");
        assert!(msg.contains(":3:"), "line 3 expected, got: {msg}");
        assert!(msg.contains(&p.display().to_string()), "got: {msg}");
    }

    #[test]
    fn missing_file_is_e_io() {
        let err = parse_nodes_file(Path::new("/no/such/nodes.jsonl")).unwrap_err();
        assert!(format!("{err:?}").contains("E_IO"));
    }
}
