---
name: Thimbleweed Park Development Diary
description: A near-daily record, 2015-2019, of a classic point-and-click adventure being designed and its engine being built, written by the people who invented the form.
type: other
obtained: true
retrieved: 2026-09-10
ttl_days: 1825
location:
  - kind: url
    value: https://blog.thimbleweedpark.com/archives.html
    description: "The complete archive index — 258 posts, Jan 2015 to Mar 2019, reverse chronological"
  - kind: url
    value: https://blog.thimbleweedpark.com/
    description: "The blog itself; every post cited below is `<slug>.html` under this host"
---

**A source of record, and the closest one this corpus will ever get to its own question.**
Thimbleweed Park was written by Ron Gilbert, Gary Winnick, David Fox and Jenn Sandercock —
the designers of *Maniac Mansion* and *Zak McKracken* — on an engine Gilbert wrote from
scratch between 2015 and 2017, and the diary is their own account of building it, posted as
they built it, with their own source code in it.

That matters because every other prior-art source here is at one remove. AGS is documented by
its maintainers but was not built by anyone who defined the form; SCUMM was, and its authoring
documentation was never released, so the corpus reads a reverse-engineered opcode list and an
encyclopedia article. This is the first source that is **both** primary and by the people who
invented the thing. For *what they built and why*, claims may be `[verified]`.

Two limits. It is a **development** diary: what is described is often in flight, and syntax
changes between posts (see the prefix change below). And the posts are written for backers, not
for engineers — code appears as illustration, never as specification, so a claim about what the
engine could *not* do is `[inference]` unless the text says so.

## What was read — 2026-09-10, twenty-two posts of 258

One of them was read a second time, two days later and for a different question; that reading is
its own section below.

The retrieval was aimed at one question: **what authoring surface did they build?**

**The decision, and it took fifteen days.** `engine.html` (Ron Gilbert, 5 Jan 2015) is the
second week of the project, and it ends: "I think my engine has everything I need... Except a
scripting language." Lua is rejected on syntax. Writing one is costed and declined — "I figured
it would take me about a month, but I'm not sure I want to eat up that much time." Squirrel is
chosen, with the intent "to modify the syntax a little to mimic how SCUMM laid out code for
rooms and objects."

`scripting_test.html` (20 Jan 2015) says what the month was for. Squirrel was not enough out of
the box and had to be extended before anything else happened: "one of the things I always liked
about SCUMM was how it handled multi-tasking. It was effortless to run scripts in different
threads and let objects handle themselves without cumbersome state engines or weird
co-routines. I just want to start a function and have it run until told otherwise... Squirrel
didn't have the ability 'out of the box'." Vincent Hamm wrote the proof of concept. And the
criterion, stated flatly: "The true test of a game scripting language is being able to do
powerful things with very little code."

**The shape of a room.** `ui_in_action.html` (17 Feb 2015) gives the first room script and the
reason for its shape: "I was having some issues with how Squirrel handled classes, so I ditched
the notion of rooms being classes and just made them simple tables/dictionaries... It also
allowed me to get rid of the `object { }` table that enclosed all the room's objects." So a
room is a table, an object is a table inside it, and a binding is a **field on the object named
after the verb**:

```
bankClock =
{
    name = "Clock"
    lookAt = function()
    {
        currentActor.say("It's who cares'o clock.")
    }
}
```

`pseudorooms.html` (5 Jan 2016) shows the same shape eleven months later with the verb slots
**prefixed** — `verbLookAt`, `verbUse`, `verbPickUp`, `verbWalkTo` — alongside ordinary author
data on the same table (`name`, `initState`, `flags`, `hotel_room`, `look_count`,
`flyers_left`). It also gives the room's own hooks, `enter`, `exit` and `initRoom`, and the
whole 110-room hotel built by a `for` loop over `definePseudoRoom`.

`switching_and_inventory.html` (9 Mar 2015) has the fullest single object, a stack of flyers
with a count, a state change at zero, and one verb slot calling another. `codemonkey2.html`
(Jenn Sandercock, 11 Jan 2016) has the same shape reached from the other end: a shared
`sewerValveSetup(this)` helper in `SewerHelpers.nut`, written because the alternative was
copy-paste across dozens of rooms.

## A second reading of one post — 2026-09-12

**`switching_and_inventory.html` was read in the first retrieval for the shape of an object and
not for either thing in its title.** It was opened again for
[actor/player-character](../corpus/actor/player-character.yml)'s question, which is the oldest in
this corpus, and it answers it directly.

**Switching.** The player changes character with the number keys **1 to 5**, and Gilbert confirms
"those will work in the final game as well". The interface for it did not exist: *"There is no UI
for the character switching yet, and we don't know exactly how we're going to do it, but it's
completely functional."* [verified] An icon in the upper corner that pops down a list of the
others is what they were considering.

**And the reason the obvious answer was refused is a budget.** *"Maniac Mansion had a New Kid verb
that displayed a list of the kids... We don't have the space for another verb."* [verified] So the
two games that shipped this, thirty years apart and by the same designers, put control transfer in
two different places — the verb bar and the keyboard — and **neither made it a binding on a
target**, which is the form
[control-transfer](../decisions/control-transfer.yml) found this format has nowhere to put.

**Per-character inventory.** Characters have individual inventories and what is picked up goes
into the active one. Asked whether the GIVE verb exists and whether transfers of items between
characters are necessary for puzzle solutions, Gilbert answers **"Yes to both questions"**.
[verified] That is a shipped game reporting the hand-off as load-bearing, and it is the thing
this format cannot express at all: an item here has three states and none of them is *in somebody
else's hands*.

`currentActor` appears in this entry's own first code sample — `currentActor.say("It's who
cares'o clock.")` — and is the mechanism for all of it: not a value an author sets and reads but a
**parameter every primitive is threaded through**, so `say`, `pickup` and the inventory panel all
mean *the character whose turn it is* without any author writing which. Reading it that way is a
reading rather than a quotation [inference]; the posts show its uses and never classify it.

**The lesson for this entry is about readings rather than about the source.** A post can be read,
recorded as read, and still hold the answer to a question asked later — because a retrieval is
aimed, and this one was aimed at *what authoring surface did they build?* The unread list below
says which posts nobody has opened. Nothing says what an opened post was not looked at for, and
this is the first instance of that mattering. `.yidam/decisions/control-transfer.yml`.

**The room file, which is a different thing.** `tool_names.html` (14 Mar 2015) and `wimpy.html`
(16 Mar 2015) describe **Wimpy**, the successor to SCUMM's FLEM: a standalone editor that reads
and writes a room's `.JSON` file. The file is quoted in full form and **contains no behaviour
at all** — `background`, `name`, `sheet`, and per object `hotspot`, `pos`, `zsort`,
`animations`, `prop`, and the two that matter most here, `usepos` and `usedir`. Walk boxes are
in the same tool: FLEM "allowed the game programmers to define objects, object states and the
walk boxes", and `roadmap1.html` (7 Apr 2015) lists "Walk boxes - The editor part of the task is
done".

**What a save can hold.** `savegame.html` (19 Oct 2015) is the single most useful post here and
it is about state, not saving. Five things are saved: global variables, per-room locals,
per-actor locals, and internal actor and object state. Everything else is rebuilt: "When a game
loads, I just re-enter the room." Three consequences are stated outright — game globals had to
be moved into one table (`g.talked_to_sheriff`) because there was no other way to tell them from
the interpreter's; **a running thread cannot be saved** ("I looked at the Squirrel source code
and I don't see an easy way to serialize and recreate a running thread"), so global threads are
simply not saved and local ones are killed on exit and restarted by `enter`; and **you cannot
save inside a cut-scene**, so the engine silently saves just before one and a save during it
restores to that point. A real savegame file is quoted, with real variable names.

**The verbs.** No post enumerates the set. `freewriting.html` (1 Dec 2015) names six while
arguing about keyboard mapping — "Open being 'O', Close being 'C', use being 'U'" and "the
first letter matching the verb has some issues, mainly Push, Pull and Pickup" — and settles that
they are laid out in a **grid**. `ui_changes.html` (24 Aug 2016) removes the sentence line and
keeps the verbs. `switching_and_inventory.html` records `USE obj WITH obj` as the last inventory
task; actor tables carry `flags = GIVEABLE|TALKABLE`.

**Dead ends, on the record.** `modernizing.html` (30 Mar 2015): "Thimbleweed Park will not have
the death and dead ends of Maniac Mansion. **Those were born from ignorance more than a focused
design decision.** It will follow my rules of adventure game design." The same post asks for two
things a conversation should be able to gate on that are not flags — elapsed time since the last
conversation, and whether the player has visited a location.

**The charts.** `act_2_puzzles.html` (11 Mar 2015) and `final_puzzles.html` (18 May 2015) post
the Thimbleweed Park dependency charts during design. The second calls it "the most complex
dependency chart I've ever done" and describes the unfinished nodes the same way the 2015 Act
1-3 post does: "The nodes with red outlines are nodes we still need to figure out the puzzle.
We know the object/outcome, but not how you get here. **These nodes will expand into 2 or 3
nodes.**"

`cutting.html` (20 Jul 2015) records the scale the design was cut *to*: "We had over 100 rooms,
far more then either of the Monkey Island games", and twenty-five were cut in one week.

## A third reading — 2026-11-29, five posts on text and dialogue

The five posts the unread-list put at its top were read because
[topic-list](../corpus/conversation/topic-list.yml) and
[branching-tree](../corpus/conversation/branching-tree.yml) are argued from the Delores source
alone, and a diary might have said how the shipped conversations were structured. **None of the
five does.** [verified]

- **`translations.html`** (Ron Gilbert, 26 Oct 2015). A proof of concept: text is still in the
  code, and the plan is a preprocessor that reads spreadsheets of text keyed by dialog id. The
  language can be switched while the game runs. Ron says in the comments that the file is TSV so it
  merges in git. [verified]
- **`text_tron_3000.html`** (Ron Gilbert, 9 Feb 2016). Lines are written inline in Squirrel, as
  `sayLine` calls inside verb functions, with each string wrapped in a speaker macro: `TEXT`,
  `PLAYER`, and one per character. A Python tool extracts them into a TSV keyed by number, and a
  shipped build keeps only the number. The macros are home-made because Squirrel has no
  preprocessor. The extractor gets about 99% of the text, and the rest needs a macro added by hand.
  Its pattern list names `re_yackOption`, `re_yackSayLineCond` and `re_yackSayLine`, so yack files
  with options and conditional lines existed by then. The post does not show their syntax.
  [verified]
- **`text_lock.html`** (Ron Gilbert, 27 Oct 2016). Text lock means the text is final, after
  content complete, so translation and voice recording can start. After lock a typo may be fixed,
  but a change of meaning marks the line and resets its id so it is extracted and translated
  again. About 11,000 lines. [verified]
- **`hints_and_dialogs.html`** (Ron Gilbert, 20 Jun 2017). The four player characters can now talk
  to one another, and keys 1–6 pick a dialog choice. The hint line is a phone. Jenn Sandercock
  wrote its hint tree from an existing fan hint set, with permission. It needed new game-state
  variables, which old saves lack, so her code guesses them. Hints are not described as dialogue.
  [verified]
- **`debugger.html`** (Ron Gilbert, 20 Mar 2015). A debug console that runs any Squirrel. Nothing
  on dialogue. [verified]

**What none of them says**: how a choice is declared, whether it can be conditioned or shown once,
how a conversation returns to its menu or ends, whether conversations are hubs or trees, or what
the yack format could not do. The diary covers the text pipeline and not the conversation format.
`.yidam/decisions/twp-dialog-pages.yml` records what follows.

## What was looked for and not found — read this before citing

**Still no measured chart width, and now there is a reason rather than an absence.** The charts
are posted as images and they are **deliberately blurred**: "Everything is blurred out, so there
are no spoilers." So the obstacle is not that nobody has counted the boxes — it is that the
published artifact was produced so that they cannot be counted. That closes off the retrieval
[grumpy-gamer-pdc](grumpy-gamer-pdc.md) was hoping for, from this source, permanently.

**No enumeration of the verb set.** Six are named in passing and the corpus should not infer the
rest from the screenshots, which is what the "verb counts" trap in
[wikipedia-scumm](wikipedia-scumm.md) already cost once.

**Nothing on the cost of five playable characters.** The switching post says it works and says
the UI is undecided; no post read here says what having five cost the *authoring* — whether a
room's bindings had to ask which character was present, whether puzzles were harder to chart, or
whether the per-character inventories needed anything of an author at all. That is the half
[control-transfer](../decisions/control-transfer.yml) measured in this corpus's own language and
could not check against a shipped game.

**No statement that anything was impossible.** The posts describe what was built. Nowhere does
anyone say a declarative layer was considered and rejected — Gilbert costs writing a *scripting
language* at a month and never mentions the alternative. That a bounded layer was not considered
is `[inference]` from silence, and weak.

## What these posts hold that nobody here has looked at

**The artifact this source points at has since been read, in full**, and has its own entry —
[delores-source](delores-source.md). Gilbert released the complete game scripts of *Delores: A
Thimbleweed Park Mini-Adventure* in 2020, along with Wimpy, for the same engine described here.
This list called it *"the highest-value retrieval this corpus has ever identified"* and said
nobody here had read it; it was retrieved the next day, and it did what this paragraph predicted
— it turned the claims in this entry from *illustrated* into *counted*, and it is now the most
cited source in this catalog. The sentence stood for 272 commits after it stopped being true,
which is what `.yidam/decisions/unread-list.yml` is about.

**What is genuinely unread here.** 231 of 258 posts, including sixty-eight podcast episodes with
transcripts nobody has read, the whole of David Fox's and Gary Winnick's contributions beyond one
post, and the entire art, audio, translation and testing story.

**The five posts that were at the top of this list have since been read**: `hints_and_dialogs.html`,
`text_lock.html`, `translations.html`, `debugger.html` and `text_tron_3000.html`. See *A third
reading* above. They hold how text was keyed and extracted, and nothing on how a conversation was
structured, so [conversation](../corpus/conversation.ont.yml)'s two instances are still argued
from the shipped source. That is the stronger evidence in any case.
`.yidam/decisions/twp-dialog-pages.yml`.
