<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/hero-dark.svg">
    <img src="assets/hero-light.svg" width="100%"
         alt="Muninn, the rune raven. Remembers what you decided, puts away what you changed. In a Claude Code window the user says on day 1 let's use SQLite and on day 4 switch to Postgres. Each message becomes a decision card in Muninn on the user's computer, and the SQLite card is stamped retired. On day 18 a new session gets only the Postgres card and answers using Postgres. 93% of tasks used the current decision, against 78% with claude-mem; 0 of 54 old decisions were written back.">
  </picture>
</p>

<h1 align="center">Muninn: persistent memory for Claude Code and Codex CLI</h1>

<p align="center"><b>Claude Code memory that remembers what you decided and puts away what you changed.</b></p>

<p align="center">
  <a href="https://github.com/illien-dev/muninn/actions/workflows/ci.yml"><img src="https://github.com/illien-dev/muninn/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/works%20with-Claude%20Code%20%C2%B7%20Codex-a63a24" alt="Works with Claude Code and Codex">
  <img src="https://img.shields.io/badge/runs%20on-Windows%20%C2%B7%20macOS%20%C2%B7%20Linux-30363d" alt="Runs on Windows, macOS and Linux">
  <img src="https://img.shields.io/badge/cloud-none-8cc06f" alt="No cloud service">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0--only-30363d" alt="License: AGPL-3.0-only"></a>
</p>

<p align="center">
  <a href="#what-changes-for-you">Example</a> ·
  <a href="#what-you-get">What you get</a> ·
  <a href="#how-the-claude-code-memory-plugin-works">How it works</a> ·
  <a href="#does-it-work-test-results">Results</a> ·
  <a href="#install">Install</a> ·
  <a href="#questions">Questions</a>
</p>

---

**Muninn is persistent memory for Claude Code that keeps up when you change your mind.** The
same plugin works as Codex CLI persistent memory. Each new session of Claude Code or Codex starts
from zero, so you explain your project again. Muninn remembers what you decided, and when a
decision changes it puts the old one away, so the assistant only sees what is true now. It runs
on your computer. You don't need to program, and there is no account, cloud service or API key.

<a id="a-quick-example"></a>

## What changes for you

<p align="center"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme/demo-dark.svg">
  <img src="assets/readme/demo-light.svg" alt="A new session asks how the project compresses files. A typical memory hands the assistant both cards, gzip from Monday and zstd from Thursday, and it answers gzip. Muninn has retired gzip and hands over only zstd, so the assistant answers zstd." width="100%">
</picture></p>

On Monday you tell the assistant to compress files with gzip. On Thursday you change your mind
and pick zstd. Two weeks later, in a new session, you ask it to write up how the project
compresses files. A typical memory tool hands it both messages, and it may pick the old one.
Muninn has retired Monday's decision and hands it only Thursday's, so it writes zstd. The gzip
decision is still in your history if you ever want to look.

<a id="what-else-it-does"></a>
<a id="rules-that-block-instead-of-rules-that-get-ignored"></a>

## What you get

<p align="center"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme/features-dark.svg">
  <img src="assets/readme/features-light.svg" alt="A path with four stops lit in turn: at a new session the assistant gets the catalog of what is on record; before a repeated mistake the dead end about a redis cache comes back; an edit to the migrations folder that CLAUDE.md forbids is denied; after a long chat is shortened, the lost rule comes back from Muninn." width="100%">
</picture></p>

- **It knows the plan before you ask.** A new session starts with a short list of the
  decisions, rules and corrections on record.
- **It does not repeat a mistake.** What failed last time comes back before it is tried again.
- **Your written rules hold.** `CLAUDE.md` is the file of instructions you write for Claude Code.
  When Claude Code ignores CLAUDE.md, a rule you turned into a setting with
  `muninn compile && muninn apply` still blocks the action, and you approve every setting first.
- **Rules survive a long chat.** When the conversation is shortened to fit, rules come back from
  Muninn, not from the summary: 100 of 100 times in our test.

<a id="what-happens-in-the-background"></a>

## How the Claude Code memory plugin works

<p align="center"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme/how-dark.svg">
  <img src="assets/readme/how-light.svg" alt="Inside a box labelled your computer: the question which port does the API use goes into Muninn, which finds the card API port is 8080 and hands it to the assistant under a 700-token limit. When the session ends, a new card is saved. A parcel heading for the cloud outside stops at the wall." width="100%">
</picture></p>

You never call Muninn. It rides along on the hooks Claude Code and Codex already run:

1. **A session starts.** The assistant gets the list of what is on record.
2. **You write a message.** Muninn looks for your words among the decisions that still stand and
   hands back the matches, at most 700 tokens, each with its date. No AI model runs here, so the
   same question gets the same answer.
3. **The session ends.** Muninn reads the conversation and keeps the decisions, rules,
   corrections and dead ends, in your words.
4. **A commit changes a value.** The decision that named the old value is retired on its own.

<a id="for-the-technically-curious"></a>
The design, every measurement and how to build it from source are in
[docs/technical-overview.md](docs/technical-overview.md). What we claim and what we don't is in
[docs/claims.md](docs/claims.md), what Muninn leaves out on purpose in [docs/scope.md](docs/scope.md),
and the changes between versions in the [changelog](CHANGELOG.md).

<a id="test-results"></a>
<a id="muninn-compared-with-claude-mem-and-agentmemory"></a>

## Does it work? Test results

We gave Muninn, claude-mem and agentmemory the same conversations, then asked the assistant for
work that depended on a decision that had later changed. A fixed check graded the answers, not an
AI judge.

| What was measured | Muninn | claude-mem | agentmemory |
|---|---|---|---|
| Used the current decision after a change in conversation | **252 / 270** (93%) | 208 / 268 (78%) | not in this run |
| …when the change also reached the code | **54 / 54** | 25 / 54 | 1 / 54 |
| Wrote a replaced value into its work anyway | **0 / 54** | 10 / 54 | not measured |

If you are looking for a claude-mem alternative, that is the difference: what happens after you
change your mind. The full comparison, the tools not tested yet and the raw results are in
[docs/why-muninn.md](docs/why-muninn.md).

<a id="setting-up-a-new-project"></a>
<a id="updating"></a>
<a id="using-it"></a>

## Install

<p align="center"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme/install-dark.svg">
  <img src="assets/readme/install-light.svg" alt="A Claude Code window types /plugin marketplace add illien-dev/muninn, /plugin install muninn@muninn, restart, /muninn:init and /muninn:status, ending on MUNINN 9/9 GREEN. Beside it: plugin added once per computer, .muninn folder once per project, memory on from this chat." width="100%">
</picture></p>

Type these two lines in Claude Code, one at a time, then restart it:

```text
/plugin marketplace add illien-dev/muninn
/plugin install muninn@muninn
```

Then turn memory on in each project where you want it, by typing `/muninn:init` there. The
status line, `/muninn:status`, should end in `GREEN`. It works on Windows, macOS and Linux.

<details>
<summary><b>Install in Codex</b></summary>

Run these in a terminal, then open Codex, type `/hooks` and approve Muninn's hooks:

```sh
codex plugin marketplace add illien-dev/muninn
codex plugin add muninn@muninn
```

Codex has no `/muninn:init` command, so you ask Codex to run `muninn init` in the project. The
exact message to paste is in [docs/install.md](docs/install.md#setting-up-a-new-project).
</details>

Updating, removing it from a project and turning `CLAUDE.md` rules into settings are in
[docs/install.md](docs/install.md).

## Questions

<details>
<summary><b>Does Claude Code have memory between sessions?</b></summary>

Only what is in `CLAUDE.md` and Claude Code auto memory, the notes it writes for itself. Neither
puts a changed decision away. Muninn adds long term memory for Claude Code: it keeps the decisions, rules, corrections and dead ends from
earlier sessions and hands the ones that matter back when you write a message.
</details>

<details>
<summary><b>How do I make Claude Code remember what I decided?</b></summary>

Here is how to make Claude Code remember it: install Muninn and run `/muninn:init` in the
project. From then on you just talk as usual. To see what it knows, run
`muninn why "why did we pick zstd"` in a terminal in the project, or ask the assistant to run it.
</details>

<details>
<summary><b>Why does Claude ignore CLAUDE.md?</b></summary>

`CLAUDE.md` is read as context, not as a setting, so a rule can be dropped when the conversation
is shortened or skipped during a long task. A rule you turn into a setting with
`muninn compile && muninn apply` blocks the action whether or not the assistant remembers it.
</details>

<details>
<summary><b>Does it work as Codex CLI persistent memory too?</b></summary>

Yes. Codex uses the same memory and the same hooks. If you use both assistants on one project,
one `init` covers both.
</details>

<details>
<summary><b>Is it a memory MCP server for Claude Code?</b></summary>

No. Muninn is not an MCP server: it works through the hooks Claude Code and Codex already run, so
the assistant does not have to remember to call it.
</details>

<details>
<summary><b>Does it send my conversations anywhere?</b></summary>

No. The memory is a folder called `.muninn/` inside your project, and `init` adds it to
`.gitignore` so it never reaches a commit. The plugin downloads Muninn once and checks it against
its checksum before it runs.
</details>

<details>
<summary><b>Will it slow my assistant down, or cost anything?</b></summary>

No. It adds a few thousandths of a second to each message, needs no API key and calls no paid
model. The measured times are in [docs/install.md](docs/install.md#speed).
</details>

<details>
<summary><b>Does it clash with Claude Code auto memory?</b></summary>

`init` turns Claude Code's built-in memory off for that project. To keep both, run
`muninn init --keep-native`.
</details>

## Limits

- It takes more room in the assistant's attention. Its reminders take about 2.4 to 2.6 times
  the room claude-mem's do. You can switch the per-message reminders off.
- It catches a change best in a sentence. "Let's switch to zstd" is easier to catch than
  a reply that is just "zstd".
- It cannot always tell which statement is newer. When it cannot, it keeps both, marks them
  as in conflict, and the assistant is told to ask you. The cases it still misses are listed in
  the [changelog](CHANGELOG.md) under "Not fixed".
- Languages don't mix well. Ask in English about something decided in Spanish, and it may
  not find it.
- It is a personal memory. On a team each person has their own, and a `git push` does not
  share it.
- It works with Claude Code and Codex only.

## About the name

In Norse myth, Odin keeps two ravens that fly out over the world every morning and come back at
night to tell him what they saw. Huginn is thought; Muninn is memory. Odin says he worries that
Huginn may not come back, and worries more for Muninn. Your assistant is Huginn: fast, and every
morning it starts from nothing. Muninn is the one that comes back carrying what you decided.

## License

Muninn is © 2026 illien, under the [GNU Affero General Public License, version 3 only](LICENSE),
with the extra terms in [`NOTICE`](NOTICE). Anyone may use, change, host and sell it. A changed
version that is shared or offered over a network must publish its source, and every copy keeps
the notice "Based on Muninn by illien". To contribute, read [CONTRIBUTING.md](CONTRIBUTING.md).
