# Installing and using Muninn

This page has every step to install Muninn, turn it on in a project, keep it up to date and
look at what it remembers. The [README](../README.md) has the short version.

## Install

You need Claude Code or Codex. You do not need to know how to program. Installing is done once
per computer; after that, you turn Muninn on in each project where you want memory.

It works on Windows, macOS (Apple silicon and Intel) and Linux. On Windows, Claude Code needs
[Git for Windows](https://git-scm.com/downloads/win) installed, the same thing Claude Code
itself asks for; Codex needs nothing extra.

### Claude Code

Type these two lines in Claude Code, one at a time:

```text
/plugin marketplace add illien-dev/muninn
/plugin install muninn@muninn
```

Restart Claude Code. The first session downloads Muninn itself, a single file of a few
megabytes (5.5 MB on Windows), and checks the download before using it.

### Codex

Run these in a terminal:

```sh
codex plugin marketplace add illien-dev/muninn
codex plugin add muninn@muninn
```

Open Codex, type `/hooks` and approve Muninn's hooks. Codex runs no plugin hook until you do.
The first session after that downloads Muninn, the same way as in Claude Code.

## Setting up a new project

Muninn stays silent in a project until you turn it on there. Do it once per project, on each
computer you work from: the memory lives on your machine, not in the repository, so a fresh
clone starts without it.

**In Claude Code**, open the project and type:

```text
/muninn:init
```

**In Codex** there is no command for this, so you ask Codex to do it. Open Codex in the project
folder, paste this message and send it:

```text
Run `muninn init` in this project, then `muninn status`. If `muninn` is not found, use `~/.local/bin/muninn` instead (on Windows, `~/.local/bin/muninn.exe`). Show me what both commands print.
```

Codex may ask your permission before running them; say yes. When it's done, the last line it
shows starts with `MUNINN` and says `GREEN`.

If you prefer the terminal, run this inside the project folder instead:

```sh
~/.local/bin/muninn init
```

On Windows, in PowerShell: `~\.local\bin\muninn.exe init`.

That file appears after your first Codex session with the plugin installed. If it isn't there
yet, open Codex once, close it, and try again.

To check it in Claude Code, type `/muninn:status`: it prints a line starting with `MUNINN` that
says `GREEN`. Memory starts filling from that conversation on. If you use both assistants on the
same project, one `init` covers both.

### What `init` changes in the project

- It creates the `.muninn/` folder, where the memory is kept, and adds it to `.gitignore`, so
  your conversations never end up in a commit.
- It turns off Claude Code's own memory for the project. `muninn init --keep-native` leaves it
  on.
- It lets the assistant run `muninn why`, `muninn status` and `muninn show` without asking you
  each time.
- If you use Codex without Muninn's Codex plugin, it writes `.codex/hooks.json`. That file names
  the `muninn` program by its full path on this computer, so do not commit it. On another
  computer, run `muninn init` there.

Running it twice is harmless. To remove Muninn from a project, run `muninn clean --yes`: it
undoes exactly what `init` changed.

## Turning CLAUDE.md rules into settings that block

Claude Code reads `CLAUDE.md` as context, and a rule in it can be lost when a long conversation
is compacted or simply not followed. Muninn turns a rule such as "never edit the migrations
folder" from `CLAUDE.md`, `AGENTS.md` or `.claude/rules` into Claude Code permission rules and a
deny hook, so the edit is refused before it happens. It shows you the proposed settings first
and changes nothing until you say yes:

```sh
muninn compile && muninn apply
```

In Claude Code, `/muninn:apply` does the same.

## Using it

You don't need to do anything. Muninn listens while you work. If you are curious, you can ask it
what it knows:

```sh
muninn why "why did we pick zstd"   # what stands now, and what it replaced
muninn why --all "compression"      # the retired decisions too
muninn status                        # is everything healthy
```

When you state a rule or a decision, the assistant can also keep it on the spot with
`muninn remember`. It counts as yours only when the sentence is found, word for word, in a
message you typed in that session.

An agent the assistant starts for a side task gets your rules and corrections too.

## Updating

- Claude Code: open `/plugin`, choose the muninn marketplace and update it, or turn on
  auto-update there once.
- Codex: run `codex plugin marketplace upgrade`.

Restart the assistant afterwards. You don't run `muninn init` again: the first session after an
update fetches the new version, and the memory you already have stays.

### From 1.x to 2.0

Version 2.0 changes the format of the memory once, the first time it writes to it. Nothing you
recorded is retired or deleted. On a copy of our largest store that took 3.5 to 3.8 seconds.
A 1.x Muninn refuses the memory afterwards and stays silent, so update every computer that
opens the same project folder.

`muninn embed`, `muninn symbols` and the `cues` setting are gone. None of the eleven stores
we reviewed held an embedding, and none of the 79,534 deliveries on record had come from a
symbol or a file cue. The [changelog](../CHANGELOG.md) has the full list.

## Speed

The hooks are held to hard limits in CI with a full store of 20 000 records. On a Linux machine
a session start took 5 to 6 ms and a message that gets an answer 4 to 5 ms (95th percentile). On
Windows, where starting any program takes longer, they took about 14 ms and 15 ms. No AI model
runs while it answers the assistant.

## When something breaks

Your session carries on. Every hook exits cleanly even when something inside it fails, and the
error goes to a log in `.muninn/log/`. A test drives the real hooks 200 times per run, including
with the database corrupted, and fails if a hook blocks or a retired decision leaks out.
`muninn status` tells you what is wrong.
