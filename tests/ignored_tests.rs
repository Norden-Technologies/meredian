//! The `#[ignore]` ledger gate: every ignored test is listed, with a tracking note, in
//! `tests/ignored-tests.ledger` — and the list cannot silently grow.
//!
//! # Why this exists
//!
//! `cargo test` reports an ignored test as `ignored`, which is honest but easy to stop
//! seeing: the count scrolls by, and a new `#[ignore]` added to dodge a red test looks
//! exactly like the eleven that are ignored because no CI machine has a compositor. So
//! the ledger is the list, this test is the gate, and the CI step runs it with
//! `--nocapture` so the whole table is printed on every run rather than only on failure.
//!
//! # Two directions, both enforced
//!
//! * An ignored test that is not in the ledger fails the gate. That is the "cannot
//!   silently grow" half.
//! * A ledger entry whose test is no longer ignored fails it too. Otherwise the ledger
//!   becomes a museum: a test that was re-enabled would keep its stale excuse forever,
//!   and the ledger would stop describing the suite.
//!
//! # The planted positive
//!
//! [`the_gate_catches_a_planted_unledgered_ignore`] runs the SAME parser and the SAME
//! diff over a synthetic source text with one unledgered `#[ignore]`. If the gate were a
//! function that always returned "in sync", that test would fail. It is the reason the
//! green run above it means something.
//!
//! # Scope
//!
//! `src/` and `tests/` are scanned, recursive, and `tests/fixtures/` is skipped: those
//! trees are synthetic inputs for other gates (deliberately broken files), not test code
//! of this repository. A literal mention in a comment or a doc string is not an ignored
//! test and is not matched — only a line whose first non-space text is the attribute.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The repository root, from cargo. Every reported key is relative to it.
const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// The ledger, as shipped.
const LEDGER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/ignored-tests.ledger");

/// The ledger's own path as it is written in every `#[ignore]` reason. Enforced below, so
/// a reader of the attribute always knows where the tracking note lives.
const LEDGER_POINTER: &str = "tests/ignored-tests.ledger";

/// Split so this file's own doc comment above cannot be mistaken for an ignored test by
/// the scanner it documents. THE SCANNER READS THIS FILE TOO.
const IGNORE_ATTR: &str = concat!("#[", "ignore");

/// Collect every `.rs` file under `dir`, recursively.
///
/// `fixtures/` directories are skipped: `tests/fixtures/` holds deliberately broken trees
/// consumed by other gates, and demanding a ledger entry for a planted file there would be
/// demanding the wrong thing. Hidden directories are walked like any other because
/// `src/` has none and a future one should still be seen.
fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
        .map(|entry| entry.expect("a readable directory entry").path())
        .collect::<Vec<_>>();
    let mut entries = entries;
    entries.sort();
    for path in entries {
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name == "fixtures") {
                continue;
            }
            rust_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// Every ignored test in one source text, keyed `<relative path>::<fn name>` with the
/// `#[ignore = "..."]` reason as the value.
///
/// A bare `#[ignore]` yields an EMPTY reason rather than an error here, because the caller
/// is what decides it is a failure (and reports it with the key, which this function does
/// not have yet). An attribute is only matched when the character after `ignore` is `]`,
/// `=` or whitespace, so `#[ignore_this]` is a different attribute.
fn ignored_in(rel: &str, text: &str) -> BTreeMap<String, String> {
    let lines = text.lines().collect::<Vec<_>>();
    let mut out = BTreeMap::new();
    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        let Some(rest) = trimmed.strip_prefix(IGNORE_ATTR) else {
            continue;
        };
        let boundary = rest.is_empty()
            || rest.starts_with(']')
            || rest.starts_with('=')
            || rest.starts_with(char::is_whitespace);
        if !boundary {
            continue;
        }
        let reason = parse_reason(rest).unwrap_or_else(|| {
            panic!(
                "{rel}:{}: the #[ignore] attribute is not a single-line `\"...\"` \
                 literal; keep it on one line so the ledger can read it",
                i + 1
            )
        });
        let name = next_fn_name(&lines[i + 1..]).unwrap_or_else(|| {
            panic!(
                "{rel}:{}: no `fn` within twelve lines of the #[ignore] attribute",
                i + 1
            )
        });
        let key = format!("{rel}::{name}");
        assert!(
            out.insert(key.clone(), reason).is_none(),
            "{rel}: {key} is ignored twice? The second attribute overwrote the first"
        );
    }
    out
}

/// The reason inside `= "..."`, or an empty string for a bare `#[ignore]`.
fn parse_reason(rest: &str) -> Option<String> {
    let rest = rest.trim_start();
    if rest.starts_with(']') {
        return Some(String::new());
    }
    let rest = rest.strip_prefix('=')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.rfind('"')?;
    Some(rest[..end].to_string())
}

/// The name of the first `fn` in `lines`, with visibility and modifiers stripped.
fn next_fn_name(lines: &[&str]) -> Option<String> {
    const PREFIXES: [&str; 6] = [
        "pub(crate) ",
        "pub ",
        "async ",
        "unsafe ",
        "const ",
        "extern \"C\" ",
    ];
    for line in lines.iter().take(12) {
        let mut text = line.trim_start();
        for prefix in PREFIXES {
            text = text.strip_prefix(prefix).unwrap_or(text);
        }
        let Some(rest) = text.strip_prefix("fn ") else {
            continue;
        };
        let name = rest
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect::<String>();
        if !name.is_empty() {
            return Some(name);
        }
    }
    None
}

/// The ledger: `<relative path>::<fn name>` -> tracking note, comments and blank lines
/// skipped. A duplicate key is a fixture-authoring mistake and panics.
fn parse_ledger(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim_end();
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        let Some((key, tracking)) = line.split_once('\t') else {
            panic!(
                "tests/ignored-tests.ledger:{}: expected `<path>::<test>\\t<tracking note>`, \
                 got: {line:?}",
                n + 1
            );
        };
        assert!(
            out.insert(key.to_string(), tracking.to_string()).is_none(),
            "tests/ignored-tests.ledger:{}: duplicate entry for {key}",
            n + 1
        );
    }
    out
}

/// The two-directional diff the gate asserts on, as data so the planted positive can run
/// the same code the real gate does.
fn diff(source: &BTreeMap<String, String>, ledger: &BTreeMap<String, String>) -> Vec<String> {
    let mut holes = Vec::new();
    for key in source.keys() {
        if !ledger.contains_key(key) {
            holes.push(format!("{key} (not in the ledger)"));
        }
    }
    for key in ledger.keys() {
        if !source.contains_key(key) {
            holes.push(format!("{key} (ledgered but no longer ignored)"));
        }
    }
    holes
}

/// Read every source file once. Sorted so the printed table is stable across runs.
fn ignored_tests_in_tree() -> BTreeMap<String, String> {
    let mut files = Vec::new();
    for dir in ["src", "tests"] {
        rust_files(&Path::new(ROOT).join(dir), &mut files);
    }
    let mut out = BTreeMap::new();
    for path in files {
        let rel = path
            .strip_prefix(ROOT)
            .expect("every file came from under the root")
            .to_string_lossy()
            .replace('\\', "/");
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
        out.extend(ignored_in(&rel, &text));
    }
    out
}

#[test]
fn every_ignored_test_is_ledgered_with_a_reason_and_a_tracking_note() {
    let source = ignored_tests_in_tree();
    let ledger = parse_ledger(
        &std::fs::read_to_string(LEDGER).unwrap_or_else(|e| panic!("cannot read {LEDGER}: {e}")),
    );

    // THE VISIBLE TABLE. CI runs this test with --nocapture, so this is the list a
    // reviewer reads, not a count.
    println!(
        "ignored tests: {} in source, {} in the ledger",
        source.len(),
        ledger.len()
    );
    for (key, reason) in &source {
        println!("  {key}");
        println!("    reason:   {reason}");
        println!(
            "    tracking: {}",
            ledger.get(key).map(String::as_str).unwrap_or("<MISSING>")
        );
    }

    for (key, reason) in &source {
        assert!(
            !reason.is_empty(),
            "{key}: #[ignore] must carry a reason (`#[ignore = \"...\"]`), not a bare attribute"
        );
        assert!(
            reason.contains(LEDGER_POINTER),
            "{key}: the reason must point at {LEDGER_POINTER}, so the justification is one hop \
             from the attribute. Got: {reason:?}"
        );
    }
    for (key, tracking) in &ledger {
        assert!(
            !tracking.trim().is_empty(),
            "{key}: the ledger entry needs a tracking note saying WHY it is ignored and where \
             it can be run"
        );
    }

    let holes = diff(&source, &ledger);
    assert!(
        holes.is_empty(),
        "the ignored-test ledger is out of sync with the source. Fix by adding/removing an \
         entry in tests/ignored-tests.ledger (and running the test where the reason applies), \
         never by deleting this gate:\n  {}",
        holes.join("\n  ")
    );
}

/// The planted positive: the same parser and the same diff, over a synthetic text with one
/// unledgered ignore. Proves the gate above can say "out of sync" at all.
#[test]
fn the_gate_catches_a_planted_unledgered_ignore() {
    // Built with `concat!` so this file's own source has no line that STARTS with the
    // attribute inside a string literal: the scanner reads this file too, and a line-based
    // parser cannot tell a string's contents from code.
    let planted = concat!(
        "#[test]\n",
        "#[",
        "ignore = \"planted on purpose; tracked in tests/ignored-tests.ledger\"]\n",
        "fn planted_ignored_test() {}\n",
    );
    let found = ignored_in("tests/planted.rs", planted);
    assert_eq!(
        found.keys().collect::<Vec<_>>(),
        vec!["tests/planted.rs::planted_ignored_test"],
        "the parser must find the planted attribute and pair it with the next fn"
    );

    // With no ledger entry the diff names it...
    let empty = BTreeMap::new();
    assert_eq!(
        diff(&found, &empty),
        vec!["tests/planted.rs::planted_ignored_test (not in the ledger)"],
        "an unledgered ignore must be reported"
    );

    // ...and with one it is clean, so the first assertion is not satisfied by a diff that
    // always reports something.
    let mut ledgered = BTreeMap::new();
    ledgered.insert(
        "tests/planted.rs::planted_ignored_test".to_string(),
        "planted".to_string(),
    );
    assert!(diff(&found, &ledgered).is_empty());
}

/// The scanner must not count prose. Every one of these lines mentions the attribute but is
/// not one, and a gate that counted them would demand ledger entries for comments.
#[test]
fn the_scanner_ignores_mentions_in_comments_and_doc_strings() {
    let prose = "\
// #[ignore = \"a comment is not an attribute\"]
/// #[ignore] in a doc comment is not an attribute either
//! and neither is this: #[ignore = \"module docs\"]
const _: &str = \"#[ignore] inside a string literal\";
#[ignore_this_is_a_different_attribute]
#[test]
fn not_ignored() {}
";
    assert!(
        ignored_in("tests/prose.rs", prose).is_empty(),
        "only a line whose first non-space text is the attribute counts"
    );
}
