<h1 align="center">GIL</h1>

<p align="center">
  <strong>Graph of Intent from a Language model</strong><br>
  Every attempt your AI agent makes becomes a node on a graph — the failure, what it learned from it,
  and the better result that came next.
</p>

<p align="center">
  <em>The self moves on. The world rolls back when needed.</em>
</p>

<p align="center">
  <sub><b>World</b>: the files your agent works on. Their version history is the <b>Artifact</b>.<br>
  <b>Self</b>: everything your agent learns, finds and thinks. The record of all of it is the <b>Journey</b>.</sub>
</p>

<div align="center">

**[Try the interactive demo](https://hyun06000.github.io/gil/)**<br>
<sub>Replay a failed poster crop, restore the original, and inspect both attempts. No installation required.</sub>

[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
[![preview](https://img.shields.io/github/v/release/hyun06000/gil-marketplace?include_prereleases&label=preview&color=C8641E)](https://github.com/hyun06000/gil-marketplace/releases)
[![Windows 11 x64 · Microsoft Store](https://img.shields.io/badge/Windows%2011%20x64-Microsoft%20Store-0078D4)](https://apps.microsoft.com/detail/9PFWKW0PPZ68)
[![MCP: Codex | Claude Desktop](https://img.shields.io/badge/MCP-Codex%20%7C%20Claude%20Desktop-2563C9)](#install)
[![Glama: MCP server listing](https://img.shields.io/badge/Glama-MCP%20server-0E1618)](https://glama.ai/mcp/servers/hyun06000/gil)

[WHY GIL?](docs/WHY-GIL.md) · [Install](#install) · [See it in action](#see-it-in-action) · [How it works](#how-it-works) · [한⁠국⁠어](README.ko.md)

</div>

![GIL with Codex: a square poster crop cuts off the event details and fails; GIL goes back to the last step before the crop, the files are restored, and a new layout passes. Both attempts stay on the graph.](docs/assets/demo/revisit-en.gif)

<p align="center"><sub>Going back after a failed attempt — the files are restored, the lesson stays (85 s, no sound).</sub></p>

---

You work on a project with an AI agent. Someone else edits a file without telling the agent — the agent
has no way to know. The session ends, or you switch models — the next agent has no way to know what was
done before, or why.

**GIL solves both.** It does not only keep versions of your files. Before the agent changes anything,
it writes down what it is about to try, why, and how it will check the result; afterwards it records
what it saw and what it learned. That intent is versioned together with the files, and any session or
any model can read it back at any time. Because GIL knows the last recorded state of the folder, the
agent notices changes it did not make, stops, and asks you about them.

```text
The Artifact (the world) can be rolled back.
The Journey (the self) only moves forward.
```

## See it in action

![GIL with Codex: April is missing from a sales chart. Codex asks a question, proposes a plan, waits for approval, tests it, saves the charts as evidence and compares before and after.](docs/assets/demo/basic-en.gif)

<p align="center"><sub>Basic use in Codex — question, plan, approval, test, evidence (68 s, no sound).</sub></p>

An illustrative session (shortened):

> **You:** Start a GIL project in this folder. I want a monthly sales report from sales.csv.\
> **Agent:** Before anything else — who reads this report, and what decision does it support?\
> **You:** My team lead. Whether to keep the March promotion.\
> **Agent:** Here is the plan: 2 questions, each with how we will check the answer. Please approve it in the GIL Monitor.\
> *(you press Approve in the Monitor)*
>
> **Agent:** Experiment 1 — "Did the promotion raise weekly revenue?"\
> Hypothesis: compare 4 weeks before and after. Check: a chart plus the numbers in a table.\
> Result: failed — the CSV mixes two currencies, so the comparison is meaningless.\
> Going back: report.md and chart.png are restored; the failure stays on the graph.
>
> *(next day — new session, different model)*\
> **You:** Continue.\
> **Agent:** Reading the GIL record: Experiment 1 failed because of mixed currencies. Next: the same question, with currencies converted first.
>
> **Agent:** Experiment 2 — learned from Experiment 1: convert currencies first.\
> Result: revenue +12% during the promotion, and the chart is attached to this step.
>
> **Agent:** Before closing: sales.csv changed since my last record, and I did not make that change. Who edited it, and should I use the new version?\
> **You:** I added the last week of March. Use it.\
> **Agent:** Closing: here is what the report claims, the evidence for each claim, and what we did not check. Please approve the closing in the Monitor.

What you see in the **GIL Monitor**, next to the chat:

![Horizontal graph: Interview (plan approved) → Experiment 1 (failed: mixed currencies; lesson: convert first) → Experiment 2 (revenue +12%, chart.png attached) → Closing (approved)](docs/assets/monitor-sketch.svg)

## What you get

![Every version V_n holds a world version W_n (the files) and a self version S_n (what the agent learned). The world goes W0, W1, W2, then goes back to W1 and grows a new branch W2-prime, W3, leaving W2 behind. The self goes S0 to S5 and only moves forward.](docs/assets/world-self-versions.svg)

- **Intent is versioned, not just files.** Every change carries what the agent meant to do, why, and
  how it checked the result. The Journey keeps that next to the Artifact version it produced.
- **Failures turn into lessons.** A failed attempt is never deleted or overwritten. The world goes back;
  the lesson stays, and the next attempt starts from it.
- **Any session, any model, same place.** The record lives in your project folder. A new session or a
  different model reads the Journey and continues where the last one stopped.
- **Catches changes nobody told the agent about.** GIL compares the world with its last record. When
  files changed outside the agent's own steps, the agent stops and asks you who changed them and why.
- **The whole journey at a glance.** The GIL Monitor draws the graph beside your chat. Click a node to
  read its report, with the charts and screenshots it produced.
- **You approve the plan and the end.** Approval happens in the Monitor; a "yes" in the chat is not an
  approval. Each experiment states in advance how it will be checked.
- **Local, in the tools you already use.** GIL keeps project records on your computer, in `.gil/`
  or, on Windows, under `%LOCALAPPDATA%\GIL`. See the [privacy policy](PRIVACY.md) for update checks.

## Install

GIL runs as a tool server for your agent. You do not need Node, Cargo or Homebrew.

**Easiest — ask your agent.** In Codex or the Claude Code tab of Claude Desktop, say:

```text
Read https://raw.githubusercontent.com/hyun06000/gil/main/INSTALL.md and install GIL.
```

On Windows, your agent uses WinGet or asks you to finish installing **gil-companion** in the
Microsoft Store. It checks the Store signature and registers GIL with detected Codex and Claude
Desktop apps. On Mac and Linux, it verifies the download's SHA-256. Keep OS security settings on.

| Platform | Status | Manual install |
|---|---|---|
| Windows 11, x64 | [0.3.6.0 · Microsoft Store](https://apps.microsoft.com/detail/9PFWKW0PPZ68) | [Windows guide](distribution/windows/INSTALL.md) (Korean) — Codex or Claude Desktop |
| macOS, Apple Silicon | [0.2.1-preview.35](https://github.com/hyun06000/gil-marketplace/releases/tag/v0.2.1-preview.35) | [Mac guide](distribution/codex/INSTALL.md) (Korean) — Codex plugin or Claude Desktop |
| Linux, x86-64 (glibc 2.39+) | [0.2.1-preview.35](https://github.com/hyun06000/gil-marketplace/releases/tag/v0.2.1-preview.35) | [Linux guide](distribution/linux/INSTALL-preview.md) — Codex |

If you installed the Store app yourself, follow the [Windows guide](distribution/windows/INSTALL.md) to verify the package and run `gil install` and `gil doctor`.
Restart your app and open a new chat. Ask the agent to call `gil_help` to check the connection. Then open a **new, empty folder** and send this request.

```text
Start a GIL project in this folder.
```

The agent first asks what you want, and the GIL Monitor appears next to the chat.

## How it works

GIL gives your agent a tool for each step and keeps the record those tools write. The files (the world)
change in one step only; every step adds to the Journey (the self).

1. **Interview.** The agent asks what you actually want, then proposes a short plan: the major problems
   and, for each, how the answer will be observed. You approve it in the Monitor.
2. **Experiment.** One attempt at one question, in five steps:
   - *Define* — decide what to solve.
   - *Hypothesis* — say what to try and how the result will be checked, before trying it.
   - *Verify* — change the files and attach the evidence. This is the only step that changes the world.
   - *Analysis* — say what the evidence shows.
   - *Outcome* — judge success or failure.
3. **Going back.** If the outcome is a failure, the agent goes back with `gil_revisit`. The world returns
   to an earlier version and a new branch starts there; the files it replaces are first kept under
   `.gil/revisit-preserved`. The self moves on, carrying the failure, its evidence and what it taught.
4. **Closing.** The agent presents what was done, the evidence and the limits. You approve the end.

The GIL Core checks the record at every step. It refuses a step out of order, a report without evidence
and, in image-report projects, an Analysis that does not cite the charts its experiment produced.
It is guidance plus checks, not a sandbox: GIL does not block other tools from writing files.

## Status and limits

- Windows 11 x64 uses a Store-signed MSIX. Version 0.3.6 starts with an interview. Survey,
  Explore and Self described here are available in the Mac and Linux previews. Keep projects
  with the version that created them.
- Mac and Linux builds are **unsigned previews**. Intel Macs and Windows ARM64 are unsupported.
- No Apple notarization yet. macOS may block it. Do not disable its security checks to get around that.
- Start in a new, empty test folder. GIL records made with earlier previews are not converted
  automatically.
- Field testing on real projects is ongoing. Please report rough edges in
  [Issues](https://github.com/hyun06000/gil/issues).

The design background, implementation status and dated verification records are in
[Design and status](docs/DESIGN-AND-STATUS.ko.md) (Korean) and the [Roadmap](spec/GIL_Roadmap.md) (Korean).

## Contributing and support

- [Contributing](CONTRIBUTING.md) (Korean) · [Support](SUPPORT.md) (Korean) · [Security](SECURITY.md) ·
  [Privacy](PRIVACY.md)
- Source is released under the [MIT License](LICENSE).
