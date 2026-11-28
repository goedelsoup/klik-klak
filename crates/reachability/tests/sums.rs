//! **What the sums shipped AGS games write cost in a language with no sums.**
//!
//! `.yidam/decisions/script-boundary.yml` drew the line where AGS's own declarative layer drew
//! it: nothing increments, and arithmetic is reached only through the script. It left open how
//! often a shipped game reaches through for a sum. `.yidam/decisions/sums.yml` counted them in
//! the seven released games of `.yidam/catalog/ags-game-sources.md`, and 11 of 114 arithmetic
//! statements are a sum on world state that a puzzle reads. They come in two shapes, and this file
//! writes each one in the format as it stands.
//!
//! The fixtures are this file's own. They are the shapes, not the games' text.

use game_format::{parse, resolve, Effect};
use reachability::analyse;

fn load(source: &str) -> game_format::Game {
    let (mut g, mut p) = parse(source, "fixture.game");
    p.extend(resolve(&mut g));
    assert!(p.is_empty(), "{p:?}");
    g
}

/// **A tally of three things done in any order is three flags and one `and`.**
///
/// Eight of the eleven sums are this shape: a count stepped by one at each of several sites, in
/// any order, and read against its top. The count is never needed. Which sites are done is the
/// state, and the threshold is a conjunction. Three flags give eight states, the same eight a
/// counter beside three once-only guards would give.
#[test]
fn a_tally_in_any_order_is_flags_and_a_conjunction() {
    let mut src = String::from("room yard \"The Yard\"\n");
    for h in ["a", "b", "c"] {
        src += &format!("flag  drilled-{h} latched \"hole {h} is drilled\"\n");
    }
    src += "\nroom yard\n  start\n";
    for h in ["a", "b", "c"] {
        src += &format!(
            "  hotspot ice-{h} \"the ice\"\n    use-with:\n      when  not drilled-{h}\n      \
             say   \"You drill.\"\n      do    set drilled-{h}\n"
        );
    }
    src += "  hotspot rig \"the rig\"\n    use-with:\n      \
            when  drilled-a and drilled-b and drilled-c\n      say   \"It runs.\"\n      \
            ending\n      else  \"Not yet.\"\n";
    let r = analyse(&load(&src));
    assert!(r.winnable);
    assert_eq!(
        r.states, 8,
        "every subset of the three holes, and nothing else"
    );
}

/// **A dial that wraps is one binding per value per direction, and that is the copy.**
///
/// The other shape is a selector stepped up and down through ten values and read by a puzzle.
/// With no sum, each step names the value it leaves and the value it reaches, so ten values and
/// two buttons are twenty bindings that differ only in two numbers. This test has to write them
/// with a loop, which the format has no way to do. The state is not what grows: the dial is ten
/// states either way.
#[test]
fn a_wrapping_dial_is_twenty_bindings_differing_in_two_numbers() {
    const N: i64 = 10;
    let mut src = String::from(
        "room cabin \"The Cabin\"\ncounter station 0..9 \"which station the set is tuned to\"\n\n\
         room cabin\n  start\n",
    );
    for (button, step) in [("up", 1), ("down", N - 1)] {
        src += &format!("  hotspot {button} \"the {button} button\"\n");
        for k in 0..N {
            src += &format!(
                "    use-with:\n      when  station = {k}\n      do    set station {}\n",
                (k + step) % N
            );
        }
    }
    src += "  hotspot set \"the set\"\n    look-at:\n      when  station = 5\n      \
            say   \"A voice, faint.\"\n      ending\n      else  \"Static.\"\n";
    let g = load(&src);
    let writes = g
        .bindings
        .iter()
        .filter(|b| {
            b.effects
                .iter()
                .any(|e| matches!(e, Effect::SetCounter(c, _) if c == "station"))
        })
        .count();
    assert_eq!(writes, 20);
    let r = analyse(&g);
    assert!(r.winnable);
    assert_eq!(r.states, 10, "the dial, and nothing else");
}
