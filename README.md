# cli-diff

A Longest Common Subsequence (LCS) line-by-line file comparison tool in Rust. Produces unified diffs (`-u`, default) and compact change lists (`-c`) while adhering to POSIX exit codes (`0` identical, `1` differences found, `2` error).

---

## Architecture

```text
  file1, file2 --> [ Zero-Copy Line Slices: Vec<&str> ]
                                   |
                                   v
                   [ Bottom-Up LCS DP Table (M+1 x N+1) ]
                     dp[i][j] = LCS(old[i..], new[j..])
                                   |
                                   v
                   [ Forward Trace -> Vec<DiffOp<'a>> ]
                     Equal(&str) | Delete(&str) | Insert(&str)
                                   |
                                   v
                   [ Formatter: Unified (-u) | Compact (-c) ]
                   [ ExitCode: 0 (same) | 1 (diff) | 2 (err) ]
```

---

## Module Responsibilities

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | `DiffOp<'a>` representation, LCS dynamic programming table, forward traceback, and formatters. |
| `src/main.rs` | `clap` CLI options (`-u`, `-c`), file loading, and POSIX `0`/`1`/`2` exit codes. |
| `tests/cli.rs` | Integration tests for identical vs. modified files and exit codes. |

---

## Design Decisions & Trade-Offs

- **Zero-Copy Borrowed Edit Script (`DiffOp<'a>`):** Every diff operation borrows `&'a str` directly from the input buffers, avoiding string cloning during traceback.
- **Suffix DP Table (`(0..m).rev()`):** Filling the DP table bottom-up from the end allows the traceback to walk forward from `(0, 0)` directly in output order without reversing the final vector.
- **Deterministic Deletion-Before-Insertion Tie-Breaking:** Using `dp[i + 1][j] >= dp[i][j + 1]` emits `-old` lines before `+new` lines whenever a line is replaced, matching standard Git/GNU unified diff readability.

---

## Complexity & Performance Profile

| Metric | Complexity / Value | Notes |
| --- | --- | --- |
| Time Complexity | `O(M * N)` | Standard LCS over `M` and `N` lines. |
| Space Complexity | `O(M * N)` | Stores `(M + 1) * (N + 1)` DP lengths; zero string duplication. |

---

## Usage & Testing

```bash
cargo build --release
./target/release/cli-diff old.txt new.txt
./target/release/cli-diff -c old.txt new.txt

make test && make lint
```

---

## Key Engineering Learnings

- **Bottom-Up Suffix DP Eliminates Reverse Passes:** Computing `dp[i][j]` as the LCS of suffixes `old[i..]` and `new[j..]` makes forward reconstruction trivial and bug-free.
- **POSIX Diff Exit Codes:** Returning `1` when files differ (not `0`) is essential for CI scripts and automated regression checks.
