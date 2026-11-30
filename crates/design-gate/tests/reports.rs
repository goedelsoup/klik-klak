//! **Three reports nag about one absence and none of them can be acted on from here.**
//!
//! `yidam status` has said *"index not initialized"* in every line since genesis. `yidam due`'s
//! index clock is one of three that *"can never come due"*. `yidam doctor` runs clean except for
//! a single warning, and the warning is the index. `yidam index-build` answers all three:
//!
//! > `index-build` needs the `index` feature — reinstall with `cargo install yidam --features index`
//!
//! and the pinned build's features are `reports, export-graph, tonpa, serve-http, vault-s3,
//! catalog-fetch`. The prelude's own kuten already knew: *"`due.index_after` — nobody holds one;
//! one corpus declined it in writing, because no released binary can build the index the clock
//! measures."* This repository was the second to decline it, which under that file's
//! pre-registration is data rather than an omission.
//!
//! **And it no longer declines it.** `.yidam/decisions/index-install.yml` declared the `index`
//! feature in `.yidam.toml`, so the pinned build compiles one that can build the index, and the
//! clock is declared. The index itself is local and git-ignored, so a clone sees none until it
//! builds one, and CI's light binary sees none at all.
//!
//! The other two clocks are answered for reasons of their own and the fourth is declared.
//! `.yidam/decisions/inert-reports.yml` carries all four.
//!
//! **The clocks are not in the same unit and nothing says so until you declare one.**
//! `questions_after` counts commits, `phases_after` counts days, and `catalog.ttl_days` is the only
//! one whose name carries its unit. An undeclared clock reports only that it is undeclared, so
//! there is exactly one way to learn the unit: set a value and read what `due` prints back. The
//! first draft of that record guessed days for both and was wrong about the one that matters.
//!
//! **What it then got wrong is the magnitude.** This header carried a reading — the oldest question
//! at 86 commits, a clock about to ring — that nothing derived and that is not the age of a
//! question: `clock.rs` ages the oldest at **genesis** and the report has never called it due. The
//! figure is gone from here because a test header is the last place a number should sit
//! unchecked. `.yidam/decisions/unread-clock.yml`.

use design_gate::{ends_question, repo_root};
use std::path::Path;

fn config(root: &Path) -> String {
    std::fs::read_to_string(root.join(".yidam/config.toml")).unwrap_or_default()
}

/// Live `[open]` markers, corpus and records, by the rules the two existing checks use.
fn owed(root: &Path) -> (usize, usize) {
    let (mut corpus, mut decisions) = (0, 0);
    for (dir, ends) in [(".yidam/corpus", false), (".yidam/decisions", true)] {
        let mut stack = vec![root.join(dir)];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).expect("readable").flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                    continue;
                }
                if p.extension().is_none_or(|x| x != "yml") {
                    continue;
                }
                let src = std::fs::read_to_string(&p).expect("readable");
                let lines: Vec<&str> = src.lines().collect();
                let n = lines
                    .iter()
                    .enumerate()
                    .filter(|(i, l)| l.contains("[open]") && (!ends || ends_question(&lines, *i)))
                    .count();
                *if ends { &mut decisions } else { &mut corpus } += n;
            }
        }
    }
    (corpus, decisions)
}

/// **Every clock is declared or declined, and the declines say why in the config itself.**
///
/// `due` reported three clocks with *"no interval declared and can never come due"* for 350
/// commits, and the report is right in a way that reads as an oversight and is not one: two of the
/// three could not mean anything here, and the third is worth having. One of the two can now.
///
/// * `index_after` — **declared**, at the kuten's proposed 25, in corpus files changed since the
///   build. It was declined while no pinned binary could build an index, and
///   `.yidam/decisions/index-install.yml` declared the `index` feature in `.yidam.toml`.
/// * `phases_after` — **declined on the unit.** It counts in days and a phase here lives minutes,
///   so declared at the kuten's 60 it reports a green light for a condition that cannot arise.
/// * `questions_after` — **declared**, at the `inquiry` kuten's proposed 100, in commits.
/// * `catalog.ttl_days` — already carried per entry, which the kuten records as the primary form.
///
/// The declines are in the file rather than only in the record because `due`'s own line — *"3
/// clock(s) have no interval declared and can never come due"* — cannot tell a decision from an
/// omission, and a reader hitting that line goes to the config first.
#[test]
fn every_due_clock_is_declared_or_declined_in_writing() {
    let root = repo_root();
    let cfg = config(&root);
    assert!(
        !cfg.is_empty(),
        ".yidam/config.toml does not exist, so `due` reports clocks that can never come due and \
         nothing says whether that is a decision"
    );
    for clock in ["index_after", "phases_after", "questions_after"] {
        assert!(
            cfg.contains(clock),
            "{clock} is neither declared nor declined in .yidam/config.toml"
        );
    }
    assert!(
        cfg.contains("questions_after = 100"),
        "the questions clock, declared at the inquiry kuten's proposed value"
    );
    assert!(
        cfg.contains("index_after = 25"),
        "the index clock, declared at the inquiry kuten's proposed value once the pin could build one"
    );
}

/// **The questions clock sees a sixth of what the repository owes, and it was a fifth.**
///
/// `yidam open-questions` walks `.yidam/corpus/` and nothing else, so the clock a declared
/// `questions_after` starts is a clock over 9 markers while 24 more sit in the decision records.
/// [`markers.rs`] measured that ratio and `.yidam/decisions/README.md` lists the larger share; what
/// this pins is that **declaring the clock does not widen it**, so a green `due` is a statement
/// about a sixth of the questions and the record says so — a share that falls with every record,
/// and it fell below a fifth here. `inert-reports` wrote *"a fifth, and shrinking"*; the fraction
/// is renamed rather than left to drift, because a fraction nobody re-derives is how every figure
/// this repository has had to correct got wrong.
///
/// **It went back above a sixth, by the numerator.** `input-side` asked a corpus question, which is
/// the one thing that widens this fraction without widening the clock, and it is the first phase in
/// eighty-eight to do it. The heading keeps *a sixth* because that is where the fraction has lived
/// and where it will return: one question against fifty-six records is not a trend reversing.
///
/// **And it widened a second way, which is new: a question came back.** `unread-specimen` found
/// that `puzzle/state-gate` had been closed on a census reading four of five specimens, and the
/// fifth writes the gate it was closed for lacking. A clock that counts open questions cannot
/// distinguish a question nobody has answered from one that was answered wrongly and has returned
/// — and the second is the more urgent of the two, because something downstream is resting on the
/// answer.
///
/// **And it fell to a twentieth by a closure.** `forum-witnesses` closed `prior-art/ags`'s question,
/// so the clock watches three. The name keeps *a sixth* for the reason given above, and the figure
/// is the assertion's.
///
/// **And to a thirtieth by another.** `latched-close` closed `world-flag/latched-flag`'s, so it
/// watches two.
///
/// **And to a fiftieth by a third.** `ags-pickups` closed `interaction/acquisition-binding`'s, so
/// it watches one.
///
/// **And to nothing by a fourth.** `ags-dialogs` closed `failure-mode/orphaned-dialogue-branch`'s,
/// the last, so the declared clock watches no question and everything owed is in the records it
/// cannot see.
///
/// [`markers.rs`]: markers.rs
#[test]
fn the_clock_that_is_declared_covers_a_sixth_of_what_is_owed() {
    let root = repo_root();
    let (corpus, decisions) = owed(&root);
    assert_eq!((corpus, decisions), (0, 24));
    assert_eq!(
        corpus * 100 / (corpus + decisions),
        0,
        "what a declared questions clock can see"
    );
}

/// **`doctor` runs in the gate, and its one warning is the one thing nobody here can fix.**
///
/// It had been referenced exactly once in this repository — in a `mise.toml` comment observing
/// that *"`yidam doctor` has no check for"* a corpus that failed to fetch. Somebody read it,
/// found it did not cover their case, and did not add it for the eleven cases it does: the
/// provenance pin, the binary the PATH resolves, how old the vendored prelude is, whether every
/// REGEN block holds what its generator produces, whether a catalog entry has expired, whether the
/// corpus is readable at all.
///
/// It exits 0 on a warning, so adding it to `mise run ci` gates on breakage and reports the rest.
#[test]
fn the_gate_runs_doctor() {
    let root = repo_root();
    let mise = std::fs::read_to_string(root.join("mise.toml")).expect("readable");
    let ci = mise
        .split("[tasks.ci]")
        .nth(1)
        .and_then(|s| s.split("\n[tasks.").next())
        .expect("a ci task");
    assert!(
        ci.contains("doctor"),
        "the full local gate does not run the report that answers whether anything is wrong — \
         `due`'s own closing line names it"
    );
}
