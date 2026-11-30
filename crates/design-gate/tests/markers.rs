//! **An open question is a claim, and this repository checks its claims everywhere except there.**
//!
//! That sentence is [`stale-markers`]'s, written after a sweep that found six of twenty-nine
//! markers no longer agreeing with the prose under them. It named the cause exactly — *"nothing
//! anywhere notices that a question has been answered"* — retired the six, and built nothing. A
//! second sweep found five more of the same shape, which is what a diagnosis without a check
//! predicts.
//!
//! This is the check. It cannot tell that a question has been answered; nothing can, short of
//! reading. What it can do is make the marker mean one thing, hold the count where a reader can
//! see it move, and state the part no tool here can see at all.
//!
//! [`stale-markers`]: ../../../.yidam/decisions/stale-markers.yml

use design_gate::{ends_question, repo_root};
use std::path::{Path, PathBuf};

/// Every `.yml` under a directory, sorted.
fn yml(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d)
            .expect("the directory exists")
            .flatten()
        {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "yml") {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// Lines carrying the token, with whether each ends its paragraph.
fn markers(p: &Path) -> Vec<(usize, String, bool)> {
    let src = std::fs::read_to_string(p).expect("readable");
    let lines: Vec<&str> = src.lines().collect();
    lines
        .iter()
        .enumerate()
        .filter(|(_, l)| l.contains("[open]"))
        .map(|(i, l)| {
            let ends = ends_question(&lines, i);
            (i + 1, l.trim().to_string(), ends)
        })
        .collect()
}

/// **The token names a live question and nothing else.**
///
/// It did not. `yidam open-questions` reports a node as open if the bracketed token appears
/// anywhere in its bytes — the prelude warns about exactly this, calling it a property of the
/// node's *serialization* rather than of the node — so a node whose prose read *"That `[open]` is
/// closed"* was counted as open by the sentence announcing that it is not. Sixteen nodes were
/// reported; seven had a question.
///
/// The remedy the prelude names is a typed `claim_tag` property on the class. It was tried and
/// does not work in the pinned build: declaring `claim_tag: open` added an open *claim* and left
/// the node list unchanged, and declaring `claim_tag: verified` on a closed node did not remove it.
/// The declaration unions with the byte scan, so it can only add.
/// `.yidam/decisions/marker-count.yml`.
///
/// So the serialization is made truthful instead, which costs one convention: a retraction says the
/// question is closed without re-emitting the token.
///
/// **This check fails silent and something else catches what it misses.** `CLOSED` is six
/// phrasings; a retraction worded a seventh way carries `[open]` past it and nothing here says so.
/// What does say so is `crates/design-gate/tests/resolvers.rs`, where every live marker needs a row
/// in a hand-classified table and a row needs a marker — so a marker this check let through has no
/// row and fails there, loudly, by name.
///
/// The two were built three phases apart for different reasons and neither knew about the other
/// until `.yidam/decisions/unread-spelling.yml` went looking for which of the gate's vocabularies
/// fail silent. **A defence nobody knows about is one somebody removes**, so both files name it
/// now, and the assertion below is what keeps the naming true.
#[test]
fn no_retraction_re_emits_the_token() {
    const CLOSED: [&str; 6] = [
        "is closed",
        "closes",
        "was `[open]`",
        "used to end",
        "no longer",
        "has since closed",
    ];
    let root = repo_root();
    let mut bad = Vec::new();
    for p in yml(&root.join(".yidam/corpus")) {
        for (n, line, _) in markers(&p) {
            if CLOSED.iter().any(|c| line.contains(c)) {
                bad.push(format!("{}:{n}  {line}", p.display()));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "a sentence retracting a marker must not re-emit it:\n{}",
        bad.join("\n")
    );

    // the loud check that catches what six phrasings do not
    let resolvers = std::fs::read_to_string(root.join("crates/design-gate/tests/resolvers.rs"))
        .expect("readable");
    assert!(
        resolvers.contains("every marker needs a row, and a row needs a marker"),
        "the backstop for this check's silence is gone, and nothing else reports a retraction \
         worded in a phrasing `CLOSED` does not hold"
    );
}

/// **Five live questions, one to a node**, which is what the tool reports because the bytes and
/// the prose agree.
///
/// Three of them are the same kind and say so: `prior-art/ags`, `acquisition-binding` and
/// `orphaned-dialogue-branch` all ask what an author experienced or intended, which no artifact
/// records. Two more were duplicates of those and are now pointers.
///
/// It was seven for six phases. The two that arrived came from **outside the corpus**: they had
/// been sitting on class pages since the root commit in a spelling no tool reads, and
/// `.yidam/decisions/action-pages.yml` moved them somewhere countable. So that rise was the one
/// figure here that went up because something was *found* rather than because something was asked.
///
/// Then `declared-reach` closed `portable-object`'s and it was eight, and this heading and the one
/// on `most_of_the_open_questions_are_where_nothing_looks` both went on saying nine while the list
/// below held eight. It is nine again and the two sentences are true again, which is the worst way
/// for a figure to come right.
///
/// **And this rise is the ordinary kind, for the first time.** `.yidam/decisions/input-side.yml`
/// asked whether SCI1's icon bar was a game script or an engine feature — a question about
/// adventure games, raised by reading a source, answerable by reading another one that is already
/// retrieved and unread. Every previous movement in this count was a closure or a migration.
///
/// **It is eight, and the fall is the one this list had never had.** `control-transfer` closed
/// `actor/player-character`'s — the question asked in the root commit, about switching between
/// characters, answered by writing the game that asks it. `declared-reach` closed one before it, so
/// this is the second closure and the first of a question that was here from the beginning. The
/// list is shorter by its oldest member, which no other movement in this figure has ever been.
///
/// **And seven, one phase later, which has never happened twice running.** `adjacency` closed
/// `walkbox/scaled-polygon`'s with a measurement. Both closures were of questions
/// `.yidam/decisions/resolver-kind.yml` had sorted by what would close them, and both resolvers
/// were things somebody could go and do — so sorting the list turned it into a queue, which is the
/// classification stated as an outcome rather than as a hope.
///
/// **The headline on this test said eight while the list below held seven**, for one phase, which
/// is the defect `.yidam/decisions/retraction-reach.yml` is about arriving in the file that checks
/// for it. A figure in a sentence and a figure in an assertion are two copies, and only one of them
/// fails.
///
/// **It is three, and one of the testimony questions closed by testimony.** `prior-art/ags` asked
/// whether the tool Chris Jones named had shipped. `.yidam/decisions/forum-witnesses.yml` read the
/// plugin thread and a later statement that it was never finished. The other two testimony
/// questions ask what authors experienced, and the same reading only narrowed them.
///
/// **It is one, and a second testimony question closed by an artifact.**
/// `interaction/acquisition-binding` asked whether authors pay for AGS's missing pickup bundle.
/// The window it predicted is in a script, and `.yidam/decisions/ags-pickups.yml` read eleven
/// released games' scripts and found none shipped.
///
/// **It is none, and the third testimony question closed by an artifact.**
/// `failure-mode/orphaned-dialogue-branch` asked whether authors felt an orphaned dialog option as
/// a loss. A loss that is felt leaves a thread, a request or a fix, and
/// `.yidam/decisions/ags-dialogs.yml` read six released games' dialogs and their histories and found
/// orphans shipped in one game and never repaired in any. The corpus carries no question, which it
/// has never done since the root commit asked its first.
#[test]
fn the_corpus_carries_no_question_and_the_count_is_the_token_count() {
    let root = repo_root();
    let mut open: Vec<String> = Vec::new();
    for p in yml(&root.join(".yidam/corpus")) {
        let m = markers(&p);
        assert!(
            m.len() <= 1,
            "{}: {} markers — one question to a node keeps the count readable",
            p.display(),
            m.len()
        );
        if !m.is_empty() {
            open.push(
                p.strip_prefix(&root)
                    .unwrap()
                    .to_string_lossy()
                    .replace(".yidam/corpus/", ""),
            );
        }
    }
    assert_eq!(
        open,
        Vec::<String>::new(),
        "none. `failure-mode/orphaned-dialogue-branch` waited on testimony, and closed when \
         released games' dialogs and histories were read (`.yidam/decisions/ags-dialogs.yml`). \
         `interaction/acquisition-binding` waited on testimony too, and closed when released games' scripts were read \
         (`.yidam/decisions/ags-pickups.yml`). `world-flag/latched-flag` was \
         declined with a condition, and closed when seven phases had measured it \
         (`.yidam/decisions/latched-close.yml`). `prior-art/ags` waited on testimony too, and closed when the plugin thread \
         was read (`.yidam/decisions/forum-witnesses.yml`). `hotspot/static-region` was declined on a condition that two later decisions \
         overtook, and closed when it was re-read against them (`.yidam/decisions/drawn-boundary.yml`). \
         `puzzle/state-gate` reopened when a fifth specimen produced the multi-flag gate it had \
         been closed for lacking and was re-decided two phases later on grounds that do not \
         expire (`.yidam/decisions/unread-specimen.yml`, `.yidam/decisions/restated-guard.yml`)"
    );
}

/// **Three quarters of what this corpus still owes is invisible to every tool it has.**
///
/// `yidam open-questions` walks `.yidam/corpus/` and nothing else. The corpus holds **no live
/// marker** — nine, eight, six, seven, six, five, four, three, two, one, none. The falls were closures rather than the drift
/// this file has otherwise tracked; the rise was the first **reopening**, a question closed on a
/// census that had been reading four fifths of the specimens; and the last two falls were the last
/// question anybody could close by counting, and that reopening being re-decided.
///
/// **All of what is owed is in the records now.** The last corpus question waited on testimony and
/// closed when `ags-dialogs` read released games' dialogs instead. One was declined with a
/// condition and closed when `latched-close` finished measuring what the condition named. Another
/// waited on testimony and closed when `ags-pickups` read released scripts instead. A third
/// waited on testimony and closed when `forum-witnesses` read it. A
/// fifth was declined too, until re-reading it showed that `drawn-boundary` and the scene layer
/// had already overtaken its condition. That is how a declined question closes: someone re-reads it.
/// The decision records hold **19 across 18 files**, and they are counted as zero — by
/// `status`, by `due`, by the index, by everything. There was a third place and this file could
/// not see it either: twelve more sat on the class pages in a spelling nothing reads, which
/// `crates/design-gate/tests/pages.rs` now holds at zero. The migration happened quietly: as questions
/// got answered they were replaced by *"what this does not settle"* paragraphs in the record that
/// answered them, which is the right place to put them and a place nothing looks.
///
/// The number is pinned rather than fixed because fixing it is a change to a vendored binary, and
/// `.yidam/.vendor/` is read-only here by rule.
#[test]
fn most_of_the_open_questions_are_where_nothing_looks() {
    let root = repo_root();
    let (mut corpus, mut decisions, mut records) = (0, 0, 0);
    for p in yml(&root.join(".yidam/corpus")) {
        corpus += markers(&p).len();
    }
    for p in yml(&root.join(".yidam/decisions")) {
        let live = markers(&p).iter().filter(|(_, _, ends)| *ends).count();
        decisions += live;
        records += usize::from(live > 0);
    }
    assert_eq!((corpus, decisions, records), (0, 19, 18));
    assert_eq!(
        corpus * 100 / (corpus + decisions),
        0,
        "none of it is visible"
    );

    // It was (7, 23, 18) for two phases and the visible share then fell one point a phase — 23,
    // 22, 21, 20, 19 — every time for the same reason: a phase closes nothing in the corpus and
    // opens one in the record that settles it. This is the first phase to move it the other way,
    // and not by closing anything: `.yidam/decisions/action-pages.yml` found two questions that had
    // been outside the count since the root commit and put them where it can see them. Both halves
    // of the denominator are readable now — `.yidam/decisions/README.md` lists the record side by
    // record and line, and `crates/design-gate/tests/pages.rs` holds the class pages to zero.
    //
    // It has fallen back since, by the first mechanism again: nothing closed in the corpus and
    // records kept arriving. `action-pages` bought a point by making a hidden question visible,
    // which is a one-off; the drift is not. This comment tracked the fall as far as 16 and then
    // stopped, while the assertion above was re-pinned to 12 — so the series here is history and
    // the number to read is the one being asserted.
    //
    // `input-side` put it to 13, and by the mechanism nobody had used: it asked a question in the
    // corpus. Not found and moved, not closed elsewhere — asked, about adventure games, out of a
    // source. That is the only move that raises this share without widening the numerator by hand,
    // and it took eighty-eight phases to happen once.
    //
    // `control-transfer` put it back to 12 by the opposite move, which nobody had used either: it
    // **closed** one. The share falling is the ordinary drift and the cause is not — the corpus lost
    // a question by answering it rather than the records gaining one, and the two are
    // indistinguishable in this figure, which is worth knowing about a figure this file has tracked
    // for twenty phases. A ratio cannot tell progress from accumulation.
    //
    // 6, and the fall is a correction to the counter, not to the corpus. Nine questions that end a
    // block, right above `rationale:`, were seen by nothing here, and `design_gate::ends_question`
    // now sees them. They were all asked before this file counted anything.
}

/// **A question that ends a block is a question.** The counters here stopped a paragraph at a
/// blank line or the end of the file, and a block scalar also stops at the next key. Nine questions
/// sat in that position — the last paragraph of `decision:`, right above `rationale:` — and every
/// counter in this crate read past them, so the figures above were nine short from the day each was
/// written. `.yidam/decisions/marker-count.yml`.
#[test]
fn a_question_closing_a_block_is_counted() {
    let rec = "decision: |\n  Whether it pays. `[open]`\nrationale: |\n  \
               A sentence that names `[open]`\n  and goes on. Then a fact.\n\n  Last. `[open]`";
    let lines: Vec<&str> = rec.lines().collect();
    let live: Vec<usize> = (0..lines.len())
        .filter(|&i| ends_question(&lines, i))
        .collect();
    assert_eq!(
        live,
        [1, 6],
        "above a key, and at the end; not mid-paragraph"
    );

    let mut hidden = Vec::new();
    for p in yml(&repo_root().join(".yidam/decisions")) {
        let src = std::fs::read_to_string(&p).expect("readable");
        let lines: Vec<&str> = src.lines().collect();
        if (0..lines.len()).any(|i| {
            ends_question(&lines, i) && lines.get(i + 1).is_some_and(|n| !n.trim().is_empty())
        }) {
            hidden.push(p.file_stem().expect("named").to_string_lossy().into_owned());
        }
    }
    hidden.sort();
    // By record rather than by line, so an edit above a question does not move it. Nine at first;
    // `orphaned-lines` came off by being closed, and
    // `retraction-reach` by being counted; `line-format` and `parser-silence` by being closed, both by
    // `table-not-grammar`.
    assert_eq!(
        hidden,
        [
            "adjacency",
            "class-library",
            "control-transfer",
            "resolver-kind",
            "two-bars",
        ],
        "the questions the old rule could not see"
    );
}
