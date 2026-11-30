# What Muninn does not do

Each row is a decision with its evidence id (`research/00-evidence-log.md`), not an
omission. The table mirrors `design/ENGINE.md` §12.

| Not in Muninn | Why |
|---|---|
| Consolidation, reflection, LLM summaries of memory | Consolidated memory scores below no memory [C1] [K10]; the products that do it name it as their weakest part [P3] [X4] |
| A model on the write path that judges which record a message replaces | Measured end to end [Z11]: the best CPU model (Qwen3.5-9B) finds the right record but also marks related ones, and on the separated English and Spanish grids it reads 46/54 against 48/54 without it (p = 0.78). v41's delivery, newest word first, already gets the agent to the current value; a 6 GB runtime buys nothing measurable |
| Vectors in the hook read path | 35–106 ms model load per process [I2]; dense+HNSW answers differ between runs on 80 % of queries [V4]. Closed from both sides in-repo: skipping the model load costs 6.71 ms of tokenizer parse, still ~2x the whole hook [Z1], and on non-degenerate queries in a 440-record haystack the lexical branch already reaches the target 10/10, the dense one 4/10 [Z2] |
| An embedding sidecar, anywhere | It shipped on the write path, for `muninn why` only, until 2.0.0. In eleven real stores no vector had ever been written, and `muninn why` answers usage-v2's questions the same without it (usage-v4, section D), so it was removed with its model download |
| A symbol graph, and directory or symbol cues | Cue-anchored delivery was not distinguishable from keyword search (+0.08 [−0.08, +0.25]) and shipped off. None of 79,534 delivery rows in those stores came from such a cue, and the build without the graph returns the same ids on 150 of 150 replayed prompts (usage-v4, section D). Removed in 2.0.0 with `PostToolUse` and the turn-context log that fed them |
| A knowledge graph | Eight months of an operational log never failed on expressiveness [G3] |
| Fine-grained bi-temporal ledger, "unprovable" states, evidence strength | With a render-matched control the fine mechanism is indistinguishable from zero; coarse invalidation is what pays [X1] |
| Ebbinghaus decay, learned importance | No measurement asks for it [P2] |
| Imported skills | −1.3 to −4.2 pp [J2] |
| More than two MCP tools | Zero voluntary memory operations in 114 turns [K1]; every tool is a toll [H2] |
| A proactive "why" | `muninn why` is invoked by the agent or the user, never injected [K3] |
| Deleting records | Retired records stay on disk, leave the index, and are never served; `muninn why --all` shows them |
| Reading the harness's native memory | Muninn is the only memory; `muninn init` turns the native one off for the project (`--keep-native` keeps it) |
| Team transport | Needs signed provenance and admission control [C5]; deferred |
| Review-comment capture | Needs an API; deferred [K14] |
| Other harnesses (OpenCode, Pi, Cline) | The MVP covers Claude Code and Codex; an in-process addon is a decision for Muninn 1.1 |
| Retiring a decision on an uncommitted edit | The working tree is not evidence: an edit can be reverted in a minute and there is no revalidation path that could put the record back. Only a commit counts, and only where its hunk or the tree says the value is gone |
| Trusting a commit's author | `git log` is read as the repository presents it; anyone who can land a commit can retire a record. Not defended (see `docs/threat-model.md` §6), and strictly less powerful than what that person can already do to the code |
| A model, or a new extractor, deciding what gets recorded | The records are typed by rules over the words of a message. A structural extractor read precision 0.6111 against 0.2174 on held-out messages and left one valid retirement undone, so it did not ship (usage-v4, A3 and B1). `muninn remember` is the explicit path: the assistant passes your sentence and it is yours only when found word for word in what you typed |
| Treating a queued or scripted Codex message as the user's | In Codex 0.166.0 any process can add to a session's queue, and a queued item names no author. Such a message, a `codex exec` prompt and a session not opened by a person are kept as excerpts at trust 1 and never typed |

What it does, with numbers, is in `README.md` and the gate reports in
[illien-dev/muninn-experiments](https://github.com/illien-dev/muninn-experiments/tree/bc2fe5c7a73cdee32ea7b8bcccb6daeaf7287bf3/experiment/).
