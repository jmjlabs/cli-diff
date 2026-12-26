#[cfg(feature = "wasm")]
pub mod wasm;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiffOp<'a> {
    Equal(&'a str),
    Delete(&'a str),
    Insert(&'a str),
}

/// Computes the Longest Common Subsequence (LCS) edit script between two slices of lines.
pub fn diff_lines<'a>(old: &[&'a str], new: &[&'a str]) -> Vec<DiffOp<'a>> {
    let m = old.len();
    let n = new.len();

    // DP table where dp[i][j] = LCS length of old[i..] and new[j..].
    let mut dp = vec![vec![0usize; n + 1]; m + 1];
    for i in (0..m).rev() {
        for j in (0..n).rev() {
            if old[i] == new[j] {
                dp[i][j] = dp[i + 1][j + 1] + 1;
            } else {
                dp[i][j] = dp[i + 1][j].max(dp[i][j + 1]);
            }
        }
    }

    let mut ops = Vec::with_capacity(m + n);
    let (mut i, mut j) = (0, 0);
    while i < m && j < n {
        if old[i] == new[j] {
            ops.push(DiffOp::Equal(old[i]));
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            ops.push(DiffOp::Delete(old[i]));
            i += 1;
        } else {
            ops.push(DiffOp::Insert(new[j]));
            j += 1;
        }
    }
    while i < m {
        ops.push(DiffOp::Delete(old[i]));
        i += 1;
    }
    while j < n {
        ops.push(DiffOp::Insert(new[j]));
        j += 1;
    }

    ops
}

pub fn has_differences(ops: &[DiffOp<'_>]) -> bool {
    ops.iter().any(|op| !matches!(op, DiffOp::Equal(_)))
}

/// Formats edit script in compact unified diff style.
pub fn format_unified(old_name: &str, new_name: &str, ops: &[DiffOp<'_>]) -> String {
    if !has_differences(ops) {
        return String::new();
    }
    let mut out = String::new();
    out.push_str(&format!("--- {old_name}\n+++ {new_name}\n"));
    let old_count = ops
        .iter()
        .filter(|o| !matches!(o, DiffOp::Insert(_)))
        .count();
    let new_count = ops
        .iter()
        .filter(|o| !matches!(o, DiffOp::Delete(_)))
        .count();
    out.push_str(&format!("@@ -1,{old_count} +1,{new_count} @@\n"));
    for op in ops {
        match op {
            DiffOp::Equal(l) => out.push_str(&format!(" {l}\n")),
            DiffOp::Delete(l) => out.push_str(&format!("-{l}\n")),
            DiffOp::Insert(l) => out.push_str(&format!("+{l}\n")),
        }
    }
    out
}

/// Formats only changed lines in classic `<` / `>` style.
pub fn format_compact(ops: &[DiffOp<'_>]) -> String {
    let mut out = String::new();
    for op in ops {
        match op {
            DiffOp::Equal(_) => {}
            DiffOp::Delete(l) => out.push_str(&format!("< {l}\n")),
            DiffOp::Insert(l) => out.push_str(&format!("> {l}\n")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_inputs_produce_no_diff() {
        let a = vec!["one", "two"];
        let ops = diff_lines(&a, &a);
        assert!(!has_differences(&ops));
        assert!(format_unified("a", "b", &ops).is_empty());
    }

    #[test]
    fn computes_minimal_lcs_deletions_and_insertions() {
        let old = vec!["a", "b", "c", "d"];
        let new = vec!["a", "x", "c", "d", "e"];
        let ops = diff_lines(&old, &new);
        assert_eq!(
            ops,
            vec![
                DiffOp::Equal("a"),
                DiffOp::Delete("b"),
                DiffOp::Insert("x"),
                DiffOp::Equal("c"),
                DiffOp::Equal("d"),
                DiffOp::Insert("e"),
            ]
        );
    }
}
