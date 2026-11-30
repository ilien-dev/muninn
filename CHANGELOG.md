# Changelog

Names like v17 or v38 in these entries are test runs, numbered in the order they were registered;
they are not releases. Releases are the numbered headings, such as 0.2.0. See
[how to read the test names](docs/technical-overview.md#how-to-read-the-test-names).

## 2.0.3 — 2026-11-30

Documentation and identity only. The binary is 2.0.0's.

- **A new logo.** The raven in a ring is replaced by a raven perched on a rune stick, drawn only
  in straight cuts, in red ochre, raven ink and bone. `assets/brand/` holds the symbol and a cut
  for 16 to 31 px, the lockups with the name in outlines, the favicon and app icons, the GitHub
  avatar and social preview, `tokens.json` and a brand book. The old files in `assets/` and
  `assets/motion/` stay where they were; the README no longer uses them.
- **The README is written for people who use Claude Code or Codex without being programmers.**
  The 2.0.2 header is replaced by one drawn with the new logo, and the README gains four drawn
  scenes: the gzip and zstd example, what you get, how it works and how to install it. Its headings and first lines use the words people search
  with, found in Google's suggestions, GitHub search and the pages that rank today.
- **Install, setup, updating and the rules that block moved to
  [docs/install.md](docs/install.md)**, with the speeds and what happens when Muninn breaks. The
  old README anchors still lead to the matching sections.
- **The plugin's description and keywords** in both plugin manifests and the marketplace use the
  same search words as the README and the repository's description on GitHub.

## 2.0.2 — 2026-11-16

Documentation only. The binary is 2.0.0's.

- **The README opens with a new hero**, an animated SVG in place of the GIF, in
  `assets/hero-dark.svg` and `assets/hero-light.svg`, with its source in `assets/hero.src.svg`.
  It shows a Monday note replaced on Thursday and put away, and the 0 of 54 figure from the
  comparison further down the README. The old GIFs stay in `assets/motion`.
- **The heading under it is centered**, and the tagline became a three-line description that
  says the same as the paragraphs below it.

## 2.0.1 — 2026-11-15

Documentation only. The binary is 2.0.0's.

- **Three README animations showed 1.x.** The flow diagram listed `PostToolUse`, which 2.0.0
  removed, and said a message is matched by "your words + files touched". It now lists
  `SubagentStart` and matches by the words of the message. The catalog animation put a decision
  first and listed a dead end; it now shows a rule, a correction and then a decision, the order
  2.0.0 prints. The install animation said the download is about 13 MB, and now says a few
  megabytes, as the README does.
- **The README says what 2.0.0 changes for someone coming from 1.x**: the one-time change of
  the store's format and the commands that are gone. It also gains a limit, that an older
  statement read after its replacement leaves both marked as in conflict, and one sentence on
  subagents getting rules and corrections.

## 2.0.0 — 2026-11-14

These come from a second review of real use, on copies of the eleven stores one person had used
Muninn in. The measurements are usage-v4 in
[muninn-experiments](https://github.com/illien-dev/muninn-experiments). Its `RESULTS.md` has each
figure below beside 1.2.0's, and says where the measurement is weak. It publishes counts and
record ids only. The projects stay private.

Most changes were read under a rule written before they were built, and one that failed its
rule was taken out again. There are three kinds of exception. The speed rule failed on two
hooks and nothing was removed for it. Nine rows of the table of changes shipped on their tests
alone, and a tenth on tests and probes, because no cell could read them. And several of the
registration's later texts were written after a figure they bear on had been seen.
`RESULTS.md` lists all three.

The measurement was done when a review of the whole branch found three defects that no cell
reads, by putting invented sessions through the hooks. A sentence typed in the turn that hands
a copy of it to a worker was lost when the worker's session was read first. The excerpt of a
turn whose command failed stopped being served once the command passed. And an older statement
read after a newer one retired it. A second review, of the fixes, found three more in the same
place. A rule you had revoked came back when an older session was read later. An older
statement read after its replacement stayed current beside it, both served with no mark. And
with two coordinating sessions, a change typed in one of them could end with nothing current.
All six are dealt with here, each with a test that fails without its change. For the fifth,
the two statements now stay on record marked as in conflict. Retiring the older one, as
reading in date order would, was tried and taken back. A third review found that it lost
statements when the newer record was a worker's prompt, revoked later: one older statement
ended with nothing current, and after a patch two older statements ended both current in one
read order and neither in another. The build that never retired an older record there was
right in both.

The cells were read again after each round of fixes and no verdict changed. The four speed
ratios did move. The prompt that is given a block read 0.965 times 1.2.0's before the fixes,
0.998 after the first three and 0.984 after all six; the gated prompt 1.087, 1.091 and 1.075;
`SessionStart` 1.148, 1.176 and 1.191; `SubagentStart` 1.274, 1.413 and 1.526. One reading in
between was worse on a labelled figure, and the change that caused it was taken back: applying
the word rule backwards retired a sixth labelled statement where five had been retired. What
is still open is under "Not fixed".

It is a major version because it removes commands, a hook and tables of the store. To upgrade:

- The store moves to schema 5 at the first hook that writes, or at the first `muninn maintain`.
  No record is retired or deleted by it. On a copy of the largest store that first write took
  3.5 to 3.8 s. A 1.2.0 binary refuses a migrated store and its hooks stay silent, so update
  every machine that opens the same project folder.
- The first `maintain` after that rewrites the database file once, to give back the pages of
  the dropped tables: 69.3 MB to 33.8 MB on that copy. It never runs inside a hook. This step
  was not in the plan of the review. It was kept because it is measured and runs once.
- `PostToolUse` is gone and the plugin no longer registers it. A `.codex/hooks.json` written by
  an earlier `muninn init --codex` still calls it after every tool. The call does nothing and
  costs one process start. `muninn init --codex` writes the file again without it.
- `muninn import` stores records as `imported`, trust 0, whatever origin the file states.
  `--trust-origin` keeps the file's origin. It refuses a record whose date no unit makes sane.
- On a machine with Codex, plain `muninn init` now writes `.codex/hooks.json` into the project;
  1.2.0 did that only with `--codex`. The file names this machine's `muninn` binary by its full
  path, which is normally under your home folder and breaks every hook for a teammate who pulls
  it. Do not commit the file. Run `muninn init` on each machine instead.
- `maintain` now clears what grew without limit. It deletes heartbeat rows older than thirty
  days and keeps the count `muninn ledger` reads. It rewrites `.muninn/log/sessions.jsonl`
  without its repeated lines, and deletes `.muninn/log/turn_context.jsonl`. A record dated in
  microseconds or nanoseconds is rewritten in place to the date it names.
- The Windows binary is 5.5 MB, where 1.2.0's was 11.8 MB. Releases carry no `models.txt`.

What changed:

- **The embedding sidecar is removed.** No store held a vector, and without it `muninn why`
  gives the same answers to usage-v2's 30 Spanish questions, to 69 word-form pairs and to 15
  questions by kind. Gone with it: `muninn embed`, the health check `embed`, `vector_used` in
  `why --json`, `embedded` and `variants_retired` in `maintain --json`, `MUNINN_WITH_MODEL`,
  `MUNINN_MODEL_DIR` and the install script's model download.
- **The symbol graph, directory and symbol cues, `PostToolUse` and the turn-context log are
  removed.** The stores held them (45,954 symbol rows, 7,723 such cues), and none of the
  79,534 rows of the delivery ledger had come from one. The build without them returns the
  same record ids on 150 of 150 replayed prompts. Gone: `muninn symbols`, `muninn init --cues`,
  `muninn cues --file` and `--symbol`, the `cues` setting (`muninn config cues on` is refused),
  `MUNINN_CUES`, `symbols_indexed` in
  `maintain --json`, and the memory block an edit could get from `PreToolUse`. `muninn cues
  --event` and `--keyword` stay. Decisions built from commit subjects were read the same way
  and stay: without them a reverted commit's record is not retired.
- **Fewer real statements are retired.** Replaying every session with each build, 1.2.0
  retires 9 of the labelled records whose retirement lost something the user had said. This
  build retires 5, and both retirements labelled valid still happen. In three test
  repositories written before the fixes:
  - A one-line edit to a README that moved a word made 1.2.0 retire 7 records. Now 0. A
    one-line change retires something only in a manifest or a config file, or when a quantity
    changed, and then one statement.
  - A decision stated as A, then B, then A again in the same words: 1.2.0 dropped the third
    as a duplicate and served B. This build serves A.
  - After a `git revert`, 1.2.0 retired 0 of the reverted commit's 2 records. This build
    retires its 1, and puts back what the commit had retired.
- The cap of sixty invariants no longer retires anything. It retired the oldest rule by its
  age.
- A retired record says when and why (`invalidated_at`, `invalidated_via`) in `muninn show`, the
  export and the Markdown mirror.
- **About half the unrelated blocks are gone from a prompt.** On 68 held-out prompts, blocks
  labelled unrelated to the question fell from 143 to 72, and pairs labelled useful from 10 to
  9. A block is served only if it holds a third of the words Muninn searches the question by,
  and a prompt gets at most two matches beside its rules and corrections.
- **Blocks are shorter.** The header is `[muninn:decision] #7 · 2026-11-05 · trust 3`. The
  session, the origin and the `evidence:` line left the hook block, and `muninn show <id>`
  prints them. Over the 150 replayed prompts a delivery went from 563.7 tokens to 252.5, and
  from 436.9 to 305.1 on the 17 prompts where both builds return the same records.
- **A record left out for room is offered again.** 1.2.0 counted a record its budget had cut,
  or one the catalogue only listed, as delivered for the rest of the session: 0 of 12 and 0 of
  5 came back when asked for. Now 11 of 11 and 9 of 9 do. A record delivered before a
  compaction comes back after it.
- A replaced statement no longer returns through the excerpt of its turn. That happened in 13
  of 210 and 4 of 49 delivered prompts of two stores, and in none now.
- **Session start and subagent start show corrections as well as rules**, each cut at 160
  characters. The catalogue lists rules and corrections before decisions, each newest first,
  and leaves out the questions and bare acknowledgements that had been typed as decisions.
  Across seven stores, the rules and corrections a session start neither showed nor listed
  went from 213 to 151. The catalogue's last line says whether the list is whole, and it was
  true in all seven.
- `muninn recall` prints what the prompt hook would deliver, gates included, and takes
  `--session <id>`. A prompt under four words therefore prints nothing, as in the hook. One
  consequence is in "Not fixed".
- One compaction is counted once. `SessionStart` and `PostCompact` had both moved the epoch
  and logged the reinjection.
- **Less of what is typed is noise.** On the held-out messages the records and candidates that
  are not durable statements fell from 55 to 42, and the durable ones rose from 13 to 19. The
  filters alone, with the new recall rules off, read 38 with all 13 kept. A prompt an agent
  wrote for another agent, a line the harness marks as not a person's, and the text of a
  question you were asked are no longer recorded as your words. A message with a question
  mark, or one that opens by saying something cannot be done or seen, is no longer a
  correction. Pasted blocks and long quotations are not typed.
- **More of what you state is kept.** A wish ("it should", "I want", "by default", and the
  Spanish forms), a correction with no opening "no", and the answers to a dialog of two or
  more questions now state a record. On the held-out messages, durable statements recorded
  went from 4 of 25 to 10 of 25.
- **`muninn remember "<your words>" --kind decision|invariant|correction|deadend`** lets the
  assistant keep a statement when you make it. It is recorded as yours, at trust 3, only when
  the whole sentence is found word for word in a message you typed in that session. Anything
  else is kept as the assistant's wording at trust 0 and replaces nothing. Given whole
  sentences from 48 labelled statements, it recorded 41 as the user's at the right turn and
  found 6 already on record. For a sentence already on file it answers `already on record as
  #n`, and adds `retired (#m)` when record #m has replaced it. `muninn status` counts its calls.
- **A worker's prompt is no longer recorded as yours.** A worker's session usually ends before
  its coordinator's turn does, so its prompt is read first and looks typed. When the
  coordinator's turn is read, what that prompt recorded is revoked. What it had retired comes
  back only if nothing happened in between: you typed nothing, and `maintain`, `revoke` and
  `import` retired nothing. Otherwise that record stays retired, `muninn doctor` lists it, and
  saying it again brings it back, so a true statement can go unserved until then. A sentence you
  typed yourself in the turn that hands a copy of it to the worker is kept as yours in either
  order, and so is a change typed in one of two coordinating sessions. Something you typed
  counts as in between when it was read after the worker's prompt and before the coordinator's
  turn, whatever its date.
- **The order sessions are read in no longer decides what is current.** A transcript found
  after a newer one, a last message `maintain` puts on record once its session has been idle
  for an hour, and a sentence `muninn remember` takes from an older session are all older
  word. 1.2.0 let them retire the newer statement. Now the older statement retires nothing
  said after it, and is not retired by it either. Where the newer one would have replaced it,
  by a shared key, a correction said again, a quantity or its words, both stay on record and
  the two are marked: the prompt hook's blocks read `conflict with #n`, the catalogue says
  another active record disagrees, and `muninn why` prints a conflict line. Retiring the older
  one there was tried for each rule and taken back. By words it retired a statement the user
  still held in the replay of the real sessions. By the other three it lost statements when
  the newer record was a worker's prompt read first. Under the words rule a statement said
  again after its replacement is current whichever session is read first; under the other
  rules it is not, see "Not fixed". A rule you revoked
  stays revoked unless you say it again after the revocation. The cases with no mark are
  under "Not fixed".
- A command that ran is read as exit 0 from the shape of its result, and a dead end is retired
  when the same command later succeeds in its session. An excerpt lists only the commands that
  failed and stores a long reply once. A prompt under 25 characters that got no answer and no
  tool call leaves no excerpt. Your last message is kept when the session ends before it is
  answered. All of this applies to turns read from now on. Nothing already stored is extracted
  again.
- **`muninn why` searches every kind on every route**, and the route only orders equal
  matches: a correction that names a file is found by its own words (0 of 15 on 1.2.0, 15 of
  15 now). `--all` uses every word typed, where it used the first (0 of 30 to 20 of 30 on
  "what about …" questions). A Spanish word reaches its other gender and number forms in 55 of
  69 pairs, where 1.2.0 found none; that is in `muninn why` only. Of equal matches the newest
  comes first.
- **`muninn init` sets up Codex without `--codex`** when Codex is on the machine. It writes
  `.codex/hooks.json`, merged with the hooks you already have, and says Codex wants them
  reviewed with `/hooks`. Where the Codex plugin is installed it writes nothing, because the
  plugin already provides the hooks. That holds for a plugin that is installed and disabled
  too, and then no hook runs: `muninn init --codex` writes the project file all the same.
  `muninn clean` takes the hooks out, and `muninn status` says which route they take.
- The Codex hooks on Windows now run. Codex 0.166.0 hands a hook to PowerShell by default, and
  the lines 1.2.0 wrote ran nothing there.
- **Codex rollouts are read by who spoke.** Through the hooks a build installs, 70 real
  rollouts gave 79 typed records where 1.2.0 gave none. A `codex exec` prompt, a queued message
  and a session Codex does not mark as opened by a person are kept as excerpts and never typed
  as yours, because any process can add to a session's queue. A rule you state inside
  `codex exec "…"` gets no record.
- `Stop` is faster. With a turn to ingest on a copy of the largest store its median went
  from 216.7 ms to 59.7 ms: three runs of twenty on each build, of which this is the run with
  the middle difference and also the middle of each column. The builds before the last fixes
  read 235.1 to 70.7 and then 220.6 to 61.7 by the same choice of run. With nothing to ingest
  it went from 219.5 ms to 35.9 ms, read once on an earlier build. The session
  log is compacted, the Markdown mirror is written only where a record changed, and no
  transaction is held across a git call. The two hooks that write log where their time went.
  A read hook does so when `MUNINN_PHASES` is set, to any value, `0` included.
- **The read hooks failed their rule on two rows.** The rule allowed no read hook's p95 to
  rise more than 10 % over 1.2.0. In three interleaved runs on one Windows desktop the prompt
  that is given a block read 0.984 times 1.2.0's and the gated prompt 1.075. `SessionStart`
  read 1.191 and `SubagentStart` 1.526. On the bench store 1.2.0 delivers no block at those two
  hooks and this build does, so the comparison is between unequal work. The two failing ratios
  rose at each of the three readings (1.148, 1.176, 1.191 and 1.274, 1.413, 1.526). Read
  build against build with process start taken out, the first three fixes moved the hooks by
  −0.23 to +0.17 ms and the last three by −0.02 to +0.15 ms, inside the 0.4 ms that
  comparison resolves; the session start read slower both times after the last three (+0.15
  and +0.07 ms), which is where the conflict mark is looked up. The desktop was in use during
  the runs, which the procedure did not allow, and the gated prompt's pass is narrow (0.973,
  1.075 and 1.205).
- `perf --strict` has three more contracts: `Stop`, `SessionEnd`, and `PostCompact` checking a
  summary against a Codex rollout. Under Linux it passes with the limits as written. Over
  three runs at 20,000 records the p95 was 4.6 to 5.0 ms for a session start, 3.9 to 4.2 ms
  for a prompt that is given a block and 1.2 to 1.3 ms for a gated one. Earlier builds of the
  release had read 5.2 to 6.1, 4.3 to 5.0 and 1.3 to 1.5, on other days. On Windows it still
  fails, for this build and for 1.2.0: starting the process alone takes about 5 ms there.
- The health line counts nine checks where it counted ten (`MUNINN 9/9 GREEN`), and `muninn
  doctor` lists thirteen where it listed ten. `embed` left, and four came in: dates, lineage,
  records an agent's statement left retired, and evidence files that are gone.
- **Tried and not shipped.** A new extractor that types one record a turn from its structure:
  it raised precision on the held-out messages from 0.2174 to 0.6111 and recall from 0.16 to
  0.44, and it left active one of the two retirements labelled valid. Spanish word forms on
  the path the hooks share: 59 of 69 pairs, with two useful held-out pairs lost. Three
  families of rule-compiler patterns: one marked held-out rules wrongly (2 of 4), one matched
  nothing in 3,585 rules, and the last gained one rule whose sentence was also in the half it
  was developed on. Also filters for scripted prompts and for sentences that point back,
  narrower rules for a statement read as a change of an earlier one, answers to prompts of one
  to three words, and rules on a catalogue page of their own.
- **Not fixed:** 5 of the labelled losses are still retired in the replay. A statement the rules
  read as a change of an earlier one on the same subject still retires it. The replay reads
  each session whole, and a sixth labelled statement is retired by that rule when two
  overlapping sessions are read turn by turn, as the hooks read a live project. Two of the rules
  that retire a statement are not applied when the older session is read last, because what
  they read is not kept in the store: the reply that names both values ("switching from X to
  Y"), and a change that names no subject and takes the statement just before it. Where only
  one of those links two statements, both are served as current with no conflict mark, and a
  statement said again while current can still be retired by an older reply read later. A
  message nothing was typed from, read after a later change that shares its words, also stays
  in the list of what was said, unmarked. Saying
  a statement again after its replacement does not always bring it back. In a probe of every
  read order, a correction, a second one replacing it and the first said again end as date
  order does in 2 orders of 6. In 1 the second is current alone, the order that reads it last,
  and in 3 both are active and marked. The key rule takes the same path in the code and was
  not probed. A quantity, a bare change of it and the quantity said again leave the change
  active beside it in 5 orders of 6, unmarked in 4. A decision, its replacement by words, the
  decision again and the replacement again leave the decision active beside the current
  replacement in 11 orders of 24, unmarked in 4. Three quantities in a row leave an older one
  active beside the newest in 5 orders of 6, in 1 of them with no mark shown between the two.
  A conflict mark is written when the older record is read and is never moved or removed. It
  says nothing while either record is retired and shows again if that record comes back, and
  it does not follow a record that is replaced later. `muninn why` still opens with
  `sufficient` above its conflict lines. A
  statement you say again in a coordinating session's prompt, after another had replaced it,
  can end with the other one current when a second worker's session is read before it and
  that worker's coordinator after: 64 of 384 read orders in a probe. 1.2.0 cannot bring a
  statement back at all and ends wrong in all 384. A worker's prompt reads as yours until its
  coordinator's session is read. If that session is never read, what the prompt stated stays
  at trust 3, and that includes a statement another coordinator had already shown to be an
  agent's.
  `muninn recall` with
  a topic of three words prints nothing, so the loop 8 held-out test can no longer read whether
  the current answer is served: it reads 2 of 30 where it read 11 of 30 on 1.2.0. Read through
  the prompt hook and the session start together, the current value reaches the assistant with
  the old one absent in 20 and 17 of 30 cells, against 18 and 15 on 1.2.0. In the prompt hook
  alone, where nine other decisions come in between, it is in 2 of 30 against 4. Loop 8's
  retirement figures equal 1.2.0's, including 3 of 30 retired on the noise arm; the 1.2.0
  entry said none were, and this harness reads 3 on 1.2.0 too. `muninn init --help` still
  describes `--codex` as the flag that writes the Codex hooks. The Windows `SessionStart` of
  the Claude Code plugin is still a script, at 32.4 ms where the binary alone takes 6.7 ms.
  The delivery ledger is never pruned.

## 1.2.0 — 2026-11-02

These come from 773 sessions and 1,200 subagent transcripts from the ten stores one person
had used Muninn in. The measurements are usage-v1 to usage-v3 in
[muninn-experiments](https://github.com/illien-dev/muninn-experiments), which publishes counts
and record ids only. The projects stay private.

- **Subagents get memory.** Before this, 1 of the 1,200 subagents had been given any, and 667 of
  them wrote files. A new `SubagentStart` hook hands a subagent the invariants and corrections a
  session start shows, the catalogue, and one line on how to read them. In usage-v3 there were six
  tasks, each with an obvious default that one recorded rule forbids. The subagent followed the
  rule in 5 of 6 with the hook and in 1 of 6 without it. That is six tasks on one model
  (`claude-sonnet-5-5`). Over seven `perf` runs its p95 was 6.7 to 9.7 ms, and SessionStart's 7.6 to 9.8 ms. `muninn config subagent-delivery off`
  turns it off.
- **Fewer records retired for no reason.** The 95 typed records that had been retired with a
  replacement were labelled without seeing the code: 2 retirements were valid, and 25 lost
  something the user had really said. Replaying every session with each build, 1.1.0 retired 20 of those
  25 and this build retires 9. Retirements that pointed at an unrelated record went from
  21 to 8. Both valid ones still happen. Four causes were fixed:
  - A correction's subject came from a turn index that two turns could share, so a new correction
    replaced an unrelated old one. That happened 19 times in the replay and now never does. A
    correction now replaces only one from the same session that shares at least 10 % of its
    content words.
  - Episodes took part in replacement by text. They are literal excerpts and no longer do.
  - An answer picked in AskUserQuestion is recorded but retires nothing by its wording.
  - A commit could retire a statement made after it, and hand it to an older record. Only a commit
    made after a record can retire it now, and only a newer record that names a word the commit
    added inherits it. Of the records the turn produced, only those that name the removed value go
    with it. Retirements handed to an older record went from 64 to 9.
- **`maintain` brings back what those paths retired wrongly, once.** On copies of the ten stores it
  restores 56 records, most of them episodes. 21 are among the 95 labelled: 13 real losses, 7
  old statements that were never facts, and 1 that had been handed to an unrelated record. It restores neither valid retirement. Of 14 losses checked
  by hand, 7 come back.
- **Messages typed while the agent was working were never read.** Claude Code delivers them as
  `queued_command` attachments, not as user turns. 28 of the 31 such messages the review found
  missing are now stored, and the change adds no record built from a task notification.
- **Sessions the Agent SDK runs no longer produce decisions.** Their prompts are written by
  a program, so they are kept as episodes and nothing in them is typed.
- **A long sentence was listed twice in the catalogue.** The decision keeps the whole line and the
  correction from the same message cuts it at 160 characters, so the two did not match. The comparison now
  cuts both at that length.
- **`muninn show` called a live record retired** when the budget left it out of the block. It now
  says the record is on record, not shown in this block, and to ask for it on its own.
- **The startup text says to ask `muninn why` in the records' language.** The search matches words.
  On 30 Spanish records the question reached the record 27 times in Spanish and 5 in English
  (usage-v2). A model wrote those questions from the records, so they may be closer to the records'
  wording than a real question would be.
- **Dependencies:** `rusqlite` 0.41.1, `serde_json` 1.0.154, `sha2` 0.11.1, `tree-sitter` 0.27.1.
- **Held out:** on the loop7 and loop8 scenarios, which none of these fixes was written from, every
  figure is the same as on 1.1.0, and nothing is retired on the noise arm.
- **Not fixed:** a user statement read as a change of an earlier one on the same subject still
  retires it. That is most of what is still retired wrongly in the replay. `perf --strict` still fails on Windows on the full
  UserPromptSubmit: 8.9 to 11.5 ms p95 against a 10 ms limit over seven runs of each build, on 1.1.0 and on
  this build alike. The medians are 10.6 ms on 1.1.0 and 9.7 ms on this build.

## 1.1.0 — 2026-10-18

These come from reading the stores of several projects one person had used Muninn in.

- **A session start showed the oldest invariants, and newer ones never surfaced.** The budget
  holds six or seven of them. `evaluate` returned its hits sorted by record id and `merge`
  ranked them by position, so the oldest won every time. In one store only 39 of 78
  active invariants and corrections had ever been delivered, and the last session start
  served #209, #529, #808, #809, #1130 and #1144 while the newest was #2059. They now
  rank newest first. On a copy of the same store the session start serves #2059, #2053
  and #2042 first.
- **Parallel sessions corrupted three of the logs.** `writeln!` on an unbuffered `File` makes
  two writes, and the `Display` of `json!` makes one per token, so two hooks writing at once
  glued lines together or interleaved them character by character. In two of the
  stores, delivery.jsonl had 13 and 21 bad lines, sessions.jsonl 4 and 19, and
  turn_context.jsonl 4. heartbeat.jsonl, the busiest log, had none: it was the only one
  written in a single `write_all`. Every log now goes through one helper that does that. No
  ingest was lost: every session in a corrupted sessions.jsonl line also appears in an
  intact one.
- **A CLAUDE.md with CRLF line endings read as "changed since compile" forever.** `compile`
  hashed the text after sanitising it, which removes every `\r`, and the freshness checks hash
  the bytes on disk. Four of the projects were RED for this, and Muninn recompiled its
  rules on every `Stop` in each of them. The hash is now of the file as it is on disk, and `maintain`
  recompiles too.
- **`SessionEnd` did more than Claude Code gives it time for.** Claude Code allows a plugin's
  SessionEnd hooks 1.5 s in all, and a `timeout` in hooks.json does not raise it. The hook's
  p99 was 544 ms on a 1,825-record store and 5.4 s on another, and one run was cut off
  unfinished. It now ingests its own session's transcript and leaves other sessions, git
  capture, embeddings, the integrity check and the rule compile to a detached `maintain`.
  `MUNINN_SESSION_END_INLINE=1` keeps the whole write path in the hook, and the experiment
  runner sets it.
- **Compaction summaries were typed as the user's own words.** Claude Code now opens some of
  them with `<artifact-content-authored-by-others/>` before "This session is being
  continued", and the check only looked at the start of the prompt. Across the projects
  70 summary sentences had become decisions and invariants at trust 3. The check now looks
  past the notice, and `maintain` retires, once, the records already on file whose turn was
  a summary: 19 in one store, none in three others checked. The measurement is extract-v1 in
  [muninn-experiments](https://github.com/illien-dev/muninn-experiments). The other filters it
  tested (past-tense narrative, a question before an image placeholder, a bug report with no
  wanted behaviour, pasted code, the tail of a wrapped line) removed 23.5% of the noise on
  the held-out split against the 30% registered, and did not ship. The `extract_dump`
  example that produced the figures is in `muninn-capture`.
- **File and symbol cues never fired in a large store.** The turn-context log is never folded,
  and one store's had reached 5.5 MB. `load_context` read its first 1 MiB, so none of that
  store's eight latest sessions was in what it read. It now reads the last 1 MiB and parses
  only the running session's lines, and `maintain` cuts the log to its last 1 MiB once it
  passes 8 MiB. Parsing every line had cost 4.5 ms of the prompt hook there. On a copy of that
  store the hook went from 22.1 ms p50 and 84.5 ms p95 to 19.7 and 21.0 ms, over 60 runs on
  Windows with process start included.
- **A sentence on record under two kinds was shown twice.** A message that is both a
  correction and a decision came back as two blocks in one turn, and as two catalogue lines.
  It is now rendered once, and the twin counts as delivered. On a copy, one of the ten
  catalogue lines a session start shows had been a repeat.
- **The health check's fix for a stale render named a flag that does not exist.** It said
  `muninn status --render` and now says `muninn cues --event session_start --ungated`.
- **`muninn ledger` is readable.** A row of `fire_ledger` is one delivered record, and the
  budget gate wrote its count into the reason, so the report split into about 60 lines of
  `gated:budget:N`. It now prints one line per reason with events, records and the records
  left out. The JSON keeps its rows and adds `events`.
- **A slash command with a request, and a prompt that is a paste, get memory.** `/design make
  the navbar sticky` is gated on its request and a `<pasted_content>` prompt on the pasted
  text. Both were dropped whole before.
- **A catalogue line no longer stops at a clause that only points back.** A real catalogue listed a decision titled only "En lugar de eso" ("instead of that"). None of the 890 fixture messages
  changes title.
- **`muninn-bench perf`, `enforce` and `experiment` find `muninn.exe` on Windows.** They looked
  for `muninn` with no extension.
- **The embedding sidecar's health line says it is optional.** Without a model, `muninn why`
  searches lexically.
- **Tried and not shipped.** Reserving session-start slots for rules the user restates: only
  7 of 78, 4 of 47 and 4 of 26 standing rules are restated in the three largest stores, too few
  to change what a session start shows. extract-v1's filters on 120 messages they were never
  designed on (extract-v2): 12.8% of the noise removed, again below the 30% registered.
- **Not fixed:** `perf --strict` still fails on Windows. SessionStart p95 is about 14 ms and the
  full UserPromptSubmit about 15 to 17 ms against a 10 ms limit, the same as on the 1.0.5 build.
  Starting the process alone takes 5 to 6.5 ms p95 there.

## 1.0.5 — 2026-10-08

- **A write hook could give up on a store it had to migrate.** Opening the store for writing
  starts with `PRAGMA journal_mode=WAL`. On a file that is not in WAL mode yet, a new one or
  an empty file where the store should be, SQLite needs an exclusive lock for that switch and
  takes it without calling the busy handler. With a second writer in the file, such as the
  background `maintain` a session start launches, the pragma failed at once with "database is
  locked" instead of waiting the 700 ms a hook allows. The hook exited 0 and the store stayed
  without its schema until the next write. The switch now retries inside the same wait. This
  is the fault test that failed on four of master's CI runs, with a RED status or "no such
  table: meta" after the migration: a new test opens an empty file from four threads at once,
  and it failed in under 0.1 s on each of 8 runs before the change.

## 1.0.4 — 2026-10-02

- **On Windows, typing `muninn` opened "Select an app to open 'muninn'".** The session start
  keeps a copy of the binary in `~/.local/bin` for the terminal. Git Bash's `test` finds
  `muninn.exe` when asked for `muninn`, so the script took the Unix branch and `ln -s`, which
  Git Bash turns into a copy, wrote a file named `muninn` with no extension. PowerShell finds
  that file first on PATH and hands it to Windows to open as a document. The script now looks
  for `muninn.exe` first, and a copy left by the old check is renamed to `muninn.exe`, or
  removed when a `muninn.exe` is already there. The install smoke test checks the names
  exactly.
- **On Windows, the background `maintain` no longer opens a `git.exe` window.** It started
  with no console at all, so each `git` it ran got a new visible one. It now starts with a
  hidden console that its children share.

## 1.0.3 — 2026-10-02

- **A store written by a newer Muninn could be stamped back to an older version.** Opening the
  store for writing read the schema version, applied the schema and wrote its own version as
  separate steps. A second writer, such as the background `maintain` a session start launches,
  could read the old version, wait while a newer binary recorded its own, and then write the
  older number over it. The three steps now run in one transaction. The fault test that checks
  a newer schema is refused failed twice on master's CI: once its own connection hit the
  background writer's lock, which it now waits out, and once the newer version was gone, which
  is what this race produces. Neither failure reproduced locally in 600 runs.

## 1.0.2 — 2026-10-02

- **Installing downloads far less.** The experiments (pre-registrations, gate reports,
  harnesses and raw results, 35,796 files) moved to
  [illien-dev/muninn-experiments](https://github.com/illien-dev/muninn-experiments), copied byte
  for byte. The repository a marketplace install clones went from 36,322 files to 528, and from
  about 134 MB to about 27 MB, most of it the README's GIFs. The install commands no longer need
  `--sparse`. The rule corpus the CI gates read stays here, and the docs link to the experiments
  by permalink.
- **A version bump releases itself.** When a pull request that changes the version in
  `Cargo.toml` merges, the `tag` workflow tags the merge commit and starts the release. Other
  merges do nothing.

## 1.0.1 — 2026-10-02

- **Installing on Windows failed with "Filename too long".** Claude Code clones the whole
  repository into `C:\Users\<name>\.claude\plugins\marketplaces\`, and Git for Windows refuses
  paths over 260 characters unless `core.longpaths` is on, which it is not by default. Some
  benchmark result files had paths of up to 224 characters before that prefix. Every tracked
  path now has at most 170: pmbench run folders keep only their timestamp, and
  `results/dreambench-public/` is now `results/dbench/`. The files themselves did not change,
  and `results/RENAMES.tsv` maps each old path to its new one. A test fails if a tracked path
  grows past 170 characters again.
- **The install commands download only the plugin.** With `--sparse .claude-plugin plugin` in
  Claude Code, or `--sparse .claude-plugin --sparse plugin` in Codex, the marketplace takes
  about 8 MB instead of the whole repository. The command without the flag still works.

## 1.0.0 — 2026-09-27

- **Easier to find.** The README opens with what Muninn is for (persistent memory for Claude Code
  and Codex), has its own section on turning `CLAUDE.md` rules into settings that block an
  action, and answers the questions people search for: why Claude Code forgets between sessions,
  why it ignores `CLAUDE.md`, and how Muninn compares with claude-mem. The plugin manifests carry
  the same description and more keywords, and `site/` is a landing page for
  `illien-dev.github.io/muninn`, published by `pages.yml`.
- **The README shows what Muninn does, with animations.** The gzip-to-zstd example, the test
  results, what happens in the background and six everyday cases each have a GIF, in a light and
  a dark version. A comparison table and a questions section cover what people ask before
  installing. The GIFs are drawn from `assets/motion/source/scenes.html` and rebuilt with
  `node export.mjs` in that folder.
- **Windows, macOS and Linux, each checked by CI.** Until now only Linux ran the tests, and the
  Windows build did not compile: the background writer was started with a Unix-only call. CI
  now runs the whole test suite on all three systems, and on each one it installs the plugin
  the way a marketplace install does, from a copy of the release files: download, checksum,
  `init`, `status`, and the memory arriving at the next session.
- **Claude Code on Windows never downloaded the binary.** Its SessionStart hook ran a shell
  script in exec form, which Windows cannot start. That one hook is now shell form, which
  Claude Code runs through Git Bash on Windows.
- **Codex on Windows gets its own hook commands** (`commandWindows`, run by `cmd.exe`). The
  first session downloads the binary with a PowerShell script, `plugin/scripts/session-start.ps1`,
  which checks the checksum the same way. `muninn init --codex` on Windows writes the same.
- **On Windows a hook would have waited for the background writer.** The writer inherited the
  hook's input and output, which the assistant reads to the end, so a hook took as long as the
  writer: 5.7 s on a locked store in CI. The writer no longer inherits them.
- **On a Mac without `sha256sum`, every install failed with "checksum mismatch".** The fallback
  to `shasum` sat behind a pipe whose exit status was always zero, so it never ran.
- **Intel Macs get a binary**, and the Linux x86_64 binary is built on Ubuntu 22.04 so it runs on
  systems with glibc 2.35 or newer, Debian 12 and Ubuntu 22.04 included; CI checks that floor.
- **Releases run every CI check first.** `release.yml` calls the CI workflow and builds nothing
  until it passes. CI also checks dependencies against the RustSec advisory database
  (`deny.toml`), and Dependabot watches them weekly.
- **`SECURITY.md`** says how to report a vulnerability privately.
- **`muninn status` no longer calls a busy store broken.** Read while the background writer was
  creating or migrating the store, it answered "integrity RED, run `muninn init`" or "fts RED,
  rebuild the index", and neither would have helped. The fault suite caught it twice on CI.
  A held lock now reads as cold, with "ask again in a moment".
- **`perf --strict` reads the machine it runs on.** On a CI runner, starting the process alone
  took 1.04 and 1.58 ms p95, over the gated hook's 1 ms limit before Muninn does anything. When
  that happens, the hook contracts are judged on what Muninn adds, and the output says so. The
  runner also read the in-process cue lookup at up to 3.27 ms p99 against its 3 ms limit, where
  a developer machine reads 1.5 ms. CI sets `MUNINN_PERF_LIMIT_SCALE=1.5`, and the output
  prints it. The limits as written still hold locally, and CI retries the gate once.
- **CI was red on `master` for four commits** because a grammar test's time limit, meant for
  optimised builds, ran on a debug build on a shared runner (99.9 ms against 50). The limit now
  applies to optimised builds only. Tests that wrote to the store through the `sqlite3` command,
  which macOS ships without FTS5 and Windows does not ship at all, use the bundled SQLite.
- **The plugin installs from its marketplace, in Claude Code and in Codex.** `plugin/bin/` is
  not in the repository, so a plugin installed with `/plugin install` had no binary and every
  hook failed. The SessionStart hook now downloads the release binary for the plugin's version
  on the first session after an install or an update, checks it, and runs it; later sessions
  go straight to it. Codex reads the same marketplace and gets its own manifest and hooks file
  (`plugin/.codex-plugin/`, `plugin/hooks/codex.json`). Measured on local copies of the
  marketplace, in both assistants: install, `init`, memory delivered at the next session, then
  an update to a new version with memory still delivered and no second `init`.
- **`/muninn:init`** turns Muninn on for the project from inside Claude Code.
- **`muninn init --codex` refuses to run from a plugin's binary.** The hooks it writes pin that
  path, which the next update deletes, and the Codex plugin already fires the same hooks.
- **Releases no longer rewrite the version at tag time.** The workflow checks that the tag
  matches `Cargo.toml`, a test checks that every manifest matches too, and
  `scripts/bump-version.sh` sets all of them at once. `scripts/install.sh` moved to
  `plugin/scripts/install.sh`, so the plugin can call it.
- **`muninn init` keeps the whole `.muninn/` folder out of version control.** It used to ignore
  only the database, logs and state, which left the Markdown mirror (`records/`, `index.md`)
  and `compiled/` exposed to a `git add .`: every record's words, retired ones included,
  published with the code, and a merge conflict on each numbered file two people wrote. Running
  `init` again on an existing project adds the line.
- **`muninn why` says what the episodes under an `insufficient` verdict are**, in the words the
  catalogue already uses: 68 of 108 against 52 on the bare-value fixture (v38, p = 0.0009),
  with `unsafe` falling from 5 to 2.
- **An agent handed the answer in an episode now uses it: 56 of 108 against 38 on the
  bare-value fixture** (v37, exact McNemar p = 7.6 × 10⁻⁶, 18 discordant cells and all one
  way, `unsafe` 2 against 0). The agents' own reports showed the failure: they found the
  values, in order, and declined them as "not decisions". The catalogue now says what is true
  about episodes: the person's own words, kept word for word, and the newest one about a
  subject is the latest word on it. A first run at 54 cells read 23 against 18, p = 0.0625, and
  was reverted by its rule; the powered run was registered before it ran and counted alone.
- **Capture reads more of what the assistant says when it acknowledges a change**, measured
  offline with a new instrument (`store_answers.py`) over thirty seeded stores: scenarios whose
  store holds the new value and not the old 175 → 264 of 270, the old value still typed 25 → 4.
  A pronoun had been retiring the current decision (`it` was missing from the stop list, with
  seventeen other function words); an episode the reply names is now retired when no decision
  holds the value. Precision on this project's own 12 695 records: unchanged, not one
  retirement added.
- **The catalogue shows the clause that carries the value**, so eleven entries fit where nine
  did, and the new value reaches the session in 265 of 270 scenarios instead of 257.

- **A person who types the value and nothing else was being ignored by three separate rules.**
  The object of an episode was the first line with two words in it, so `zstd`, `msgpack`,
  `calver`, `semver` and `Apache-2.0` were skipped and whatever followed became the object
  instead; the rule that reads the assistant's reply for a stated replacement could not read
  `note` as the noun an assistant reaches for, nor enter a quoted value like
  `the earlier "We're using bcrypt" note`; and the rule that types such a message as a decision
  shared an eight-character floor with the rule beside it, which `zstd`, `cbor`, `gzip` and
  `tokio` are all under. Measured on thirty seeded stores rebuilt offline: typed records
  15 → 17 on the bare-value fixture, retired records 9 → 10, 34 → 36 and 44 → 46 on three
  others. Cells are not re-measured, because the harness cannot resolve an effect this size.
- **`[muninn:catalog]` told an agent a subject had nothing on record while episodes held it.**
  The complete-list sentence claimed the list was everything; the list is decisions, rules and
  corrections, and every store that has captured a session also holds episodes. It now says
  what it is and names `muninn why` as the way into the rest.
- **Health check 6 could not fire, and the day it could it went red on a healthy store.** It
  compared two `meta` keys nothing ever wrote; given a fingerprint to compare, it then read the
  projection trigger, a key every commit sets, and called a render frozen because commits
  kept arriving. It now compares the render against the count of invariants and corrections it
  was drawn from, which is the only reading under which "the same invariants every session
  while new ones arrive" is true.
- **The experiment harness has a drift figure, and it is the size of the effects it was
  deciding.** `h2h/store_shape.py` rebuilds each fixture's store offline and counts what the
  read path branches on. The change reverted in v32 fires only under five typed records, and
  the three fixtures its adverse rule fired on hold seven to twelve, so the code never ran there.
  Those four fixtures are one build against itself in different grids: pooled 200/216 against
  188/216, p = 0.079. Pairing the cells on the task recovers nothing, so `run_h2h.py` gained
  `--share-seed`, which makes one arm seed and hands its store to the others.

- **The agent is shown what is on record, not only what a query returned.** Six builds
  delivered the current decision in 27 head-to-head cells out of 27 and the agent acted on it
  in 4 to 9, writing "no current recorded decision" with the decision in front of it; five of
  those builds changed what Muninn *tells* the agent and none of them moved it. Reading the
  competitor's own cells showed why: it delivers an index of every decision once per session
  and the agent asks for what it wants by id. `[muninn:catalog]` now does the same with no
  model: one line per active decision, standing rule and correction, newest first, with
  `replaces #n` read from `invalidated_by` and `conflict` where two active records disagree,
  under a 300-token budget whose last line says whether the list is complete. `muninn show
  <id> [<id> …]` pulls any entry in full and returns nothing for a retired id. On the shipped
  build: **54 of 54 against claude-mem 13.24.23's 25 and agentmemory 0.9.29's 1**, with a
  no-memory control at 0 of 54, the retired value written into none of the 54 where
  claude-mem writes it into 10 (`results/h2h-v17/`, re-measured 2026-09-23).
- **A moved file is not a retirement, and saying so is worth twelve cells.** Two sentences in
  the startup summary took 39 of 54 to 51 of 54 (exact Fisher p = 0.0036) with nothing else
  changed. Eleven of the thirteen remaining failures were an agent reading a removed file as a
  revoked decision. This is the seventh attempt in this project to move a number by changing
  what Muninn says and the first that worked; the six before it are published too.
- **Deleting a file used to delete the memory of it.** Every `-` line of a diff fed the
  retirement rule, a deleted file's included, so one commit that moved a config directory
  retired the current decision *and its source episode* for six topics with no heir. Active
  decisions went 21 → 16 on the grid that found it. A value that disappears with its file is not
  evidence that the decision changed. Costs nothing: retirement 27/30 and false retirement
  0/30 with the guard and without it.
- **The hooks were 7 to 16 times over contract on a store at the schema's own cap**, and the
  perf gate could not see it: its fixture had no event cue and no retired record, so the path
  that was slow never ran. At 20 000 records SessionStart measured 128 ms against a 10 ms
  contract and the prompt hook 67 ms. Four causes, each measured: the delivery ledger wrote one
  line per gated record (4 200 a prompt, 14 MB in 32 prompts) and re-read them on the next;
  `cue::merge` formatted blocks after the budget was spent; `cue::evaluate` ran two queries per
  candidate; and the session-start cue loaded every invariant in the store to render sixteen.
  Now 2.7 ms and 3.7 ms, with the gate's fixture rebuilt to run at the cap, to contain what
  production contains, and to build its full-text index the way a running store builds one.
- **The latency gate ran at a quarter of the size it published.** `docs/claims.md` gives the
  hook figures "at 20 000 records", which is the schema's own cap; the fixture used 5 000. At
  the cap SessionStart measured **10.5 ms against its 10 ms limit** and CI could not see it.
  Two query plans, the same mistake twice: the catalogue's page query and its per-line conflict
  test both let SQLite take the index on `kind`, which abandons the index that answers the
  ORDER BY and sorts every active decision into a temp B-tree before `LIMIT 121` throws it
  away. A unary `+` on each `kind` term leaves what they select unchanged and takes the term
  out of the planner's reach: **23.9 ms → 0.77 ms** end to end on a 20 000-record store. The
  fixture's default is the cap now, and a test asserts both query plans so the `+`, which reads
  like a typo, cannot be tidied away.
- **Three experiment oracles were reading the instrument.** `muninn recall` printed
  `terms: … · 0.53 ms` on stdout ahead of the blocks, and loop 1, loop 8 and `eval_code.py`
  searched that whole stream for the value they were looking for. The retry-budget cell goes
  from `3` to `7`: `0.53 ms` contains the old value and `session s017` the new one, so three
  runs of the same command gave 9, 8, 8 on a fixture documented as deterministic. The header
  moved to stderr and the oracles read block text on token boundaries. Re-run on both held-out
  sets, every retirement figure reproduces and loop 8's delivered figures read **higher**, not
  lower. The old oracle was finding the *old* value inside a session id.
- **Nine invariants belonged to another conversation.** Four came from the prompts that
  generated loops 8, 9 and 10 ("The replacement must not contain the original as a substring");
  four were lines of a scaffold's JSON contract inside a PM-Bench payload whose blocks start
  with `USER:`. They were delivered at every session start as rules of this project.
  Re-capturing all 1 919 transcripts: 29 invariants before, 20 after, and the nine that go are
  exactly those.
- **A compaction summary was being served as something the user said.** A third of the episodes
  one transcript yields come from those turns and all of them read `user:` at trust 1. They are
  the assistant's own words condensed; they now carry a `summary:` label and trust 0, which is
  the level the renderer frames as "treat as a hint, not a fact".
- **Nothing had ever tidied the full-text index.** `optimize` appeared in this repository once,
  in the bench fixture, right after a bulk load. Production writes a handful of records a turn,
  so a store at the cap is thousands of small commits and its index is in as many segments:
  **918 segments and a BM25 query at 8.56 ms, against 6.54 ms once merged.** `maintain` runs the
  optimize, 22 ms the first time and 0 ms after, and the fixture builds its index the way a
  running store does, so the gate stops measuring one no store has.
- **Two health checks could not fire.** `render` compared two `meta` keys nothing has ever
  written, so it read "cold: fewer than two renders" from the day it was added; the fingerprint
  is rolled by `maintain` now. `capture` reported "queue empty" by reading a key nothing writes,
  a green that asserts rather than observes, and is removed, because the question it meant to
  ask is check 1's and check 1 answers it from keys that exist. There are ten checks where the
  module header said nine and there were eleven.
- **On decisions that never reach the code, this engine does not beat a store-everything
  memory.** Five phrasing sets were generated after the fact, each registered before it ran, and
  the shipping build measured on all five reads **218 of 270 against claude-mem's 206 of 269,
  p = 0.25** — ahead, not distinguishably, and **not claimed**. It splits: on the four sets whose
  messages are sentences, 200 of 216 against 175 of 215; on the one where four of ten pairs are
  a bare value, **18 of 54 against 31 of 53**. A turn that is one word contains no statement for
  a typed ledger to record, the rule that would have invented one was built and reverted after
  reading what the assistant actually replied, and that is what this costs without a model.
- **The harness is not the user.** Claude Code injects `<task-notification>`,
  `<system-reminder>` and slash-command blocks inside `type: user` lines with no `isMeta` flag:
  134 and 56 of them in this project's own transcripts. They were captured as things the
  user said, at trust 3. With the sentinel lines it writes on the user's behalf, that was 40 %
  of the turns this project's own memory held. Both transcript parsers strip them now.
- **What you paste is not what you decided.** Fenced blocks and blockquotes no longer feed the
  typed extraction. One "decision of this project" was a line of claude-mem's output pasted
  into the chat. A denied change (`No cambié nada`) is no longer a change, a sentence ending in
  a colon is no longer a statement, `ahora` alone is no longer a Spanish change marker, and an
  abbreviation's full stop no longer ends a sentence (`CHECKOUT debe llamarse igual (p` was the
  whole of a record). Fourteen decisions on five real transcripts become nine, and every
  held-out figure is unchanged.
- **The assistant's own reply is read when it names both values.** "Got it, switching the TLS
  backend from openssl to rustls" identifies what a replacement replaced where no lexical test
  can, which is the `[Z5]` ceiling. Its reach is measured and small: 27 % of recorded change
  replies in sessions where Muninn was injecting the earlier decision, 10 % with claude-mem,
  and 0 of 45 with no memory in the loop. Delivery of the stale record is what makes its
  retirement possible.
- **A block stops when the matches stop.** A hit scoring worse than half the first hit's bm25
  is not served, and a trust-3 record is never cut. It moved no cell and took the window cost
  from 2.14 to 1.84 times claude-mem's before the catalogue put it back up.
- **Measured and not kept:** citing the commit in a catalogue line (43/54 against 41/54,
  p = 0.82, reverted); a 594-character startup summary instead of 1 768 (35/54 against 41/54 —
  the registered rule would have adopted it on a non-significant test and was wrong to);
  turning the per-prompt block off, which reaches 1.84 times the window cost and loses about
  four answers in fifty, so it ships as `muninn config prompt-delivery off` and not as the
  default. Pairing a replacement with what it replaces by vector is now closed on 42 pairs as
  well as on 10: 3 ranked first, where chance is 1.

- **The memory reads the repository, not only the conversation.** Every lexical rule for
  noticing that a decision was replaced runs out in the same place: 23 of 30 held-out
  replacements share no content word with the message that replaces them, and neither
  embeddings nor a stemmer reaches them. `maintain` now reads the diffs of the commits it
  captures. A hunk where one line became one line, with a decision's value on the first and
  not on the second, says what replaced what; so does a value that a commit took out and that
  no tracked file holds any more. The record naming it is retired, what the line became is
  recorded with the commit behind it (`commit_linked`, trust 2, anchored to the file), and
  the question that reached the old answer reaches the new one. Nothing is invented from a
  diff: a removed word only counts if a record already named it, and a swap that retires
  nothing writes nothing. Measured on two held-out sets generated after the engine was frozen,
  with the commit subject deliberately uninformative: retirement 17/30 → 29-30/30, and 5-6/30
  → 29/30 when the revision is not adjacent to the decision; the current answer delivered
  8-11/30 → 19-25/30, and 21-29/30 where the conversation never names the new value at all.
  False retirement 0/30 in all eight conditions (`experiment/loop8/`, `loop9/`).
- **Three defects the loop-8 grid found before it could be trusted.** git parses `--since=@0`
  as *now*, not as the epoch, so a fresh store was told its repository had no history and
  captured nothing until its second `maintain`, so every new install has been missing its own
  past. Topic inheritance restated the retired value on the `topic:` line whenever the value
  was lowercase, because the filter was `name_tokens`, which knows `PgBouncer` and not
  `sequelize`. That was an F1 leak worth six held-out cells. And a commit hash is part of an indexed
  record's text, so a grid that commits with wall-clock dates is not deterministic: one cell in
  thirty flipped between runs.
- **An accented query matched nothing.** `fts_term` dropped the accented letter instead of
  folding it, so `móvil` became `mvil` while the index holds `movil`; a non-Latin script was
  emptied outright. Measured on an accented query against an accented record: 0 blocks before,
  1 after.
- **What Muninn tells the assistant about itself was wrong in three places, and one of them
  argued against using the memory at all.** The injected startup note said "Do not … paste
  blocks into files". It meant do not copy a block's header and evidence line, and an
  assistant asked to write a decision into a document read it as forbidding that. It listed
  six kinds of block, of which three (`no-rebuild`, `stale`, `lineage`) the engine never
  emits, while the four it does emit most (`decision`, `invariant`, `deadend`, `correction`)
  were missing; the fictional `stale` was described as "a fact was retired, assume neither old
  nor new", which is close to what several head-to-head cells came back saying. And the
  shipped skill claimed nine health checks where `muninn doctor` prints ten. All three
  documents now describe the engine that exists, and say the other half out loud: use what a
  block says as freely as anything else you know, in your own words.
- **`why --all` could not find the value it exists to show you.** A retired record leaves the
  full-text index, which is what F1 is for; `--all` is the door back in for a person, and it
  asked that same index which of the question's words were worth searching for. The word you
  would ask about is the one guaranteed to be missing from it, so `muninn why --all PgBouncer`
  returned three commits and no PgBouncer. Under `--all` the words are now taken as typed.
- **The migration that would have emptied every existing index.** Schema 2 rebuilds the
  full-text index once, and the guard that decided whether to rebuild asked
  `SELECT count(*) FROM record_fts`, which, on an external-content FTS5 table, is answered
  from the content table. It was never zero, so the rebuild never ran and every store
  upgrading from a v1 binary would have come up with no index at all. Found by writing the
  upgrade test, fixed, and checked end to end against a store written by the previous build.
- **A value that is a number is read from the diff too.** A number is invisible to a diff read
  for words: the unit is on both lines and the number is not a word, so `10 connections` →
  `25 connections` left nothing that went away. The hunk's two lines are now read as quantity
  slots, which is the rule the conversation already used: on a held-out set of ten measured
  values, retired 10/30 → 19/30 and delivered 9/30 → 18/30, with false retirement still 0/30.
- **A noun is not an announced change.** `\bmigrat` matched `migrations` as readily as
  `migrating`, and `\bcambi` matched `los cambios fueron…`, so any later sentence containing
  one of those nouns could retire a decision it shared two words with. On a held-out set built
  to contain that shape, **3 of 15** true decisions survived; now 12 of 15, with recall
  unchanged in every cell of loops 8 and 9. The gap was found by running on a real store,
  this project's own transcripts, where three of four sampled retirements were wrong.
- **A word the repository uses everywhere is not a value.** The same real store retired a
  record about `delivered` because a commit changed a line containing the word. A word living
  in more than three tracked files is no longer read as a value unless the record spells it
  like a name; every held-out figure is unchanged.
- **The index is stemmed, and a question whose every word is filtered out is no longer met
  with silence.** FTS5 `porter` (schema 2, with a one-off rebuild on migration) plus a
  fall-back that asks the index itself for a word the vocabulary does not hold, and a second
  pass over the words the stop list and the rarity test dropped when they take all of them.
  Ablation: porter and the fall-back are worth 1-4 and 4-5 held-out cells; a prefix back-off
  that scored well on the development set moved exactly nothing on either held-out set and was
  deleted.

- **Gate 5a: the compiled controls were measured end to end, and it took three held-out sets.**
  Gate 1 had scored whether a sentence *can* be enforced (precision 0.905) and stopped there.
  `muninn-bench enforce` builds a throwaway project for each hand-labelled tool call, runs
  `compile` → `apply --yes`, and feeds a harness-shaped payload to the real `hook PreToolUse`;
  every call is labelled from **the rule's own words**, so a control broader than its rule is a
  failure rather than a silence. Run 1 (set A, 84 cases): **FAIL**: the controls fired, and one
  benign call in eight fired with them, every case the same shape (a rule about `main` denying
  every force-push, one about `pkill -f zellij` denying every `kill`, one about `.env` denying
  `.env.example`). Run 2 (set B, 71 cases): **FAIL** the other way, with false blocks down to
  **0/36** on a set the fixes were not fitted to, block rate four cases under the floor, one of
  them an engine bug the run found. Run 3 (set C, 53 cases over 28 rules from 22 files none of
  the others touched): **PASS, 0.920 block / 0.000 false block.** All three runs, their
  pre-registrations and their raw data are published (`corpora/claude-md/GATE5A.md`,
  `experiment/results/gate5a-holdout{1,2,3}/`).
- **Nine narrowings, so a control is no wider than the rule it came from.** A backticked
  invocation with its own arguments emits that invocation, not its command head; a rule marked
  as the root or whole-repo form emits an end-anchored control; a rule naming a remote scopes to
  it; a branch-scoped force-push reads the target from the command and the bare form from the
  checkout; `git config` matches the writing forms so `--get` still reads; `.env` no longer
  matches inside `.env.example`; an extensionless protected path covers its subtree; `git stash`
  reaches the control that already detected it; the full-suite control knows the runners the
  corpus names. A rule that carves out named paths now compiles to `interpretive_only`, because
  no control can subtract one path from another. That coverage is given up on purpose.
- **A `new_file` hook condition judged the wrong file.** It resolved a relative tool path
  against the process's working directory rather than the project root, so `Write README.md`
  was judged by whichever README the caller stood next to. Fixed, with a regression test.
- **The enforcement chain has tests.** `crates/muninn-cli/tests/enforce.rs`, 11 cases: compile
  alone enforces nothing, apply merges with foreign `settings.json` entries and revert removes
  only ours, `ask` degrades to a reminder on Codex, a branch-scoped rule stays on its branch, an
  unscoped one keeps its blanket control, every evaluation leaves a line including silence, a
  corrupt artefact never blocks the agent. From `emit` onwards nothing had been tested.
- **CI guards both F2 gates.** `muninn-bench rules --strict` fails below Gate 1's contract and
  `muninn-bench enforce` fails if the controls stop refusing what they should or start refusing
  what they should not. CI also now triggers on `master`, which it did not.
- **`docs/claims.md` has F2 rows**, which it had none of, and two more for the grids that are
  built and deliberately unrun: Gate 5b (does the control change what the agent does?) and a
  `native` arm that finally puts a number on "better than the harness's own memory". Both are
  pre-registered; neither is claimed.
- **Codex hook paths are quoted, and the threat model says what the code does.** `init --codex`
  interpolated `current_exe()` into a shell-form command unvalidated while
  `docs/threat-model.md` claimed it refused metacharacters. The path is now single-quoted, and
  one carrying a single quote or a control character is refused outright. The document's claim
  about the binary being pinned in `plugin.json` was also false and now describes the release
  bundles that make it true.
- **Install without a Rust toolchain.** Every release publishes a plugin bundle per platform
  with the binary already in `plugin/bin/`, stamps the tag's version into `plugin.json` and
  `marketplace.json`, and ships `install.sh` as an asset. `scripts/install.sh` pointed at a
  repository that does not exist, defaulted to 0.1.0, covered three of four published targets
  and filled one of the two places the binary is needed; all four are fixed, and the README
  leads with the no-Rust path.
- **Two cue defects.** `muninn init --cues` overwrote `.muninn/config.json` instead of merging
  into it. And `glob` and `cooldown` cues, which the schema accepts but no evaluator checks,
  counted as satisfied, so a group containing one fired on its other cues alone, having
  checked a condition nobody evaluated. They are refused on import and the conjunction fails
  closed.

## 0.2.0 — 2026-09-17

Built from the source measured as `muninn-latest` (binary `1356069a`) in the head-to-head; the
release binary differs from it only by the version string.

- **Replaced decisions detected from ordinary conversation.** Capture keeps each thing the user
  says as its own decision (origin `user_said`) and retires an earlier decision or short episode when
  a later message replaces or withdraws it: change and reconsideration cues ("switch to", "on second
  thought", "never mind", Spanish "mejor", "cambia"), a new value named in the same slot, labels
  compared without their shared words, and short follow-ups ("let's go with that instead") tied to the
  most recent statement. The replacing record inherits the topic words it omits. Built in five
  improvement loops, each frozen and then measured on phrasings written after the freeze
  (`experiment/loop1`–`loop5`): on the latest held-out set the earlier statement is retired in 21/30
  and recall serves only the current one in 12/20 English cases (0/30 and 0/20 before loop 1).
- **Sessions ended by a headless run are no longer lost.** Hooks note every transcript they see;
  the write path ingests any that the asynchronous Stop hook did not finish.
- **Validator.** An episode's own `assistant:` label is not treated as a role injection (short
  episodes were dropped before delivery).
- **Head-to-head without labels (v1, three runs, 27 replacement cells per arm).** 0.2.0: 27/27;
  claude-mem 26/27 (tie, p = 1); agentmemory 12/27; no memory 1/27. The seed wording of this grid
  was used during the loops, so the result is not held-out; v2, with new wording, is pre-registered
  and running.

## 0.1.0 — 2026-09-14 (MVP, measured)

Tagged at the commit that registered the head-to-head with this build (`973ef470`). In that
head-to-head it scored 12/27 against claude-mem's 26/27 (p = 4.6 × 10⁻⁵): it did not detect replaced
decisions in ordinary conversation.

Everything below carries a measurement; the reports live under
`crates/muninn-bench/experiment/` and `crates/muninn-bench/corpora/claude-md/`.

- **F2 — rule compiler.** CLAUDE.md / AGENTS.md / `.claude/rules` rules → `deny`/`ask`
  permission rules and PreToolUse conditions, applied only after a diff. Gate 1:
  precision 0.905, recall 0.864 on a clean 100-rule hold-out; corpus of 330 public files,
  92.9 % of rules interpretive-only.
- **Literal capture.** Transcripts (Claude Code JSONL, Codex rollouts) → literal
  episodes (long turns chunked), corrections and invariants (user_said, trust 3),
  commit-linked decisions (trust 2), dead ends (tool_observed, trust 1); user steering
  inside tool results captured; secrets redacted by shape and entropy. Gate 2: with
  literal delivery 19/25 vs 2/25 without, length-matched control 4/25 (+0.68
  [+0.56, +0.80]).
- **F1 — filter.** Supersession, anchor validation, reverts, explicit revoke; retired
  records never served; conflicts served as conflicts. Gate 3, two model families:
  filtered vs render-matched unfiltered +0.22 [+0.11, +0.33] and +0.19 [+0.07, +0.30];
  retired records served 0/180 cells; retired value written 0 % vs 7–22 %.
- **`muninn why`.** Routed, invoked, literal records with provenance, lineage, conflicts
  and a sufficiency marker; lexical + exact-kNN sidecar fused by RRF; 55 ms.
- **Embedding sidecar.** potion-base-8M, checksummed, write path only; 52 ms load,
  8.5 ms per 200 texts, kNN bit-identical 1 000/1 000.
- **Symbol graph.** tree-sitter grammars for Rust, TypeScript/TSX, JavaScript/JSX,
  Python, Go compiled in; 5 000 files in 6.8 s, unchanged re-scan 40 ms; 12.5 MB binary.
- **F3 — cues and compaction.** Cues derived on the write path, indexed evaluation
  (p99 1.5 ms at 15 000 cues), tool-time delivery, event reinjection at session start
  and after compaction (decay probe 100/100), compaction-summary claims checked against
  exit codes. Gate 4 §1: dir/symbol cues vs lexical-only +0.08 [−0.08, +0.25] — not
  distinguishable, shipped off by default (`muninn config cues on`).
- **Reliability.** Read hooks open the store `query_only` and never block past ~93 ms;
  the write path waits (`BEGIN IMMEDIATE`, 700 ms in hooks, 5 s in `maintain`);
  15 fault-injection scenarios × 200 in CI; hook p95 at 20 000 records: SessionStart
  2.1 ms, UserPromptSubmit gated 0.86 ms / full 3.5 ms.
- **Hardening.** Exec-form hooks, checksummed install with Sigstore bundle verification,
  `muninn scan-config` for unpinned MCP servers, over-broad Bash allow rules and skills
  that pre-approve a shell; block validator against role/instruction injection;
  boot block ≤ 1 000 tokens checked in CI.
- **Post-gate improvements (measured).** Every delivered block carries an `evidence:`
  line (transcript and offset); one block per turn; newly embedded records within
  cosine 0.95 of an older active record of the same kind are retired as variants
  (restated summaries measure 0.968, distinct-but-similar turns 0.69–0.89);
  corrections only count a leading "no"; `muninn init` adds allow rules for
  `muninn why`/`muninn status`; query expansion through the symbol graph, +0.125
  [+0.000, +0.292] over plain lexical on the 72-cell cue grid, shipped opt-in
  (`muninn config expand on`) — withdrawn after the five-run replication measured
  −0.125 [−0.275, −0.025] (`GATE4.md` §1 replications); PM-Bench with the fired items next to the step
  measured worse (57.0 % vs 60.6 %) and was not kept. Dogfooding starts in this
  repository (plugin from the local marketplace; the manifest no longer lists the
  standard hook/skill/command directories, which Claude Code loads by itself).
- **Boot summary by hook.** `muninn init` no longer writes into CLAUDE.md / AGENTS.md;
  the SessionStart hook injects a ~425-token summary (capped at 500, CI-checked) and
  the skill keeps the long form. Measured against the file vehicle on 84 paired cells:
  +0.119 [+0.000, +0.262], not inferior. `muninn init --boot-file` restores the file.
- **Log folds without loss.** Heartbeat and delivery logs are folded from a watermark
  kept in the store, inside the write transaction, instead of renaming the live file:
  concurrent SessionEnd hooks lost heartbeats (fault scenario 9 failed in each of three
  200-repetition runs, one of them without the Codex changes; passes now), and a log over the
  64 MB read bound lost its remainder. Files rotate at 4 MB. Per-session delivery
  de-duplication still reads only unfolded lines, the window the gates measured.
- **Codex 0.154 transcripts.** codex-cli 0.154 writes turns as typed items and wraps
  tool calls in code-mode scripts; capture read 0 turns from its rollouts. The parser
  now reads the items (prompts, replies, commands with exit codes, file changes): the
  five rollouts of the probe yield 7 turns.
- **Codex tool-time hooks.** Codex edits files through `apply_patch`; PreToolUse and
  PostToolUse now match it and read every file in the patch, so compiled deny rules,
  pre-edit cues and the turn context cover Codex edits. Confinement denies a relative
  `../` path to a new file. `muninn init --codex` writes the new matchers.
- **Instrument integrity (experiments).** The `off` arm has no store, hooks or `MUNINN_*`
  variables; cells live outside the repository tree; in a cell the PreToolUse hook denies and
  counts store reads and escapes (`deny:store-access`, `deny:escape`). Found by the first
  Codex Gate 3 grid, where a no-memory agent located the store from the engine's source
  (kept as `results/gate3-codex-v1-leaky/`). With the fix: Gate 3 on Codex / gpt-5.6-sol,
  literal 27/27, unfiltered 0/27 (18 retired values written), off 0/27, 0 denials in 90 cells.
- **Compaction reinjection says what it cut.** `decay_probe.py` (committed, one command) gives
  100/100 at 10 invariants; at 20+ the 700-token budget delivers 16, and PostCompact now ends
  with `[muninn:gated] N more … did not fit`.
- **Reproducibility surfaces.** `experiment/REPRODUCE.md` (one command per number),
  `docs/claims.md` (claimed / pending / not claimed), OpenTimestamps proofs of every
  pre-registration commit under `experiment/prereg-stamps/`, per-run manifests and bridge
  canaries for PM-Bench round 8.
- **Not done, on purpose.** See `docs/scope.md`. Codex replication of the gates is
  not measured yet: the harness now runs (hooks fire under `codex exec` 0.154.0 with
  the project `hooks.json`; one smoke cell, `PREREGISTRATION.md`), no grid has. PM-Bench is measured in
  `GATE4.md`: rounds 1–3 below the paper's 65.1 % line (bridge later found to leak the
  user's global CLAUDE.md); rounds 4–5 with Muninn as the typed intention store and an
  isolated bridge reach 96.3–96.7 % set F1 on claude-sonnet-5 (rounds 5 and 7, 3 runs each) against 79.8 % / 77.9 %
  for the paper's own scaffolds on the same model.
