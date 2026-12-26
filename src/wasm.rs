use wasm_bindgen::prelude::*;

use crate::{DiffOp, diff_lines, format_compact, format_unified, has_differences};

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

/// Computes an LCS line diff between `old_text` and `new_text`.
#[wasm_bindgen]
pub fn run_diff(old_text: &str, new_text: &str, unified: bool) -> String {
    let old_lines: Vec<&str> = old_text.lines().collect();
    let new_lines: Vec<&str> = new_text.lines().collect();
    let ops = diff_lines(&old_lines, &new_lines);
    let added = ops
        .iter()
        .filter(|o| matches!(o, DiffOp::Insert(_)))
        .count();
    let deleted = ops
        .iter()
        .filter(|o| matches!(o, DiffOp::Delete(_)))
        .count();
    let equal = ops.iter().filter(|o| matches!(o, DiffOp::Equal(_))).count();
    let changed = has_differences(&ops);
    let formatted = if !changed {
        "(files are identical)".to_string()
    } else if unified {
        format_unified("a.txt", "b.txt", &ops)
    } else {
        format_compact(&ops)
    };
    format!(
        "{{\"changed\":{},\"added\":{},\"deleted\":{},\"equal\":{},\"output\":\"{}\"}}",
        changed,
        added,
        deleted,
        equal,
        escape_json(&formatted)
    )
}
