//! `muninn init` / `muninn clean`: everything that touches files outside `.muninn/`
//! is recorded in `.muninn/init.json` so `clean` only undoes what `init` did.

use crate::output;
use anyhow::{bail, Context, Result};
use muninn_core::{caps, tokens, Db, Mode, ProjectPaths};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const BOOT_BLOCK: &str = include_str!("../../../plugin/templates/CLAUDE.muninn.md");
/// Compact summary injected by the SessionStart hook (`boot = "hook"`, the default).
pub const BOOT_HOOK: &str = include_str!("../../../plugin/templates/BOOT.hook.md");
const BEGIN: &str = "<!-- muninn:begin -->";
const END: &str = "<!-- muninn:end -->";
/// The whole store stays out of version control. Muninn is a personal memory: each person's store
/// is built from their own sessions, so nothing in it is meant to travel with the repository.
/// Earlier versions ignored only the database, logs and state, which left the Markdown mirror
/// (`records/`, `index.md`) and `compiled/` to be committed by a `git add .`: every record's
/// words, retired ones included, published with the code, and a merge conflict on every
/// numbered file two people wrote.
const GITIGNORE_LINES: [&str; 1] = [".muninn/"];

#[derive(Debug, Default, Serialize, Deserialize)]
struct InitState {
    set_auto_memory_false: bool,
    #[serde(default)]
    allow_rules_added: Vec<String>,
    boot_block_files: Vec<String>,
    gitignore_lines_added: Vec<String>,
    /// What `autoMemoryEnabled` held before `init` set it, so `--undo` restores that
    /// rather than assuming the key was absent.
    #[serde(default)]
    auto_memory_was: Option<bool>,
    codex_hooks_written: bool,
    /// The project had no `.codex/hooks.json` before `init` wrote one: `clean` may remove the
    /// file, where otherwise it only takes Muninn's handlers out of it.
    #[serde(default)]
    codex_hooks_file_created: bool,
}

pub struct InitOpts {
    pub keep_native: bool,
    pub refresh: bool,
    /// Write the Codex hooks whether or not Codex is found on this machine, and fail where
    /// they cannot be written. Without it they are written where Codex is found, and a
    /// reason not to is a line of output.
    pub codex: bool,
    /// Write the long boot block into CLAUDE.md / AGENTS.md (opt-in; the default
    /// injects the compact summary from the SessionStart hook and touches no file).
    pub boot_file: bool,
}

pub struct BudgetReport {
    pub hook_chars: usize,
    pub hook_tokens: usize,
    pub chars: usize,
    pub est_tokens: usize,
    #[allow(dead_code)]
    pub exact_tokens: Option<usize>,
    pub ok: bool,
}

pub fn check_budget() -> BudgetReport {
    let chars = BOOT_BLOCK.chars().count();
    let est_tokens = tokens::estimate(BOOT_BLOCK);
    let exact_tokens: Option<usize> = exact_count(BOOT_BLOCK);
    let tok = exact_tokens.unwrap_or(est_tokens);
    let hook_chars = BOOT_HOOK.chars().count();
    let hook_tokens = exact_count(BOOT_HOOK).unwrap_or(tokens::estimate(BOOT_HOOK));
    BudgetReport {
        chars,
        est_tokens,
        exact_tokens,
        hook_chars,
        hook_tokens,
        ok: chars <= caps::BOOT_BLOCK_MAX_CHARS
            && tok <= caps::BOOT_BLOCK_MAX_TOKENS
            && hook_chars <= caps::BOOT_HOOK_MAX_CHARS
            && hook_tokens <= caps::BOOT_HOOK_MAX_TOKENS,
    }
}

#[cfg(feature = "exact-tokens")]
fn exact_count(s: &str) -> Option<usize> {
    Some(tokens::count_cl100k(s))
}
#[cfg(not(feature = "exact-tokens"))]
fn exact_count(_s: &str) -> Option<usize> {
    None
}

pub fn set_config(dir: &Path, key: &str, value: serde_json::Value) -> Result<()> {
    let p = dir.join("config.json");
    let mut v: serde_json::Value = std::fs::read_to_string(&p)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| serde_json::json!({}));
    v[key] = value;
    std::fs::create_dir_all(dir)?;
    std::fs::write(&p, serde_json::to_string_pretty(&v)? + "\n")?;
    Ok(())
}

fn state_path(paths: &ProjectPaths) -> std::path::PathBuf {
    paths.muninn_dir.join("init.json")
}

fn load_state(paths: &ProjectPaths) -> InitState {
    std::fs::read_to_string(state_path(paths))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_state(paths: &ProjectPaths, st: &InitState) -> Result<()> {
    std::fs::write(state_path(paths), serde_json::to_string_pretty(st)?)?;
    Ok(())
}

/// Insert or replace the boot block. Only text between the markers is ever touched.
pub fn upsert_block(existing: &str, block: &str) -> String {
    let block = block.trim_end();
    if let (Some(b), Some(e)) = (existing.find(BEGIN), existing.find(END)) {
        if b < e {
            let end = e + END.len();
            let mut s = String::with_capacity(existing.len() + block.len());
            s.push_str(&existing[..b]);
            s.push_str(block);
            s.push_str(&existing[end..]);
            return s;
        }
    }
    let mut s = existing.to_string();
    if !s.is_empty() && !s.ends_with('\n') {
        s.push('\n');
    }
    if !s.is_empty() {
        s.push('\n');
    }
    s.push_str(block);
    s.push('\n');
    s
}

pub fn remove_block(existing: &str) -> String {
    if let (Some(b), Some(e)) = (existing.find(BEGIN), existing.find(END)) {
        if b < e {
            let mut end = e + END.len();
            if existing[end..].starts_with('\n') {
                end += 1;
            }
            let mut start = b;
            // drop the blank line we added before the block
            if existing[..b].ends_with("\n\n") {
                start -= 1;
            }
            let mut s = existing[..start].to_string();
            s.push_str(&existing[end..]);
            return s;
        }
    }
    existing.to_string()
}

/// The two commands the boot block asks the agent to run must not stop it at a
/// permission prompt. Narrow patterns; `muninn scan-config` accepts them.
// `show` is named by the boot summary — the catalogue tells the agent to pull an entry with
// it — so an install that does not allow it sends the agent into a permission prompt for the
// one command the memory asked it to run.
const ALLOW_RULES: [&str; 3] = [
    "Bash(muninn why:*)",
    "Bash(muninn status:*)",
    "Bash(muninn show:*)",
];

fn set_allow_rules(root: &Path, add: bool) -> Result<Vec<String>> {
    let dir = root.join(".claude");
    let file = dir.join("settings.json");
    let mut v: serde_json::Value = match std::fs::read_to_string(&file) {
        Ok(s) if !s.trim().is_empty() => {
            serde_json::from_str(&s).context("parsing .claude/settings.json")?
        }
        _ => serde_json::json!({}),
    };
    let perms = v
        .as_object_mut()
        .ok_or_else(|| anyhow::anyhow!(".claude/settings.json is not a JSON object"))?
        .entry("permissions")
        .or_insert_with(|| serde_json::json!({}));
    let allow = perms
        .as_object_mut()
        .ok_or_else(|| anyhow::anyhow!("permissions is not an object"))?
        .entry("allow")
        .or_insert_with(|| serde_json::json!([]));
    let arr = allow
        .as_array_mut()
        .ok_or_else(|| anyhow::anyhow!("permissions.allow is not an array"))?;
    let mut changed = Vec::new();
    for r in ALLOW_RULES {
        let present = arr.iter().any(|x| x.as_str() == Some(r));
        if add && !present {
            arr.push(serde_json::Value::String(r.into()));
            changed.push(r.to_string());
        } else if !add && present {
            arr.retain(|x| x.as_str() != Some(r));
            changed.push(r.to_string());
        }
    }
    if !changed.is_empty() {
        std::fs::create_dir_all(&dir)?;
        std::fs::write(&file, serde_json::to_string_pretty(&v)? + "\n")?;
    }
    Ok(changed)
}

/// Set, or with `None` remove, `autoMemoryEnabled` in `.claude/settings.json`.
///
/// Returns what the key held before, and whether the file was written — which it is
/// only when the value actually changes. `init` is run again on every upgrade, and
/// this file belongs to the user: rewriting it to the value it already holds costs
/// them a reformatted file and a "touched" line for work that did not happen.
fn set_auto_memory(root: &Path, value: Option<bool>) -> Result<(Option<bool>, bool)> {
    let dir = root.join(".claude");
    let file = dir.join("settings.json");
    let mut v: serde_json::Value = match std::fs::read_to_string(&file) {
        Ok(s) if !s.trim().is_empty() => {
            serde_json::from_str(&s).context("parsing .claude/settings.json")?
        }
        _ => serde_json::json!({}),
    };
    let Some(obj) = v.as_object_mut() else {
        bail!(".claude/settings.json is not a JSON object")
    };
    let before = obj.get("autoMemoryEnabled").and_then(|x| x.as_bool());
    let unchanged = match value {
        Some(b) => before == Some(b),
        None => !obj.contains_key("autoMemoryEnabled"),
    };
    if unchanged {
        return Ok((before, false));
    }
    match value {
        Some(b) => {
            obj.insert("autoMemoryEnabled".into(), serde_json::Value::Bool(b));
        }
        None => {
            obj.remove("autoMemoryEnabled");
        }
    }
    std::fs::create_dir_all(&dir)?;
    std::fs::write(&file, serde_json::to_string_pretty(&v)? + "\n")?;
    Ok((before, true))
}

/// Whether the file already ignores the whole store. Every line this tool would add
/// lives under `.muninn/`, so a rule on the directory makes all four dead text — and
/// this repository ignores `/.muninn/` on purpose, so appending them put back, on
/// every `init`, a list a commit had deliberately replaced with one line.
fn covers_store(existing: &str) -> bool {
    existing
        .lines()
        .any(|l| matches!(l.trim(), ".muninn" | ".muninn/" | "/.muninn" | "/.muninn/"))
}

fn ensure_gitignore(root: &Path) -> Result<Vec<String>> {
    let file = root.join(".gitignore");
    let existing = std::fs::read_to_string(&file).unwrap_or_default();
    if covers_store(&existing) {
        return Ok(Vec::new());
    }
    let mut added = Vec::new();
    let mut out = existing.clone();
    for line in GITIGNORE_LINES {
        if !existing.lines().any(|l| l.trim() == line) {
            if !out.is_empty() && !out.ends_with('\n') {
                out.push('\n');
            }
            out.push_str(line);
            out.push('\n');
            added.push(line.to_string());
        }
    }
    if !added.is_empty() {
        std::fs::write(&file, out)?;
    }
    Ok(added)
}

/// Quote the binary path for a Codex hook command string.
///
/// Codex hooks are shell-form by the harness's own design [X2], so this path is
/// parsed by a shell. Single quotes make every metacharacter literal. What they
/// cannot make safe is a single quote itself, and a control character would split
/// or truncate the command line — those are refused rather than escaped, because a
/// path is not worth a second escaping layer at a trust boundary.
fn shell_quote_binary(binary: &Path) -> Result<String> {
    let s = binary.to_str().with_context(|| {
        format!(
            "the muninn binary path is not valid UTF-8: {}",
            binary.display()
        )
    })?;
    if let Some(bad) = s.chars().find(|c| *c == '\'' || c.is_control()) {
        bail!(
            "refusing to write .codex/hooks.json: the muninn binary path contains {bad:?}, \
             which cannot be quoted safely for a shell-form hook ({s}). Install the binary \
             somewhere without it (plugin/scripts/install.sh) and re-run `muninn init --codex`."
        );
    }
    Ok(format!("'{s}'"))
}

/// The binary as `commandWindows` names it, in a spelling both Windows shells run.
///
/// Codex hands a hook's command line to the session's shell, and to `cmd.exe /C` only when
/// the session has none. On Windows the session's shell is PowerShell (codex-cli 0.166.0),
/// where a double-quoted path followed by arguments is a string and an error, not a command:
/// the hooks this wrote before, `"C:\…\muninn.exe" hook Stop`, ran under cmd.exe and did
/// nothing in a real session. Run through both shells with a hook's stdin: a bare path runs in
/// both and breaks at a space; `cmd /c "<path>"` runs in both with one.
///
/// So a path made of letters, digits and `\ / : . _ - ~` is written bare, and any other goes
/// through `cmd /c`. What that cannot hold is refused: a double quote, `%` and `$`, which
/// expand inside double quotes in one shell or the other, a backtick, and `& < > ( ) @ ^ |`,
/// any of which makes cmd.exe drop the quotes around the program.
fn windows_program(binary: &Path) -> Result<String> {
    let s = binary.to_str().with_context(|| {
        format!(
            "the muninn binary path is not valid UTF-8: {}",
            binary.display()
        )
    })?;
    let bare = |c: char| c.is_alphanumeric() || r"\/:._-~".contains(c);
    if s.chars().all(bare) {
        return Ok(s.to_string());
    }
    if let Some(bad) = s
        .chars()
        .find(|c| "\"%$`&<>()@^|".contains(*c) || c.is_control())
    {
        bail!(
            "refusing to write .codex/hooks.json: the muninn binary path contains {bad:?}, \
             which neither cmd.exe nor PowerShell can be handed safely ({s}). Install the \
             binary somewhere without it and re-run `muninn init --codex`."
        );
    }
    Ok(format!("cmd /c \"{s}\""))
}

pub fn codex_hooks_json(binary: &Path) -> Result<serde_json::Value> {
    let bin = shell_quote_binary(binary)?;
    // Codex runs `command` through the user's shell on macOS and Linux and `commandWindows`,
    // when there is one, through PowerShell or cmd.exe on Windows, where the single quotes
    // above mean nothing.
    let win = if cfg!(windows) {
        Some(format!("{} {{args}}", windows_program(binary)?))
    } else {
        None
    };
    Ok(codex_hooks(&bin, win.as_deref()))
}

/// How the Codex plugin's file names its binary on Windows, `{args}` standing for the hook's
/// own words. The plugin's root reaches the command as an environment variable whose value
/// nobody knows when the file is written, so it cannot be spelt bare as `init` spells a path
/// with nothing to quote; and `cmd /c "%PLUGIN_ROOT%\…" hook X`, which both shells run for a
/// path written out, loses its quotes in PowerShell when the text between them holds no
/// space, and then breaks on a root that does. After `--%` PowerShell passes the rest as it
/// stands, and cmd.exe takes the outer quotes off: run through both shells with the root in a
/// directory with a space and in one without, this is the spelling of seven tried that runs
/// in all four (`scripts/ci-windows-hooks.py` runs it in both shells on every push).
#[cfg(test)]
const CODEX_PLUGIN_WINDOWS: &str = r#"cmd --% /c ""%PLUGIN_ROOT%\bin\muninn.exe" {args}""#;

/// The Codex hooks, given the binary already spelt for sh and, optionally, the Windows
/// command with `{args}` where the hook's own words go.
fn codex_hooks(bin: &str, win: Option<&str>) -> serde_json::Value {
    // The per-turn hooks get 2 seconds and the per-session ones 5, the same split the Claude
    // plugin ships and the same the committed `codex/hooks.json` template describes. This
    // generator gave every synchronous hook 5, so a `muninn init --codex` install let a
    // prompt hook block the user for five seconds where the plugin lets it block for two —
    // and the contracts say these run in under a millisecond.
    let with_win = |mut h: serde_json::Value, ev: &str| {
        if let Some(w) = win {
            h["commandWindows"] = w.replace("{args}", &format!("hook {ev}")).into();
        }
        h
    };
    let cmd = |ev: &str, timeout: u32| {
        with_win(
            serde_json::json!({ "type": "command", "command": format!("{bin} hook {ev}"), "timeout": timeout }),
            ev,
        )
    };
    let cmd_async = |ev: &str| {
        with_win(
            serde_json::json!({ "type": "command", "command": format!("{bin} hook {ev}"), "timeout": 30, "async": true }),
            ev,
        )
    };
    serde_json::json!({
        "description": "Muninn memory engine hooks (Codex). Same binary as the Claude Code plugin.",
        "hooks": {
            "SessionStart":     [{ "matcher": "startup|resume|compact", "hooks": [cmd("SessionStart", 5)] }],
            "UserPromptSubmit": [{ "hooks": [cmd("UserPromptSubmit", 2)] }],
            // Codex edits files through `apply_patch`; the hook reshapes it into Edit/Write
            "PreToolUse":       [{ "matcher": "^(Bash|Edit|Write|MultiEdit|Read|apply_patch)$", "hooks": [cmd("PreToolUse", 2)] }],
            "PreCompact":       [{ "hooks": [cmd("PreCompact", 5)] }],
            "PostCompact":      [{ "hooks": [cmd("PostCompact", 5)] }],
            "Stop":             [{ "hooks": [cmd_async("Stop")] }],
            "SessionEnd":       [{ "hooks": [cmd("SessionEnd", 1)] }]
        }
    })
}

/// How to get the hooks when this binary is a plugin's.
const CODEX_PLUGIN_HINT: &str = "The Codex plugin installs these hooks: `codex plugin \
     marketplace add illien-dev/muninn`, then `codex plugin add muninn@muninn`.";

/// A plugin's binary lives in a directory named after its version, which the next update
/// replaces: hooks pinned to it stop at the first upgrade, and the Codex plugin already runs
/// the same hooks, so the project file would fire every one twice.
fn belongs_to_a_plugin(bin: &Path) -> bool {
    bin.parent().and_then(Path::parent).is_some_and(|root| {
        root.join(".codex-plugin").is_dir() || root.join(".claude-plugin").is_dir()
    })
}

/// Put Muninn's hooks in the project's `.codex/hooks.json`, beside any the user has there.
/// Returns whether the file was written; an error when it is not a hooks file.
fn install_codex_hooks(paths: &ProjectPaths, bin: &Path, st: &mut InitState) -> Result<bool> {
    let file = crate::codex_install::file(&paths.root);
    // Only a file that is not there is no file. One that cannot be read as text (UTF-16, as
    // PowerShell 5.1 writes a redirected file; no permission; a directory of that name) is the
    // user's, and taking it for absent wrote Muninn's file over it and let `clean` delete it.
    let existing = match std::fs::read_to_string(&file) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => bail!(".codex/hooks.json is left as it is: it cannot be read ({e})"),
    };
    let next = crate::codex_install::merged(existing.as_deref(), &codex_hooks_json(bin)?)
        .map_err(|e| anyhow::anyhow!(".codex/hooks.json is left as it is: {e}"))?;
    st.codex_hooks_written = true;
    let Some(next) = next else {
        return Ok(false);
    };
    if existing.is_none() {
        st.codex_hooks_file_created = true;
    }
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&file, next)?;
    Ok(true)
}

pub fn run(paths: &ProjectPaths, opts: InitOpts, json: bool) -> Result<()> {
    let bin = std::env::current_exe().context("locating muninn binary")?;
    let plugin_binary = belongs_to_a_plugin(&bin);
    if opts.codex && plugin_binary {
        bail!(
            "--codex is for a binary installed with install.sh; this one belongs to the plugin \
             ({}). {CODEX_PLUGIN_HINT}",
            bin.display()
        );
    }
    let mut touched: Vec<String> = Vec::new();
    // what was found and not done, each with its reason
    let mut notes: Vec<String> = Vec::new();
    let mut st = load_state(paths);
    for d in paths.all_dirs() {
        std::fs::create_dir_all(&d).with_context(|| format!("creating {}", d.display()))?;
    }
    let db = Db::open(&paths.db_path(), Mode::ReadWrite).context("creating database")?;
    db.meta_set("initialised_at", &muninn_core::db::now_ms().to_string())?;
    db.meta_set("muninn_version", muninn_core::VERSION)?;
    touched.push(paths.db_path().display().to_string());

    let added = ensure_gitignore(&paths.root)?;
    if !added.is_empty() {
        st.gitignore_lines_added.extend(added.iter().cloned());
        touched.push(".gitignore".into());
    }

    if !opts.keep_native {
        let (before, wrote) = set_auto_memory(&paths.root, Some(false))?;
        if wrote {
            st.set_auto_memory_false = true;
            st.auto_memory_was = before;
            touched.push(".claude/settings.json (autoMemoryEnabled=false)".into());
        }
    }
    let added_rules = set_allow_rules(&paths.root, true)?;
    if !added_rules.is_empty() {
        st.allow_rules_added = added_rules;
        touched.push(
            ".claude/settings.json (permissions.allow: muninn why, muninn status, muninn show)"
                .into(),
        );
    }

    // default: no file is touched; the SessionStart hook injects the compact summary.
    // `--boot-file` writes the long block and records `boot = "file"` so the hook
    // does not inject it twice.
    if opts.boot_file {
        set_config(
            &paths.muninn_dir,
            "boot",
            serde_json::Value::String("file".into()),
        )?;
        let budget = check_budget();
        if !budget.ok {
            bail!(
                "boot block over budget: {} chars / ~{} tokens (max {} / {})",
                budget.chars,
                budget.est_tokens,
                caps::BOOT_BLOCK_MAX_CHARS,
                caps::BOOT_BLOCK_MAX_TOKENS
            );
        }
        for name in ["CLAUDE.md", "AGENTS.md"] {
            let file = paths.root.join(name);
            let existing = std::fs::read_to_string(&file).unwrap_or_default();
            let has = existing.contains(BEGIN);
            if has && !opts.refresh {
                continue;
            }
            let next = upsert_block(&existing, BOOT_BLOCK);
            if next != existing {
                std::fs::write(&file, next)?;
                touched.push(format!(
                    "{name} (boot block{})",
                    if has { " refreshed" } else { "" }
                ));
            }
            if !st.boot_block_files.iter().any(|f| f == name) {
                st.boot_block_files.push(name.to_string());
            }
        }
    }

    // Codex: its hooks go in the project where Codex is found on this machine or in this
    // project, without being asked. Found by looking at the file system, never by running it.
    if opts.codex || crate::codex_install::present(&paths.root) {
        // the Codex plugin, when it is installed, already runs these hooks in every project:
        // a second set in the project file would run each of them twice
        let plugin = crate::codex_install::plugin_install().filter(|_| !opts.codex);
        if let Some(plugin) = plugin {
            notes.push(format!(
                "Codex found; .codex/hooks.json not written, the Codex plugin installed at {} \
                 runs these hooks (`muninn init --codex` writes the file all the same).",
                plugin.display()
            ));
        } else if plugin_binary {
            notes.push(format!(
                "Codex found; .codex/hooks.json not written, this binary belongs to the plugin. \
                 {CODEX_PLUGIN_HINT}"
            ));
        } else {
            match install_codex_hooks(paths, &bin, &mut st) {
                Ok(true) => touched.push(
                    ".codex/hooks.json (Muninn's hooks; Codex runs them once this project is \
                     trusted and you have reviewed them with /hooks. The file names this \
                     machine's muninn binary by its full path: do not commit it, or run \
                     `muninn init` again on each machine)"
                        .into(),
                ),
                Ok(false) => {}
                Err(e) if opts.codex => {
                    save_state(paths, &st)?;
                    return Err(e);
                }
                Err(e) => notes.push(format!("Codex found; {e:#}")),
            }
        }
    }

    save_state(paths, &st)?;
    if json {
        output::json(
            &serde_json::json!({ "root": paths.root, "touched": touched, "notes": notes }),
        );
    } else {
        output::out(&format!("muninn initialised in {}", paths.root.display()));
        for t in &touched {
            output::out(&format!("  touched {t}"));
        }
        for n in &notes {
            output::out(&format!("  {n}"));
        }
        if opts.keep_native {
            output::out("  native memory left enabled (--keep-native)");
        }
    }
    Ok(())
}

/// Undo everything `init` recorded. Never touches content outside our markers.
pub fn clean(paths: &ProjectPaths, yes: bool, json: bool) -> Result<()> {
    if !paths.muninn_dir.exists() {
        bail!(
            "nothing to clean: {} does not exist",
            paths.muninn_dir.display()
        );
    }
    if !yes {
        output::out(&format!(
            "This removes {} and undoes what `muninn init` changed. Re-run with --yes to confirm.",
            paths.muninn_dir.display()
        ));
        return Ok(());
    }
    let st = load_state(paths);
    let mut undone = Vec::new();
    for name in &st.boot_block_files {
        let file = paths.root.join(name);
        if let Ok(existing) = std::fs::read_to_string(&file) {
            let next = remove_block(&existing);
            if next != existing {
                if next.trim().is_empty() {
                    std::fs::remove_file(&file)?;
                } else {
                    std::fs::write(&file, next)?;
                }
                undone.push(format!("{name} (boot block removed)"));
            }
        }
    }
    if st.set_auto_memory_false {
        // restore what was there, which is not always "absent": a project that had
        // native memory on explicitly gets its own value back, not a deleted key.
        set_auto_memory(&paths.root, st.auto_memory_was)?;
        undone.push(".claude/settings.json (autoMemoryEnabled restored)".into());
    }
    if !st.allow_rules_added.is_empty() {
        let _ = set_allow_rules(&paths.root, false)?;
        undone.push(".claude/settings.json (permissions.allow rules removed)".into());
    }
    if !st.gitignore_lines_added.is_empty() {
        let file = paths.root.join(".gitignore");
        if let Ok(existing) = std::fs::read_to_string(&file) {
            let next: String = existing
                .lines()
                .filter(|l| !st.gitignore_lines_added.iter().any(|a| a == l.trim()))
                .map(|l| format!("{l}\n"))
                .collect();
            // only the lines this tool added: a project's own `.gitignore` is not ours to
            // delete, and the line printed said "removed .gitignore" when it was not
            if next.trim().is_empty() {
                std::fs::remove_file(&file)?;
                undone.push(".gitignore".into());
            } else {
                std::fs::write(&file, next)?;
                undone.push(".gitignore (its own lines only)".into());
            }
        }
    }
    if st.codex_hooks_written {
        // Muninn's handlers only. The file goes when `init` made it and nothing of the
        // user's is in it; one that is not a hooks file any more is left as it stands.
        let file = crate::codex_install::file(&paths.root);
        let ours = codex_hooks("", None);
        let was = std::fs::read_to_string(&file).unwrap_or_default();
        match crate::codex_install::without_ours(&was, &ours["description"]) {
            Ok((_, true)) if st.codex_hooks_file_created => {
                std::fs::remove_file(&file)?;
                undone.push(".codex/hooks.json".into());
            }
            Ok((text, _)) if text != was => {
                std::fs::write(&file, text)?;
                undone.push(".codex/hooks.json (Muninn's hooks only)".into());
            }
            _ => {}
        }
    }
    std::fs::remove_dir_all(&paths.muninn_dir)?;
    undone.push(paths.muninn_dir.display().to_string());
    if json {
        output::json(&serde_json::json!({ "undone": undone }));
    } else {
        for u in &undone {
            output::out(&format!("  removed {u}"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `init` runs on every install and must be idempotent against a `.gitignore`
    /// that is broader than its own list, not only against one that repeats it.
    /// The generator and the committed `codex/hooks.json` template are two descriptions of
    /// one install, and they disagreed on three timeouts: every synchronous hook got 5
    /// seconds here where the plugin and the template give the per-turn ones 2.
    #[test]
    fn the_codex_hooks_match_the_template_that_documents_them() {
        let generated = codex_hooks_json(std::path::Path::new("/usr/local/bin/muninn")).unwrap();
        let template: serde_json::Value =
            serde_json::from_str(include_str!("../../../codex/hooks.json")).unwrap();
        let (g, t) = (&generated["hooks"], &template["hooks"]);
        let names: Vec<&String> = t.as_object().unwrap().keys().collect();
        assert!(!names.is_empty());
        for k in names {
            let (a, b) = (&g[k][0], &t[k][0]);
            assert_eq!(a["matcher"], b["matcher"], "{k}: matcher");
            assert_eq!(
                a["hooks"][0]["timeout"], b["hooks"][0]["timeout"],
                "{k}: timeout"
            );
            assert_eq!(
                a["hooks"][0]["command"], b["hooks"][0]["command"],
                "{k}: command"
            );
        }
    }

    /// The Codex plugin ships its own hooks file, which Codex reads instead of the Claude
    /// Code one. It must run the same events, matchers and timeouts as `init --codex`, with
    /// the binary under `${PLUGIN_ROOT}` (Codex substitutes it before the shell runs) and
    /// SessionStart through the script that downloads the binary on first use.
    #[test]
    fn the_codex_plugin_hooks_match_the_generator() {
        let mut generated = codex_hooks("'${PLUGIN_ROOT}/bin/muninn'", Some(CODEX_PLUGIN_WINDOWS));
        // Windows has no sh for the script, so PowerShell downloads the binary and cmd.exe
        // then runs it with the hook's stdin untouched; a failed download still exits 0.
        // The download script starts only when the binary is not there yet: starting it on
        // every session cost 145.9 ms against 16.4 ms without it (p50, 12 runs each, the line
        // run by cmd.exe as it then stood). Inside `cmd --% /c`, with the binary there, the
        // line reads 32.0 ms under cmd.exe, where the line before it read 19.8, and 130.0 ms
        // under PowerShell, where the line before it ran nothing and PowerShell alone takes
        // 105.3 to start and exit (p50, 12 runs each; the binary alone 8.1).
        generated["hooks"]["SessionStart"][0]["hooks"][0] = serde_json::json!({
            "type": "command", "command": "'${PLUGIN_ROOT}/scripts/session-start'",
            "commandWindows": r#"cmd --% /c "(if not exist "%PLUGIN_ROOT%\bin\muninn.exe" powershell -NoProfile -ExecutionPolicy Bypass -File "%PLUGIN_ROOT%\scripts\session-start.ps1" <NUL) && "%PLUGIN_ROOT%\bin\muninn.exe" hook SessionStart || exit /b 0""#,
            "timeout": 120
        });
        let shipped: serde_json::Value =
            serde_json::from_str(include_str!("../../../plugin/hooks/codex.json")).unwrap();
        assert_eq!(generated["hooks"], shipped["hooks"]);
        let manifest: serde_json::Value =
            serde_json::from_str(include_str!("../../../plugin/.codex-plugin/plugin.json"))
                .unwrap();
        assert_eq!(manifest["hooks"], "./hooks/codex.json");
    }

    /// Three files say which hooks Codex runs: the template that documents them
    /// (`codex/hooks.json`), the plugin's (`plugin/hooks/codex.json`) and what `init` writes.
    /// They agree on every event, matcher, timeout and background mark, and on the words the
    /// binary is given. They differ in how the binary is named, by these rules and no other:
    /// outside Windows `init` and the template single-quote a path and the plugin
    /// single-quotes `${PLUGIN_ROOT}/bin/muninn`; on Windows `init` writes the path bare or,
    /// when it needs quoting, inside `cmd /c "…"`, and the plugin writes
    /// [`CODEX_PLUGIN_WINDOWS`]; and the plugin's SessionStart goes through the script that
    /// downloads the binary, on Windows the same download-then-run line inside `cmd --% /c`.
    #[test]
    fn the_three_codex_hook_sources_agree_and_differ_only_in_how_the_binary_is_named() {
        let read = |s: &str| serde_json::from_str::<serde_json::Value>(s).unwrap();
        let template = read(include_str!("../../../codex/hooks.json"));
        let plugin = read(include_str!("../../../plugin/hooks/codex.json"));
        let bare = r"C:\Users\ab\.local\bin\muninn.exe";
        let spaced = r"C:\Users\A B\.local\bin\muninn.exe";
        let written = |path: &str| {
            let win = format!("{} {{args}}", windows_program(Path::new(path)).unwrap());
            codex_hooks("'/usr/local/bin/muninn'", Some(&win))
        };
        let events: Vec<String> = template["hooks"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect();
        assert_eq!(events.len(), 7);
        for source in [&plugin, &written(bare)] {
            let theirs: Vec<String> = source["hooks"]
                .as_object()
                .unwrap()
                .keys()
                .cloned()
                .collect();
            assert_eq!(theirs, events);
        }
        for ev in &events {
            let words = format!("hook {ev}");
            let (t, p) = (&template["hooks"][ev][0], &plugin["hooks"][ev][0]);
            let (i, s) = (
                &written(bare)["hooks"][ev][0],
                &written(spaced)["hooks"][ev][0],
            );
            for other in [p, i] {
                assert_eq!(other["matcher"], t["matcher"], "{ev}: matcher");
                assert_eq!(
                    other["hooks"][0]["async"], t["hooks"][0]["async"],
                    "{ev}: async"
                );
            }
            let (t, p, i, s) = (
                &t["hooks"][0],
                &p["hooks"][0],
                &i["hooks"][0],
                &s["hooks"][0],
            );
            assert_eq!(i["timeout"], t["timeout"], "{ev}: timeout");
            assert_eq!(
                i["command"], t["command"],
                "{ev}: the template is what init writes"
            );
            assert_eq!(i["command"], format!("'/usr/local/bin/muninn' {words}"));
            assert_eq!(i["commandWindows"], format!("{bare} {words}"));
            assert_eq!(s["commandWindows"], format!("cmd /c \"{spaced}\" {words}"));
            let plugin_line = CODEX_PLUGIN_WINDOWS.replace("{args}", &words);
            if ev == "SessionStart" {
                // the one event that may have to fetch the binary first, with time to do it
                assert_eq!(p["timeout"], 120);
                assert_eq!(p["command"], "'${PLUGIN_ROOT}/scripts/session-start'");
                let line = p["commandWindows"].as_str().unwrap();
                assert!(line.starts_with("cmd --% /c \"(if not exist "), "{line}");
                assert!(
                    line.ends_with(
                        r#"&& "%PLUGIN_ROOT%\bin\muninn.exe" hook SessionStart || exit /b 0""#
                    ),
                    "{line}"
                );
            } else {
                assert_eq!(p["timeout"], t["timeout"], "{ev}: timeout");
                assert_eq!(
                    p["command"],
                    format!("'${{PLUGIN_ROOT}}/bin/muninn' {words}")
                );
                assert_eq!(p["commandWindows"], plugin_line);
            }
        }
    }

    /// A marketplace install reads the version from the manifests in the repository, and the
    /// plugin downloads the release binary tagged with that version. A manifest that names a
    /// different version than the binary it is built with downloads another release, or none.
    #[test]
    fn every_manifest_carries_the_binary_version() {
        let v = muninn_core::VERSION;
        let read = |s: &str| serde_json::from_str::<serde_json::Value>(s).unwrap();
        let claude = read(include_str!("../../../plugin/.claude-plugin/plugin.json"));
        let codex = read(include_str!("../../../plugin/.codex-plugin/plugin.json"));
        let market = read(include_str!("../../../.claude-plugin/marketplace.json"));
        assert_eq!(claude["version"], v, "plugin/.claude-plugin/plugin.json");
        assert_eq!(codex["version"], v, "plugin/.codex-plugin/plugin.json");
        assert_eq!(market["metadata"]["version"], v, "marketplace metadata");
        for p in market["plugins"].as_array().unwrap() {
            assert_eq!(p["version"], v, "marketplace entry {}", p["name"]);
        }
    }

    #[test]
    fn gitignore_untouched_when_the_store_is_already_ignored() {
        let tmp = tempfile::tempdir().unwrap();
        for rule in ["/.muninn/", ".muninn/", ".muninn", "/.muninn"] {
            let before = format!("/target\n{rule}\n");
            std::fs::write(tmp.path().join(".gitignore"), &before).unwrap();
            assert!(ensure_gitignore(tmp.path()).unwrap().is_empty(), "{rule}");
            let after = std::fs::read_to_string(tmp.path().join(".gitignore")).unwrap();
            assert_eq!(after, before, "{rule}");
        }
        // a file that does not cover the store gets the one line, once
        std::fs::write(tmp.path().join(".gitignore"), "/target\n").unwrap();
        assert_eq!(
            ensure_gitignore(tmp.path()).unwrap(),
            vec![".muninn/".to_string()]
        );
        assert!(ensure_gitignore(tmp.path()).unwrap().is_empty());
    }

    /// A project set up by an earlier version holds the four narrow lines, which leave the
    /// Markdown mirror committable. Running `init` again (every upgrade does) must close that.
    #[test]
    fn an_upgrade_ignores_the_whole_store_where_the_old_lines_did_not() {
        let tmp = tempfile::tempdir().unwrap();
        let old = ".muninn/muninn.db*\n.muninn/log/\n.muninn/compact/\n.muninn/init.json\n";
        std::fs::write(tmp.path().join(".gitignore"), old).unwrap();
        assert_eq!(
            ensure_gitignore(tmp.path()).unwrap(),
            vec![".muninn/".to_string()]
        );
        let after = std::fs::read_to_string(tmp.path().join(".gitignore")).unwrap();
        assert!(covers_store(&after), "{after}");
        assert!(
            after.starts_with(old),
            "the project's existing lines are kept: {after}"
        );
    }

    /// `init` is run again on every upgrade. It may not rewrite a file it is not
    /// changing, and `--undo` may not delete a value the project set itself.
    #[test]
    fn auto_memory_is_written_once_and_restored_to_what_was_there() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join(".claude/settings.json");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "{\n  \"autoMemoryEnabled\": true\n}\n").unwrap();

        let (before, wrote) = set_auto_memory(tmp.path(), Some(false)).unwrap();
        assert_eq!((before, wrote), (Some(true), true));
        let (before, wrote) = set_auto_memory(tmp.path(), Some(false)).unwrap();
        assert_eq!(
            (before, wrote),
            (Some(false), false),
            "second run must not write"
        );

        set_auto_memory(tmp.path(), before).unwrap();
        let v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(v["autoMemoryEnabled"], serde_json::json!(false));

        // a project that never had the key gets it removed, not set back to false
        std::fs::write(&file, "{}\n").unwrap();
        let (was, wrote) = set_auto_memory(tmp.path(), Some(false)).unwrap();
        assert_eq!((was, wrote), (None, true));
        set_auto_memory(tmp.path(), was).unwrap();
        let v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert!(v.get("autoMemoryEnabled").is_none());
        assert!(!set_auto_memory(tmp.path(), None).unwrap().1);
    }

    #[test]
    fn block_roundtrip_preserves_foreign_content() {
        let before = "# My project\n\nRules here.\n";
        let with = upsert_block(before, BOOT_BLOCK);
        assert!(with.starts_with(before));
        assert!(with.contains(BEGIN) && with.contains(END));
        let again = upsert_block(&with, "<!-- muninn:begin -->\nnew\n<!-- muninn:end -->");
        assert_eq!(again.matches(BEGIN).count(), 1);
        assert!(again.contains("\nnew\n"));
        assert_eq!(remove_block(&again), before);
    }

    /// The repository's own CLAUDE.md keeps its rule: under 1 000 cl100k tokens.
    #[test]
    fn claude_md_within_budget() {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../CLAUDE.md");
        let text = std::fs::read_to_string(&p).expect("CLAUDE.md at the repository root");
        let tokens = exact_count(&text).unwrap_or_else(|| tokens::estimate(&text));
        println!(
            "CLAUDE.md: {} chars, {} tokens",
            text.chars().count(),
            tokens
        );
        assert!(
            tokens <= 1_000,
            "CLAUDE.md is {tokens} tokens; the file's own rule is 1 000"
        );
    }

    #[test]
    fn boot_block_within_budget() {
        let b = check_budget();
        assert!(
            b.ok,
            "chars={} est_tokens={} exact={:?}",
            b.chars, b.est_tokens, b.exact_tokens
        );
    }

    /// Codex hooks are shell-form, so the binary path reaches a shell. A path with a
    /// space or a metacharacter is quoted, not refused; one that quoting cannot make
    /// safe is refused, and the command never carries the raw character.
    #[test]
    fn codex_hook_path_is_quoted_and_dangerous_paths_refused() {
        let quoted = codex_hooks_json(Path::new("/opt/Application Support/muninn"))
            .expect("a space is quotable");
        let cmd = quoted["hooks"]["SessionStart"][0]["hooks"][0]["command"]
            .as_str()
            .expect("a command string");
        assert_eq!(cmd, "'/opt/Application Support/muninn' hook SessionStart");

        for bad in [
            "/tmp/a;rm -rf ~/muninn",
            "/tmp/$(id)/muninn",
            "/tmp/a`id`/muninn",
            "/tmp/a|id/muninn",
        ] {
            // the command sh is given; what Windows is given has rules of its own, below
            let quoted = shell_quote_binary(Path::new(bad))
                .unwrap_or_else(|e| panic!("{bad} is quotable, not refused: {e}"));
            let cmd = codex_hooks(&quoted, None)["hooks"]["SessionStart"][0]["hooks"][0]["command"]
                .as_str()
                .expect("a command string")
                .to_string();
            assert!(
                cmd.starts_with(&format!("'{bad}' hook")),
                "{bad} must reach the shell inside quotes, got {cmd}"
            );
        }

        for bad in ["/tmp/it's/muninn", "/tmp/a\nrm -rf ~/muninn"] {
            assert!(
                codex_hooks_json(Path::new(bad)).is_err(),
                "{bad:?} cannot be quoted safely and must be refused"
            );
        }
    }

    /// On Windows Codex hands `commandWindows` to the session's shell, PowerShell unless the
    /// session has none, and then to cmd.exe. A path with nothing to quote is written bare,
    /// which both run; one with a space goes through `cmd /c "…"`, which both run too; and
    /// what neither spelling can hold is refused. A double-quoted path alone, which this
    /// wrote before, runs under cmd.exe and does nothing under PowerShell.
    #[test]
    fn codex_windows_command_is_one_both_shells_run() {
        let plain = windows_program(Path::new(r"C:\Users\ab\.local\bin\muninn.exe")).unwrap();
        assert_eq!(plain, r"C:\Users\ab\.local\bin\muninn.exe");
        let spaced = windows_program(Path::new(r"C:\Users\A B\.local\bin\muninn.exe")).unwrap();
        assert_eq!(spaced, r#"cmd /c "C:\Users\A B\.local\bin\muninn.exe""#);
        let h = codex_hooks("'x'", Some(&format!("{spaced} {{args}}")));
        assert_eq!(
            h["hooks"]["Stop"][0]["hooks"][0]["commandWindows"],
            r#"cmd /c "C:\Users\A B\.local\bin\muninn.exe" hook Stop"#
        );
        // a letter outside ASCII needs no quoting; a comma or a quote mark does
        assert_eq!(
            windows_program(Path::new(r"C:\Users\José\muninn.exe")).unwrap(),
            r"C:\Users\José\muninn.exe"
        );
        assert_eq!(
            windows_program(Path::new(r"C:\it's,here\muninn.exe")).unwrap(),
            r#"cmd /c "C:\it's,here\muninn.exe""#
        );
        for bad in [
            r#"C:\a"b\muninn.exe"#,
            r"C:\%PATH%\muninn.exe",
            "C:\\a\nb\\muninn.exe",
            r"C:\Program Files (x86)\muninn.exe",
            r"C:\a&b\muninn.exe",
            r"C:\a^b\muninn.exe",
            r"C:\$HOME\muninn.exe",
            r"C:\a`b\muninn.exe",
        ] {
            assert!(windows_program(Path::new(bad)).is_err(), "{bad:?}");
        }
    }
}
