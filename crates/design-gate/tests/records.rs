//! **There are two corpora in this repository and the tooling knows about one.**
//!
//! | | `.yidam/corpus/` | `.yidam/decisions/` |
//! |---|---|---|
//! | files | 43 | **47** |
//! | bytes of `.yml` | 359 K | **316 K** |
//! | tagged claims | 559 | **321** |
//! | live open questions | 9 | **29** |
//! | citations out | 96 edges + 87 prose | **254** |
//!
//! They were 42 apiece when this file was written. The counting rule is stated in the row because
//! this repository has been bitten twice by a headline figure measured two ways — the corpus row
//! counts `.yml` only, and there are 31 Markdown files under `.yidam/corpus/` that it excludes and
//! `crates/design-gate/tests/pages.rs` is the gate for.
//!
//! `yidam status` says *43 nodes*. `graph-check` checks *43 instances*. `lint` lints them. The
//! index would index them. None of them is a decision record, and none of them is wrong to ignore
//! one: a node asserts something about point-and-click adventure games, a record asserts something
//! about what this project chose. They are different kinds and the vendored tooling is right to
//! count only the first.
//!
//! **`cli/v0.12.0` gave the records a reader**, which is half of what this file was written
//! because they did not have. `yidam decisions-log` lists all 6, newest first, with each
//! `summary:`. It is read-only, owns no REGEN block, and reads exactly the one field this
//! repository has never edited — see `no_record_has_changed_what_it_decided`. So the two indexes
//! of this directory are complementary rather than redundant: the command says what was decided,
//! and the file below says what is still owed.
//!
//! What is not right is that the second kind has had no gate at all while growing to the same
//! size as the first. [`markers.rs`] found the questions had migrated here; [`edges.rs`] found the
//! citations had — **113 of the corpus's 217 prose references now point into this directory
//! against 87 at another node**, a share that has risen in every phase since anything measured it.
//! This file is the gate for where they went.
//!
//! **One symptom is named here and deliberately not built.** The 321 claims in this directory are
//! absent from `yidam status`, which reports the corpus's tally as though it were the artifact's.
//! Counting them here would put a second figure beside the first under a different rule — the two
//! directories are tallied by different code, and this repository has twice been bitten by exactly
//! that (`.yidam/decisions/verb-count.yml`, where two of its own files disagreed on a headline
//! number for six phases). The honest fix is upstream in a binary this repository does not own.
//! It is written down and left.
//!
//! **And the counting rule earns its place on first contact.** There are 42 `[open]` tokens here
//! and **25 live questions**. The other seventeen were the word being discussed rather than used —
//! *"Four `[open]`s, all the same question"*, *"That `[open]` closes"* — which is precisely the
//! failure [`marker-count`] found in the corpus, where a node was reported open by the sentence
//! saying it was not. The rule it chose, that a live marker ends its paragraph, separates all 42
//! with no false positive on its first run against a body it was never tested on.
//!
//! [`marker-count`]: ../../../.yidam/decisions/marker-count.yml
//!
//! [`markers.rs`]: markers.rs
//! [`edges.rs`]: edges.rs

use design_gate::{ends_question, repo_root};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn records(root: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(root.join(".yidam/decisions"))
        .expect("the directory exists")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "yml"))
        .collect();
    out.sort();
    out
}

fn stem(p: &Path) -> String {
    p.file_stem()
        .expect("a name")
        .to_string_lossy()
        .into_owned()
}

/// What a record's prose points at, split by whether the spelling commits to being a path.
///
/// The distinction is not decoration and it is why this check took a second attempt. A record
/// writes `` `crates/design-gate/tests/markers.rs` `` and `` `markers.rs` `` in the same
/// paragraph, and writes `` `DialogScript.md` `` for a page of a manual that is not in this
/// repository at all. A markdown link and a token beginning with a top-level directory are
/// **citations**: written to be followed, and a failure to resolve one is rot. A bare backticked
/// name is a **mention**, which a reader resolves and a checker cannot. Treating mentions as
/// citations reported twenty-four findings and every one was wrong.
///
/// Records cite four kinds of thing where a corpus node cites two: sibling records, corpus nodes,
/// catalog entries, and **committed test files** — the last with no other check anywhere, so
/// renaming one silently unsources whatever `[verified]` claims rest on it.
fn references(src: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    let (mut cite, mut mention) = (BTreeSet::new(), BTreeSet::new());
    let keep = |s: &str| -> Option<String> {
        let s = s
            .split('#')
            .next()
            .unwrap_or("")
            .trim_end_matches(['.', ',']);
        (s.ends_with(".yml") || s.ends_with(".md") || s.ends_with(".rs")).then(|| s.to_string())
    };
    let rooted = |s: &str| {
        ["crates/", "design/", ".yidam/"]
            .iter()
            .any(|d| s.starts_with(d))
    };

    let b: Vec<char> = src.chars().collect();
    for i in 0..b.len().saturating_sub(1) {
        if b[i] == ']' && b[i + 1] == '(' {
            let t: String = b[i + 2..]
                .iter()
                .take_while(|c| **c != ')' && !c.is_whitespace())
                .collect();
            if let Some(t) = keep(&t) {
                cite.insert(t);
            }
        }
    }
    for chunk in src.split('`').skip(1).step_by(2) {
        if let Some(t) = keep(chunk.trim()) {
            if rooted(&t) { &mut cite } else { &mut mention }.insert(t);
        }
    }
    for w in src.split(|c: char| c.is_whitespace() || "()[],;\"".contains(c)) {
        if rooted(w) {
            if let Some(t) = keep(w) {
                cite.insert(t);
            }
        }
    }
    (cite, mention)
}

fn resolve(root: &Path, from: &Path, r: &str) -> Option<PathBuf> {
    [
        from.parent().unwrap_or(root).join(r),
        root.join(r),
        root.join(".yidam").join(r),
        root.join(".yidam/corpus").join(r),
    ]
    .into_iter()
    .find(|p| p.exists())
}

/// A live question: a line whose prose ends at the token, with the paragraph ending there too.
///
/// The convention is [`marker-count`]'s and it is the only reason the count is readable: a
/// retraction says the question is closed without re-emitting the token. It has been checked on
/// the corpus since `markers.rs` was written and never here, which is where 42 of the 49 markers
/// are.
///
/// [`marker-count`]: ../../../.yidam/decisions/marker-count.yml
fn questions(src: &str) -> Vec<(usize, String)> {
    let lines: Vec<&str> = src.lines().collect();
    lines
        .iter()
        .enumerate()
        .filter(|(i, _)| ends_question(&lines, *i))
        .map(|(i, _)| {
            // the sentence the marker ends, gathered backwards to the paragraph break
            let mut start = i;
            while start > 0 && !lines[start - 1].trim().is_empty() {
                start -= 1;
            }
            let text = lines[start..=i]
                .iter()
                .map(|l| l.trim())
                .collect::<Vec<_>>()
                .join(" ");
            (i + 1, text.trim_end_matches("`[open]`").trim().to_string())
        })
        .collect()
}

fn cites(root: &Path) -> BTreeMap<String, BTreeSet<String>> {
    let names: BTreeSet<String> = records(root).iter().map(|p| stem(p)).collect();
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for p in records(root) {
        let src = std::fs::read_to_string(&p).expect("readable");
        let me = stem(&p);
        let mut seen = BTreeSet::new();
        let (cite, mention) = references(&src);
        for r in cite.iter().chain(mention.iter()) {
            let Some(q) = resolve(root, &p, r) else {
                continue;
            };
            if q.extension().is_some_and(|x| x == "yml")
                && q.parent().is_some_and(|d| d.ends_with("decisions"))
            {
                let t = stem(&q);
                if t != me && names.contains(&t) {
                    seen.insert(t);
                }
            }
        }
        out.insert(me, seen);
    }
    out
}

/// The commit that first wrote a file, and the file as it stood there.
///
/// Needs real history. CI checks out with `fetch-depth: 0` for the commit-vocabulary gate, and
/// this is the second thing that depends on it; a shallow clone reports the truncation rather
/// than quietly passing.
/// Whether git is tracking this file at all.
///
/// A record being written right now has no commits, which is not the same condition as a clone
/// with no history — and the first version of this check could not tell them apart, so the first
/// new record after it was written made it panic with a message about shallow clones. Untracked is
/// checked separately and skipped: *"has this changed since the commit that wrote it"* is not yet
/// a question about a file no commit has written.
fn tracked(root: &Path, p: &Path) -> bool {
    let Ok(rel) = p.strip_prefix(root) else {
        return false;
    };
    std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "--error-unmatch", "--"])
        .arg(rel)
        .output()
        .is_ok_and(|o| o.status.success())
}

fn at_creation(root: &Path, p: &Path) -> Option<String> {
    let rel = p.strip_prefix(root).ok()?.to_string_lossy().into_owned();
    let log = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["log", "--format=%H", "--"])
        .arg(&rel)
        .output()
        .ok()?;
    let first = String::from_utf8_lossy(&log.stdout)
        .lines()
        .last()?
        .to_string();
    let show = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .arg("show")
        .arg(format!("{first}:{rel}"))
        .output()
        .ok()?;
    show.status
        .success()
        .then(|| String::from_utf8_lossy(&show.stdout).into_owned())
}

/// A record's `summary:` block, whitespace-flattened.
fn summary(src: &str) -> String {
    let Some(i) = src.find("\nsummary:") else {
        return String::new();
    };
    let rest = &src[i + 1..];
    let end = rest
        .match_indices('\n')
        .find(|(j, _)| {
            let line = rest[j + 1..].lines().next().unwrap_or("");
            !line.is_empty() && !line.starts_with(char::is_whitespace) && line.contains(':')
        })
        .map(|(j, _)| j)
        .unwrap_or(rest.len());
    rest[..end].split_whitespace().collect::<Vec<_>>().join(" ")
}

/// **The check that has teeth, pointed at the half of the artifact that never had one.**
///
/// `edges.rs` built this for corpus prose and its first finding was a reference written by the
/// commit that added it. Records carry more citations than nodes do and a wider range of target:
/// a renamed test file under `crates/` silently unsources a `[verified]` claim, and 23 records
/// cite one.
///
/// `forum-witnesses` moved the total from 819 to 826: its citations of two catalog entries, the
/// three nodes it revised and `ags-testimony`, and the one `ags-testimony` gained pointing back.
///
/// `ags-pickups` moved it from 863 to 868: its citations of the catalog entry, the node it closed
/// and the two records it follows, and the one `forum-witnesses` gained pointing back.
///
/// `forced-order` moved it from 880 to 887: its citations of the record it answers, the node and
/// catalog entry it rests on and the three records its grounds are, and the one `walked-in` gained
/// pointing back.
///
/// `revised-specimen` moved it from 887 to 895: its citations of the two records it answers, the
/// node whose count it moved, the specimen it points at and the files its measurements were read
/// from, and the one each of the two records gained pointing back.
///
/// `one-place` moved it from 895 to 900: its citations of the record it answers and the files its
/// measurements were read from, and the one `found-in` gained pointing back. One of those files is
/// a test no record had cited, which is the 91st.
///
/// `sums` moved it from 900 to 907: its citations of the record it answers, the catalog entry it
/// counted from, the three records its grounds are and the test that writes both shapes, and the
/// one `script-boundary` gained pointing back. The test is the 92nd.
///
/// `entrances` moved it from 907 to 913: its citations of the record it answers, the catalog entry
/// it read, two records its grounds are and the test that already shows the room form losing the
/// entrance, and the one `conversation-reduction` gained pointing back. The test was cited before.
///
/// `width-closes` moved it from 913 to 916 with no record of its own: two markers closed by the
/// records that had answered them, `second-game-width` citing `house-width` and `latched-close`,
/// and `measured-width` citing `latched-close`.
///
/// `twp-dialog-pages` moved it to 921: four paths of its own, to `unread-list`, the diary's
/// catalog entry and the two conversation instances, and one from the marker it closed.
///
/// `story-logic` moved it to 926: `declared-reach`, `delores-source`, `thimbleweed-park` and
/// `save-boundary`, and one from the marker it closed.
///
/// `marker-origin` moved it to 932: three paths of its own, to the three records whose question it
/// answers, and one from each marker it closed.
///
/// `index-install` moved it to 935: the config, the CI workflow and the record its marker closed,
/// one of them a test that mentions it.
///
/// `one-line-footing` moved it to 938: `footing.rs` twice, which two mentions count, and the
/// record its marker closed.
///
/// `struck-items` moved it to 941: the design document twice, which one mention counts, and the
/// record its marker closed.
///
/// `one-gate` moved it to 943: the specimen directory and the record its marker closed.
///
/// `dated-figures` moved it to 950: six records it cites by link, one of them through a test it
/// names, and the record its marker closed.
///
/// `one-play-through` moved it to 953: the two records it cites and the one its marker closed.
///
/// `presentation-outside` moved it to 960: five records, a corpus node and the design document,
/// and its pointer from the design document back to it.
///
/// `new-record-rule` moved it to 969: eight records and the gate test it added.
///
/// `fold-by-claim` moved it to 975: four records and two corpus nodes.
///
/// `one-proposal` moved it to 981: three records, both proposals in `design/` and the watermark
/// test, three of them paths no record had written before.
///
/// `withdrawal-grounds` moved it to 986: five records, one of them
/// `unwritten`, which no record had linked at that line before.
///
/// `index-unread` moved it to 989: three records, none of them a path no record had
/// written before.
///
/// `held-response` moved it to 994: five records, one of them the presenter's source,
/// which no record had written before.
///
/// `verbatim-labels` moved it to 996: `verb-names` and the menu's source, which no record had
/// written before.
///
/// `named-testimony` moved it to 1000: four, none of them a path no record had written
/// before.
///
/// `one-kind` moved it to 1004: four, one of them this crate's classifier, which no record
/// had written before.
///
/// `unformed-citations` moved it to 1008: four, none of them a path no record had written
/// before.
///
/// `no-comparative-edge` moved it to 1011: three, corpus paths no record
/// had written before.
///
/// `named-assertion` moved it to 1014: three, none of them a path no record had written
/// before.
///
/// `class-reason` moved it to 1017: three, none of them a path no record had written
/// before.
///
/// `once-declined` moved it to 1021 and the source files to 93: the checker's own library,
/// which no record had written before.
///
/// `threshold-outside` moved it to 1024: three, none of them a path no record had written
/// before.
///
/// `archetype-on-evidence` moved it to 1029: five, none of them a path no record had written
/// before.
///
/// `table-not-grammar` moved it to 1034 and the source files to 94: the forms table, which
/// no record had written before.
///
/// `second-character` moved it to 1036: two, none of them a path no record had written
/// before.
///
/// `kept-realizes` moved it to 1038: two, and three mentions, none of them a path no record had
/// written before.
///
/// `reconciler-noted` moved it to 1040: two, none of them a path no record had written
/// before.
///
/// `measured-shapes` moved it to 1045: five, none of them a path no record had written
/// before.
///
/// `no-identity-relation` moved it to 1053: eight, and two mentions, none of them a path no
/// record had written before.
///
/// `node-footing` moved it to 1056: three, none of them a path no record had written before.
///
/// `unreadable-in-prose` moved it to 1058: two, and one mention, none of them a path no record had
/// written before.
///
/// `class-questions-home` moved it to 1062: four, none of them a path no record had written
/// before.
///
/// `testimony-kind-named` moved it to 1066: four, none of them a path no record had written
/// before.
///
/// `role-shapes-any` moved it to 1068: two new, the specimen and the manual it cites as
/// catalog.
///
/// `gate-forms-held` moved it to 1073: five, none of them a path no record had written
/// before.
#[test]
fn every_path_written_in_a_record_resolves() {
    let root = repo_root();
    let (mut bad, mut total, mut mentions, mut tests) = (Vec::new(), 0, 0, BTreeSet::new());
    for p in records(&root) {
        let src = std::fs::read_to_string(&p).expect("readable");
        let (cite, mention) = references(&src);
        mentions += mention.len();
        for r in &cite {
            total += 1;
            if r.ends_with(".rs") {
                tests.insert(r.clone());
            }
            if resolve(&root, &p, r).is_none() {
                bad.push(format!("{}  ->  {r}", stem(&p)));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "a path written in a decision record must point at something:\n  {}",
        bad.join("\n  ")
    );
    assert_eq!((total, mentions, tests.len()), (1073, 170, 94));
}

/// **Seven of ninety records are cited by nothing, against three of forty-four nodes.**
///
/// It was sixteen when this check was written and ten when `action-pages` was written; that record
/// cited three of the ten, and every one of the three had been uncited for the same reason — the
/// file asking the question it answers had not been opened since the root commit.
///
/// The corpus's own orphan rule is `yidam lint`'s `orphan-in`, and `prose-edges` showed it finds
/// real defects — two edges owed and written. This layer has four times the orphan rate and no
/// rule at all.
///
/// It is not the same defect. A node with no incoming edge is cut out of the graph; a record with
/// no incoming citation may simply be the last word on something nothing else has needed. What it
/// cannot be is *unnoticed*, which is what it has been.
///
/// `story-logic` took `declared-reach` off the list. It answered that record's last marker, and
/// the marker cites it back.
///
/// `struck-items` took `settled-surface` off it the same way.
///
/// `role-shapes-any` took `binding-axes` off it: it answered that record's role-shape marker.
#[test]
fn a_record_nothing_cites_is_named() {
    let root = repo_root();
    let c = cites(&root);
    let cited: BTreeSet<&String> = c.values().flatten().collect();
    let mut alone: Vec<&String> = c.keys().filter(|k| !cited.contains(k)).collect();
    alone.sort();
    assert_eq!(
        alone,
        [
            "domain-computer",
            "edge-policy",
            "name-scoping",
        ],
        "seven, and `normal-form` is not here because the record it answers cites it back. \
         A phase that retracts an earlier `[open]` writes into the record that raised it, so \
         the newest record is cited by the oldest thing it touched on the day it lands — which \
         is the one way this list empties from the front. `held` stays for the reason it \
         arrived: it reconciles two standing positions rather than answering a question either \
         of them left open, so nothing had a marker to retract. Reconciling is the one kind of \
         work this list cannot see — and `input-side` showed a second for one phase: a phase \
         whose subject is a retrieval revises a corpus node rather than a record, so it touches \
         nothing here and lands uncited on the day it arrives. Both it and `class-library` came \
         off the front the ordinary way and one commit apart, which is the mechanism twice: \
         `class-library` read the documents `input-side` had named, and `input-side`'s marker \
         now cites the record that corrected it. `resolver-kind` came off it a third way and \
         the plainest: it sorted the open questions by what would close each, and the phase \
         that closed one cites the sorting rather than being cited by it. `control-transfer` \
         came off it the same way one commit later, which makes `resolver-kind` the first record \
         here to be cited by two consecutive phases for having sorted their work for them. \
         `line-format` came off it a fourth way and the only one that is not a phase answering \
         a question: `unread-specimen` cites it for the *shape* of its finding — a branch \
         naming its own form is a second copy of the specification — rather than for anything \
         it decided. A record can be pulled out of this list by being recognised, which is the \
         one exit that does not require somebody to have owed it something. And \
         `unread-specimen` landed uncited for the reason `input-side` did — its subject was corpus \
         nodes and test files, so it revised no record — and came off one phase later the way \
         `resolver-kind` did, cited by the phase whose material it corrected rather than by \
         anything it answered. Four times now, in four consecutive phases, and every time the \
         record that came off was one that had told a later phase what it was looking at — which \
         has stopped being a mechanism and become the ordinary way a record leaves this list. \
         `restated-guard` came off the way `line-format` did and by the very next phase: \
         `unbuilt-solver` went looking for a conclusion that had outlived its argument and \
         cites the record that named the shape, not anything it decided. Five in five \
         consecutive phases, and twice now for the shape rather than for the finding. `or-earns-it` \
         never joined it, which is a sixth route and the only one that takes effect on the day a \
         record lands: it found that two earlier records had closed on a premise that was false, \
         and correcting a record means writing into it, so `round-trip` and `normal-form` both \
         cite it before it has answered anybody's question. Every other exit needs a later phase \
         to come looking; this one is the record being wrong about something that was already \
         written down. And two came off at once for the first time, in one phase, by the two \
         routes that were already known: `held` raised a marker and `declared-edge` retracts it, \
         which is the ordinary mechanism; `unbuilt-solver` is cited for what it built, which is \
         `resolver-kind`'s. What is new is only that a phase can do both, and it can because \
         building the last component is what made the marker answerable. And `declared-edge` \
         never joined it either, the way `or-earns-it` did not: retracting a marker means writing \
         into the record that raised it, so `held` cites the phase that answered it on the day it \
         lands. Two records in three phases have skipped this list entirely, and both did it by \
         correcting something already written down rather than by answering a question — which \
         makes that the ordinary exit for a phase whose subject is this repository"
    );
    let edges: usize = c.values().map(|v| v.len()).sum();
    // `forum-witnesses` is the 101st and adds two edges: it cites `ags-testimony`, and
    // `ags-testimony`'s narrowing paragraph cites it back on the day it lands.
    //
    // `maker-tracker` is the 102nd and adds four: it cites `testimony`, `ags-testimony` and
    // `forum-witnesses`, and `forum-witnesses`'s correction cites it back on the day it lands.
    //
    // `puzzle-width` is the 103rd and adds two: it cites `second-game-width`, and that record's
    // narrowing paragraph cites it back on the day it lands.
    //
    // `house-width` is the 104th and adds two: it cites `puzzle-width`, and that record's
    // narrowing paragraph cites it back on the day it lands.
    //
    // `pq-acts` is the 105th and adds two: it cites `house-width`, and that record's narrowing
    // paragraph cites it back on the day it lands.
    //
    // `pq-stops` is the 106th and adds two: it cites `pq-acts`, and that record's narrowing
    // paragraph cites it back on the day it lands.
    //
    // `ags-pickups` is the 109th and adds three: it cites `ags-testimony` and `forum-witnesses`,
    // and `forum-witnesses`'s closing paragraph cites it back on the day it lands.
    //
    // `ags-dialogs` is the 110th and adds nine: it cites `ags-testimony`, `forum-witnesses`,
    // `maker-tracker`, `testimony` and `ags-pickups`, and the first four's closing paragraphs cite it
    // back on the day it lands.
    //
    // `forced-order` is the 111th and adds five: it cites `walked-in`, `refused-duration`,
    // `two-components` and `effect-list-semantics`, and `walked-in`'s two closed markers cite it
    // back on the day it lands.
    //
    // `revised-specimen` is the 112th and adds four: it cites `actor-position` and
    // `second-document`, and the marker each of them closed cites it back on the day it lands.
    //
    // `one-place` is the 113th and adds two: it cites `found-in`, and the marker it closed cites
    // it back on the day it lands.
    //
    // `sums` is the 114th and adds five: it cites `script-boundary`, `escape-hatch`,
    // `effect-list-semantics` and `duplication`, and the marker it closed cites it back on the day
    // it lands.
    //
    // `entrances` is the 115th and adds four: it cites `conversation-reduction`, `duplication` and
    // `sums`, and the marker it closed cites it back on the day it lands.
    //
    // `width-closes` adds three and no record: two stale markers closed by citing the records that
    // had answered them, one and two phases after they did.
    //
    // `twp-dialog-pages` is the 116th and adds two: it cites `unread-list`, and the marker it
    // closed cites it back on the day it lands.
    //
    // `story-logic` is the 117th and adds three: it cites `declared-reach` and `save-boundary`,
    // and the marker it closed cites it back on the day it lands.
    //
    // `marker-origin` is the 118th and adds six: it cites `marker-count`, `schema-deferral` and
    // `unread-clock`, and the three markers it closed cite it back on the day it lands.
    //
    // `index-install` is the 119th and adds two: it cites `inert-reports`, and the marker it
    // closed cites it back on the day it lands.
    //
    // `one-line-footing` is the 120th and adds two: it cites `carried-claims`, and the marker it
    // closed cites it back on the day it lands.
    //
    // `struck-items` is the 121st and adds two: it cites `settled-surface`, and the marker it
    // closed cites it back on the day it lands.
    //
    // `one-gate` is the 122nd and adds two: it cites `availability`, and the marker it closed
    // cites it back on the day it lands.
    //
    // `dated-figures` is the 123rd and adds seven: it cites `collected-verdict`, `duplication`,
    // `measured-width`, `effect-half`, `marker-origin` and `record-lifecycle`, and the marker it
    // closed cites it back on the day it lands.
    //
    // `one-play-through` is the 124th and adds three: it cites `story-logic` and `save-boundary`,
    // and the marker it closed cites it back on the day it lands.
    //
    // `presentation-outside` is the 125th and adds five: it cites `forty-eight`, `effect-half`,
    // `presentation-layer` and `refused-duration`, and the marker it closed cites it back on the day
    // it lands.
    //
    // `new-record-rule` is the 126th and adds eight: it cites `record-lifecycle`, the four records
    // the question named and the two that answered them by name, and the marker it closed cites it back.
    //
    // `fold-by-claim` is the 127th and adds four: it cites `record-layer`, `found-in` and
    // `verb-menu`, and the marker it closed cites it back.
    //
    // `one-proposal` is the 128th and adds three: it cites `moved-ground` and `second-document`, and
    // the marker it closed cites it back.
    //
    // `withdrawal-grounds` is the 129th and adds five: it cites `unwritten`, `escape-hatch`,
    // `verb-count` and `found-in`, and the marker it closed cites it back.
    //
    // `index-unread` is the 130th and adds three: it cites `index-install` and `inert-reports`,
    // and the marker it closed cites it back.
    //
    // `held-response` is the 131st and adds five: it cites `presentation-outside`,
    // `refused-duration`, `held` and `dismissed-hold`, and the marker it closed cites it back.
    //
    // `verbatim-labels` is the 132nd and adds two: it cites `verb-names`, and the marker it closed
    // cites it back.
    //
    // `named-testimony` is the 133rd and adds three: it cites `testimony` and `measured-width`,
    // and the marker it closed cites it back.
    //
    // `one-kind` is the 134th and adds three: it cites `inward-turn` and `record-layer`, and the
    // marker it closed cites it back.
    //
    // `unformed-citations` is the 135th and adds three: it cites `prose-edges` and
    // `marker-count`, and the marker it closed cites it back.
    //
    // `no-comparative-edge` is the 136th and adds three: it cites `priority-edge` and
    // `prose-edges`, and the marker it closed cites it back.
    //
    // `named-assertion` is the 137th and adds three: it cites `found-in` and
    // `binary-dimension`, and the marker it closed cites it back.
    //
    // `class-reason` is the 138th and adds two: it cites `class-evidence`, and the marker it
    // closed cites it back.
    //
    // `once-declined` is the 139th and adds three: it cites `orphaned-lines` and
    // `latch-default`, and the marker it closed cites it back.
    //
    // `threshold-outside` is the 140th and adds three: it cites `threshold-trigger` and
    // `effect-list-semantics`, and the marker it closed cites it back.
    //
    // `archetype-on-evidence` is the 141st and adds four: it cites `exit-archetype` and
    // `duplication`, and each marker it closed cites it back.
    //
    // `table-not-grammar` is the 142nd and adds four: it cites `parser-silence` and
    // `line-format`, and each marker it closed cites it back.
    //
    // `second-character` is the 143rd and adds two: it cites `control-transfer`, and the
    // marker it closed cites it back.
    //
    // `kept-realizes` is the 144th and adds two: it cites `two-components`, and the marker it
    // closed cites it back.
    //
    // `reconciler-noted` is the 145th and adds two: it cites `arrival-realizer`, and the marker it
    // closed cites it back.
    //
    // `measured-shapes` is the 146th and adds three: it cites `duplication` and `frame-width`, and
    // the marker it closed cites it back.
    //
    // `no-identity-relation` is the 147th and adds eight: it cites `delegation`, `hotspot-identity`,
    // `frame-width` and `measured-shapes`, the three markers it closed cite it back, and the third
    // close also points at `measured-shapes`.
    //
    // `node-footing` is the 148th and adds two: it cites `evidence-kinds`, and the marker it closed
    // cites it back.
    //
    // `unreadable-in-prose` is the 149th and adds two: it cites `class-library`, and the marker it
    // closed cites it back.
    //
    // `class-questions-home` is the 150th and adds three: it cites `action-pages` and `ontology`, and
    // the marker it closed cites it back.
    //
    // `testimony-kind-named` is the 151st and adds four: it cites `ags-testimony` and
    // `named-testimony`, and the marker it closed cites it back and points at `named-testimony`.
    //
    // `role-shapes-any` is the 152nd and adds two: it
    // cites `binding-axes`, and the marker it closed cites it back.
    //
    // `gate-forms-held` is the 153rd and adds five: it cites `frame-width`, `availability`,
    // `one-gate` and `verb-menu`, and the marker it closed cites it back.
    assert_eq!((c.len(), edges), (153, 601));
}

/// **The directory holding half the artifact had no index, and now the index is the listing.**
///
/// `.yidam/corpus/` and `.yidam/catalog/` each carry a README with a REGEN block. This directory
/// carried nothing, which is why 42 open questions have been unlistable: there was no command to
/// run and no file to open.
///
/// The block is generated here rather than by `yidam regen`, because a REGEN block is keyed to a
/// yidam subcommand and adding one is a change to a binary this repository does not own. The gate
/// is the same shape regardless — regenerate, compare, fail on stale — and the crate that already
/// hosts corpus hygiene hosts this too.
///
/// `REGEN=1 cargo test -p design-gate --test records` rewrites it.
#[test]
fn the_index_this_directory_never_had_is_current() {
    let root = repo_root();
    let readme = root.join(".yidam/decisions/README.md");
    let mut body = String::new();
    let c = cites(&root);
    let cited: BTreeSet<&String> = c.values().flatten().collect();

    body.push_str("## Open questions\n\n");
    body.push_str(
        "Every live `[open]` in this directory, which no yidam command can enumerate: they are\n\
         counted by `status` only when they sit in a corpus node. The convention is\n\
         [marker-count](marker-count.yml)'s — the token names a live question and a retraction\n\
         does not re-emit it.\n\n",
    );
    let mut total = 0;
    for p in records(&root) {
        let src = std::fs::read_to_string(&p).expect("readable");
        let qs = questions(&src);
        if qs.is_empty() {
            continue;
        }
        body.push_str(&format!("### [{}]({}.yml)\n\n", stem(&p), stem(&p)));
        for (line, text) in qs {
            total += 1;
            let one = text.split_whitespace().collect::<Vec<_>>().join(" ");
            let short = if one.chars().count() > 300 {
                format!("{}…", one.chars().take(300).collect::<String>())
            } else {
                one
            };
            body.push_str(&format!("- **:{line}** — {short}\n"));
        }
        body.push('\n');
    }
    body.push_str(&format!("**{total} open.**\n\n## What nothing cites\n\n"));
    body.push_str(
        "Records no other record points at. Not a defect on its own — a record may be the last\n\
         word on something nothing else has needed — but it is the shape `orphan-in` reports for\n\
         nodes, at four times the rate, and it had never been looked at.\n\n",
    );
    for k in c.keys().filter(|k| !cited.contains(k)) {
        body.push_str(&format!("- [{k}]({k}.yml)\n"));
    }

    // What a record rests on, which it has always declared in its own prose and which nothing
    // showed until `inward-turn` counted it. A path is cited when a filename follows it:
    // `catalog/delores-source.md` is evidence, `` `catalog/` `` is a sentence about the catalog.
    let cites_path = |src: &str, prefix: &str| {
        src.match_indices(prefix).any(|(i, _)| {
            src[i + prefix.len()..].starts_with(|ch: char| ch.is_ascii_alphanumeric())
        })
    };
    let (mut gate_alone, mut unfooted) = (Vec::new(), Vec::new());
    for p in records(&root) {
        let src = std::fs::read_to_string(&p).expect("readable");
        let document = cites_path(&src, "catalog/");
        let engine =
            cites_path(&src, "crates/reachability/") || cites_path(&src, "crates/game-format/");
        let gate = cites_path(&src, "crates/design-gate/");
        if gate && !document && !engine {
            gate_alone.push(stem(&p));
        } else if !gate && !document && !engine {
            unfooted.push(stem(&p));
        }
    }
    body.push_str("\n## What each record rests on\n\n");
    body.push_str(
        "A record cites a catalog entry, the engine crates, or the gate that reads this corpus,\n\
         and which it cites says what kind of question it answered. All three are legitimate.\n\
         The classification was derivable from the day this directory existed and nothing showed\n\
         it, which is [inward-turn](inward-turn.yml)'s finding; the run at the end of the first\n\
         list is the one that record holds as a tripwire.\n\n",
    );
    body.push_str("**On the gate and nothing else** — a question about this repository.\n\n");
    for k in &gate_alone {
        body.push_str(&format!("- [{k}]({k}.yml)\n"));
    }
    body.push_str(
        "\n**On no evidence path named here** — structural, or resting on the prelude.\n\n",
    );
    for k in &unfooted {
        body.push_str(&format!("- [{k}]({k}.yml)\n"));
    }

    let full = format!(
        "# decisions\n\n\
         A record is a claim about what this project chose and why. A [corpus\n\
         node](../corpus/README.md) is a claim about point-and-click adventure games. They are\n\
         different kinds, which is why `yidam status` counts 42 nodes and not 84, and why this\n\
         directory has its own gate instead of moving: `crates/design-gate/tests/records.rs`.\n\n\
         Everything below the line is generated. `REGEN=1 cargo test -p design-gate --test \
         records` rewrites it, and `cargo test` fails when it is stale.\n\n---\n\n{body}"
    );

    if std::env::var("REGEN").is_ok() {
        std::fs::write(&readme, &full).expect("writable");
    }
    let have = std::fs::read_to_string(&readme).unwrap_or_default();
    assert_eq!(
        have, full,
        "the index is stale — REGEN=1 cargo test -p design-gate --test records"
    );
    assert_eq!(total, 6, "live open questions in this directory");
}

/// **What a record decided has never changed. What it owes changes constantly, and the two are
/// different fields.**
///
/// The prelude's lifecycle for this directory is one sentence: *"Decision files are permanent
/// records — they are not updated when a decision is superseded, but a new decision may reference
/// a prior one by `id`."* This repository edits them. **Twenty-six of sixty-one have a commit
/// after the one that wrote them** — and correcting that sentence has been five of the twenty-six,
/// which is the shape of this whole directory.
///
/// Read against the rule that looks like a violation. Measured, it is not: **twenty-two of the
/// twenty-six kept their `summary:` byte-for-byte**, and the rest changed a *figure* —
/// `latch-default` went from `31 of 40` to `32 of 41` when a census defect was found in the
/// extractor that produced it. No record's decision has ever been revised. What the edits do is
/// keep the *account*: what the figures turned out to be, what the record left open, what closed
/// it later.
///
/// So the rule holds in the form that matters and this is the check for it. It also says why the
/// two indexes of this directory do not collide: `yidam decisions-log` reads `summary:`, which is
/// the field nothing here edits, and `.yidam/decisions/README.md` lists open questions, which live
/// entirely in the field that changes.
///
/// The one exception was named rather than excused, and carried the lesson: **a summary should not
/// hold a figure**, because a figure is the one thing in a record that can turn out to be wrong,
/// and the summary is the half the log reads.
///
/// **There are two now, and the second is the convention earning itself one phase later.**
/// `action-pages` put three figures in its summary — *"six answered by later phases, two by a tool
/// that shipped, one by a tense"* — and the first was wrong before the next phase ended: one of
/// the six was a live duplicate of a corpus marker, read as answered. The figures came out of the
/// summary and the summary moved. Both exceptions are corrected measurements and neither is a
/// changed mind, which is the rule holding rather than bending; what the second adds is that the
/// convention was written against exactly this and was not followed by the record written next.
#[test]
fn no_record_has_changed_what_it_decided() {
    let root = repo_root();
    let (mut moved, mut edited, mut uncommitted) = (Vec::new(), 0, Vec::new());
    for p in records(&root) {
        let now = std::fs::read_to_string(&p).expect("readable");
        if !tracked(&root, &p) {
            uncommitted.push(stem(&p));
            continue;
        }
        let then = at_creation(&root, &p).unwrap_or_else(|| {
            panic!("{}: no history — a shallow clone cannot run this", stem(&p))
        });
        if then == now {
            continue;
        }
        edited += 1;
        let (a, b) = (summary(&then), summary(&now));
        assert!(
            a.len() > 40 && b.len() > 40,
            "{}: the summary parse returned nothing, which would make this test agree with \
             itself about everything",
            stem(&p)
        );
        if a != b {
            moved.push(stem(&p));
        }
    }
    // 35 rather than 30 because `parser-silence`, `round-trip`, `calculators` and `normal-form`
    // were each extended after their `decide:` commit and before their phase settled — the gate
    // asked each a question its first draft did not answer, which is the gate working. Three of
    // the four were asked for a source and found one. What this check is for is a record whose
    // *summary* moved, and that is `moved` below.
    //
    // It counts what the history holds rather than what happened: `line-format` and
    // `class-library` were both extended the same way and both extensions were folded into their
    // `decide:` commits with `--amend`, so neither is here. That is the check reading the record it
    // was given, which is the only thing it can do — and a reason to prefer the amend, since a
    // record's history should be the phase's argument rather than the drafting of it.
    //
    // The thirty-fifth is `input-side`, and it is the other kind entirely: a later phase writing
    // into it, which is what `a_record_nothing_cites_is_named` calls the one way that list empties
    // from the front. `class-library` found the marker named a document two years too early to
    // answer it, and the correction went where the marker is. A record edited by the phase that
    // drafted it and a record edited by the phase that read it are both edits, and only the second
    // is the graph doing what it is for.
    //
    // Thirty-six and thirty-seven are a third kind and the plainest: `reads-like-writing` and
    // `restated-guard` each stated a ratio in prose — *third in five*, *fourth in six* — and both
    // were off by the same slip, a window counted from the wrong end. The figure is computed in
    // `subject.rs::the_last_eight_phases_mostly_re_read` now and the two sentences say what it
    // computes. Corrected measurements, like the two exceptions above and for the same reason: a
    // figure is the one thing in a record that can turn out to be wrong.
    //
    // The thirty-eighth is `held`, and it is the second kind again and the cleanest instance of
    // it: the record raised a marker it could not act on — *"an edge the build does not need is
    // exactly as visible as one it does"* — and `declared-edge` retracted it by writing the answer
    // where the question is. Nothing about the record changed except that one of its two open
    // questions stopped being open, which is the shape `marker-count` describes: a retraction does
    // not re-emit the token.
    //
    // The forty-first is `save-boundary`, the second kind once more: its one candidate for state no
    // predicate reads was answered by the graphical client, which put the inventory display's
    // quantities into the save and kept within-room position out of it. The closure went where the
    // question was, and the summary did not move.
    //
    // Forty-two to forty-four are the same sweep: `playable` and `engine-directory` were answered
    // by later phases that never wrote back, and `frame-width` gave a reason geometry had since
    // moved. Each was re-read and corrected where it stood.
    //
    // The forty-fifth is `unread-state`, and the second kind: it said a general check needed the
    // state vector to be data rather than a struct, and `readers.rs` built one on the struct by
    // destructuring it without `..`. The answer went where the question was.
    //
    // The forty-sixth is `marker-count`, and it is a correction to the rule this file counts with
    // rather than to a claim about games: a question that closes a block above the next key was
    // invisible to every counter here, nine of them were, and `ends_question` is the shared rule
    // that sees them. The record that defined a live marker is where the miss is written down.
    //
    // The forty-seventh is `orphaned-lines`, the second kind, and one of those nine: it left open
    // whether an orphaned refusal should be prevented, argued in the same paragraph that every
    // prevention was worse, and named the remedy it had built. Closing it wrote that down.
    //
    // The forty-eighth is `retraction-reach`, closed by a count rather than an argument: it asked
    // how often a record and its node disagree, and `drift.rs` holds the answer — 31 pairs of 241,
    // thirteen sentences with the node behind and eleven with the record behind.
    //
    // The forty-ninth is `binary-dimension`, the first kind, and one of those eleven: it called the
    // authoring cost of arity unmeasured after `arity-cost` had measured it. The answer was in
    // another record; the closure points there.
    //
    // The fiftieth to fifty-second are `named-condition`, `tier-split` and `resolver-kind`, each
    // edited for the first time, and all three for the same reason as the other eight of the ten
    // record-behind sentences, which had been edited before. Each sentence stays as written and a
    // paragraph under it, beginning *"Since corrected."*, says what a later node found. None of
    // the summaries moved; the one note that first landed in a `summary:` was moved out of it.
    //
    // The fifty-third is `testimony`, the first kind: it said the three AGS questions stay open,
    // labelled rather than retried, and `ags-testimony` retrieved the testimony and closed one.
    // A *"Since corrected."* paragraph says so above the sentence it corrects, and the summary
    // did not move.
    //
    // The fifty-fourth is `measured-width`, the first kind: it declined to choose between three
    // readings and named the game that would choose, and `second-game-width` measured one. The
    // correction is a paragraph under the `[open]` rather than a rewrite of it, and the record that
    // answered lands cited by the record it corrected, which is `or-earns-it`'s route.
    //
    // The fifty-fifth is `ags-testimony`, the same kind and the same route: it narrowed two AGS
    // questions and listed the leads unread, and `forum-witnesses` read them. A *"Since narrowed."*
    // paragraph follows the rationale, and the summary did not move.
    //
    // The fifty-sixth is `forum-witnesses`, the second kind: it called the all-off halt the one
    // dialog reachability condition AGS checks, and `maker-tracker` found that 3.5.1 made it a
    // warning. A *"Since corrected."* paragraph follows the sentence, and the summary did not move.
    //
    // The fifty-seventh is `second-game-width`, the first kind: it named the hint book as the next
    // reading and called the width in puzzles bounded, and `puzzle-width` opened the book and
    // measured the width. A *"Since narrowed."* paragraph follows the `[open]`, and the summary did
    // not move.
    //
    // The fifty-eighth is `puzzle-width`, the first kind and the same route: it left the question
    // of whose shape LSL5's is and named a second Sierra source, and `house-width` read three. A
    // *"Since narrowed."* paragraph follows the one that narrowed the marker, and the summary did
    // not move.
    //
    // The fifty-ninth is `house-width`, the first kind and the same route again: it named Police
    // Quest's stages as the next cut, and `pq-acts` made it by region. A *"Since narrowed."*
    // paragraph follows the one that narrowed the marker, and the summary did not move.
    //
    // The sixtieth is `pq-acts`, the first kind and the same route a third time: it named the
    // traffic stops as the next cut, and `pq-stops` made it. A *"Since narrowed."* paragraph
    // follows the `[open]`-bearing one, and the summary did not move.
    //
    // The sixty-first is `pq-stops`, the first kind and the same route a fourth time: it named Larry
    // by room as the next cut, and `larry-rooms` made it. A *"Since narrowed."* paragraph follows
    // the `[open]`-bearing one, and the summary did not move.
    //
    // The sixty-second is `larry-rooms`, the first kind for the last time: it left LSL5's wide acts
    // and the state at the joins, and `latched-close` measured both and closed the marker. A
    // *"Since closed."* paragraph follows the one that asked whether to close, and the summary did
    // not move.
    //
    // The sixty-third is `maker-tracker`, the first kind and edited for the first time: it named
    // running the released games' dialogs through something as the move left, and `ags-dialogs`
    // made it and closed the marker. A *"Since closed."* paragraph follows, and the summary did not
    // move.
    //
    // The sixty-fourth is `second-document`, edited for the first time: it asked whether a specimen
    // should be revised, and `revised-specimen` revised one and closed the marker on the same line.
    // The summary did not move.
    //
    // The sixty-fifth is `script-boundary`, edited for the first time: it said the cost of the cut
    // was unmeasured and needed game source, and `sums` counted it in seven released games and
    // closed the marker on the same line. The summary did not move.
    //
    // The sixty-sixth is `conversation-reduction`, edited for the first time: it asked whether an
    // exchange is ever entered from more than one place, and `entrances` found shipped games that
    // do and closed the marker on the same line. The summary did not move.
    //
    // The sixty-seventh is `unread-list`, edited for the first time: it left whether to read the
    // diary's dialogue posts to the next reader, and `twp-dialog-pages` read all five and closed
    // the marker on the same line. The summary did not move.
    //
    // The sixty-eighth is `declared-reach`, edited for the first time: it said the expansion was
    // linear without reading the code that reads the declarations, and `story-logic` read it,
    // found it linear, and closed the marker on the same line. The summary did not move.
    //
    // The sixty-ninth is `schema-deferral`, edited for the first time: it asked whether the corpus
    // should count deferrals, and `marker-origin` declined the field that would have made the
    // count a query and closed the marker on the same line. The summary did not move.
    //
    // The seventieth is `carried-claims`, edited for the first time: it asked whether a node
    // resting on one line should say so, and `one-line-footing` left that to `footing.rs` and
    // closed the marker on the same line. The summary did not move.
    //
    // The seventy-first is `collected-verdict`, edited for the first time: it asked whether a record
    // should carry figures at all, and `dated-figures` allowed them as readings and closed the marker
    // on the same line. The summary did not move.
    //
    // The seventy-second is `story-logic`, edited for the first time: it asked whether the corpus
    // should describe state kept across play-throughs, and `one-play-through` declared it out of
    // scope and closed the marker on the same line. The summary did not move.
    //
    // The seventy-third is `moved-ground`, edited for the first time: it asked whether `design/`
    // should hold a proposal that long, and `one-proposal` kept one document and closed the marker on
    // the same line. The summary did not move.
    //
    // The seventy-fourth is `unwritten`, edited for the first time: it asked whether the two
    // withdrawals were made for want of use, and `withdrawal-grounds` closed the marker on the same
    // line. The summary did not move.
    //
    // The seventy-fifth is `index-install`, edited for the first time: it asked whether any phase
    // would read the index, and `index-unread` closed the marker on the same line. The summary did
    // not move.
    //
    // The seventy-sixth is `presentation-outside`, edited for the first time: it asked whether a
    // response may hold the game, and `held-response` closed the marker on the same line. The
    // summary did not move.
    //
    // The seventy-seventh is `verb-names`, edited for the first time: it asked which side bends
    // where a template meets a label, and `verbatim-labels` closed the marker on the same line. The
    // summary did not move.
    //
    // The seventy-eighth is `priority-edge`, edited for the first time: it asked whether the
    // comparative tier wants a relationship, and `no-comparative-edge` closed the marker on the same
    // line. The summary did not move.
    //
    // The seventy-ninth is `class-evidence`, edited for the first time: it asked whether class prose
    // should state propositions, and `class-reason` closed the marker on the same line. The summary
    // did not move.
    //
    // The eightieth is `exit-archetype`, edited for the first time: it asked whether an archetype
    // per shape scales, and `archetype-on-evidence` closed the marker on the same line. The summary
    // did not move.
    //
    // The eighty-first is `line-format`, edited for the first time: it asked whether the reader
    // should be derived from the table, and `table-not-grammar` closed the marker on the same line.
    // The summary did not move.
    //
    // The eighty-second is `control-transfer`, edited for the first time: it asked whether the
    // vocabulary should pay for control transfer, and `second-character` closed the marker on the
    // same line. The summary did not move.
    //
    // The eighty-third is `arrival-realizer`, edited for the first time: it asked whether a
    // reconciler is a kind of subsystem, and `reconciler-noted` closed the marker on the same line.
    // The summary did not move.
    //
    // The eighty-fourth is `evidence-kinds`, edited for the first time since its decide: it asked
    // whether a claim inherits its source from its node, and `node-footing` closed the marker on the
    // same line. The summary did not move.
    //
    // The eighty-fifth is `class-library`, edited for the first time since its decide: it asked
    // whether the catalog should carry an unreadable state formally, and `unreadable-in-prose` closed
    // the marker on the same line. The summary did not move.
    //
    // `role-shapes-any` edited `binding-axes` for the first time, closing its role-shape marker.
    assert_eq!(
        edited,
        86,
        "records with a commit after the one that wrote them \
         ({} not yet committed, and not judged: {uncommitted:?})",
        uncommitted.len()
    );
    assert_eq!(
        moved,
        [
            "action-pages",
            "escape-hatch",
            "inert-reports",
            "latch-default"
        ],
        "a record may keep its account current; it may not restate what it decided. All four \
         moved a figure and none moved a decision — the third went stale without the record being \
         touched, because what changed was the thing it described, and the fourth held a \
         prediction, which is a figure that has not happened yet"
    );
}

/// **A later decision goes in a file of its own, and every one so far has.**
///
/// The prelude's lifecycle has two halves: a record is not updated when its decision is
/// superseded, and *"a new decision may reference a prior one by `id`."* `record-lifecycle`
/// measured the first half and left the second open: four `decide:` commits had edited a record
/// they did not write, and only a decision announced inside an old file would want a file of its
/// own.
///
/// Read, none had done that. **Every `decide:` commit that edits an existing record also adds a
/// new one**: nine commits, twelve edits. The new file holds the decision, and the old one was given
/// only the close of its question or the correction the new one found. The account is live and the
/// decision is new, which is the line `record-lifecycle` drew. `.yidam/decisions/new-record-rule.yml`
/// made it a check rather than a reading.
///
/// What it cannot see is a decision written into an old record under another verb. A `revise:` is
/// an account by its verb, and reading every one is not what a test is for.
#[test]
fn a_later_decision_is_a_new_record() {
    let root = repo_root();
    let log = std::process::Command::new("git")
        .args([
            "log",
            "--no-merges",
            "--no-renames",
            "--format=@%h %s",
            "--name-status",
            "--",
            ".yidam/decisions/",
        ])
        .current_dir(&root)
        .output()
        .expect("git");
    let log = String::from_utf8(log.stdout).expect("utf-8");
    let (mut commits, mut edits, mut bare) = (0, 0, Vec::new());
    for block in log.split('@').filter(|b| !b.trim().is_empty()) {
        let mut lines = block.lines();
        let head = lines.next().unwrap_or_default();
        if !head
            .split_once(' ')
            .is_some_and(|(_, s)| s.starts_with("decide:"))
        {
            continue;
        }
        let (mut added, mut modified) = (0, 0);
        for l in lines {
            let Some((status, path)) = l.split_once('\t') else {
                continue;
            };
            if !path.ends_with(".yml") || path.matches('/').count() != 2 {
                continue;
            }
            match status {
                "A" => added += 1,
                "M" => modified += 1,
                _ => {}
            }
        }
        if modified == 0 {
            continue;
        }
        commits += 1;
        edits += modified;
        if added == 0 {
            bare.push(head.to_string());
        }
    }
    assert!(
        bare.is_empty(),
        "a `decide:` commit edited an existing record and wrote no new one, so its decision lives \
         in a file that was about something else: {bare:?}"
    );
    assert_eq!(
        (commits, edits),
        (9, 12),
        "`decide:` commits that edited an existing record, and the edits"
    );
}
