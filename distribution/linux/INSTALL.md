# GIL for Linux (x86-64, glibc) — per-user install

This archive holds one executable, `bin/gil`: the GIL Core, the MCP server Agents connect to and
the GIL Monitor, with every currently approved feature. There is no reduced or benchmark-only
edition, and nothing else needs to be downloaded. Node, Cargo and a source checkout are not used
at run time.

It is an **unsigned development build**. `release.json` in this folder lists the SHA-256 of every
file, the source it was built from and the glibc version the executable requires
(`elf.glibc_required`). That value is read from the binary; a list of supported distributions is
not stated by this build.

## Install

Check the archive against its published `SHA256SUMS`, extract it to a new folder, then run:

```sh
./bin/gil install
```

- The executable is copied to `~/.local/share/gil/bin/gil` together with `install.json`, which
  records its version and digest. No administrator rights are used and no security setting is
  changed.
- If something else already exists at that path and was not placed by `gil install` (no
  `install.json` beside it that records exactly that file — even when its bytes are the same), if
  an unverified standalone `install.json` is there, or if `~/.local/share/gil` or its `bin`
  folder is a link or not your own folder, the install stops and changes nothing, Host settings
  included. Move that entry away yourself, then run the command again.
- After an interrupted first install or partial removal, use the archive binary to run
  `./bin/gil install` or `./bin/gil uninstall --remove-binary` again. The pending receipt records
  file and directory identity. Older standalone receipts and unrecorded executables are kept.
- An update that is interrupted leaves the installed executable recorded; running
  `./bin/gil install` again finishes it.
- Codex is registered when its settings folder exists (`~/.codex`, or `CODEX_HOME`): one
  `gil` entry is added to `config.toml`; everything else in that file is kept, and a backup is
  written beside it before the change.
- Claude Desktop is reported as `NOT_INSTALLED`: GIL does not look for a desktop application that
  is not available on this platform.
- Any other MCP Host that runs a local stdio server can use GIL by registering it yourself:
  command `~/.local/share/gil/bin/gil` (write the full path), arguments `mcp --serve`.
  `gil install` does not edit other Hosts' settings.

`gil doctor` prints the state of the installation. Restart a registered Host before use.

The Linux Monitor does not poll the update feed. Check the
[Linux installation instructions](https://github.com/hyun06000/gil/blob/main/INSTALL.md#linux)
for the current download and checksum. Verify and extract the new archive in a fresh directory,
run its `./bin/gil install`, then check `~/.local/share/gil/bin/gil --version` and restart Codex.

## Starting a project

In a folder with no GIL record, the Agent asks which kind of new project to start. A project is
one kind or the other and is not converted later.

- **Tracked scope** — you approve, in the GIL Monitor, the exact `.gilignore` that decides which
  files GIL tracks and archives, and you can change that scope later with the same approval.
  Nothing is archived before the approval. Reports cannot hold image attachments, and restoring
  or revisiting work files is refused in such a project.
- **Image reports** — reports can hold PNG visuals. The project is created at once and observes
  the whole folder. It needs a local filesystem GIL has listed (ext4, XFS, Btrfs, tmpfs,
  overlayfs) and refuses elsewhere; it has no tracked-scope approval.

Both kinds keep Chains, approved plans, requirement-linked Experiments and original record reads.

**After a failed Experiment (image-report projects).** When a failed Experiment declares a return
to an earlier Cycle, GIL shows the list of file changes in the Monitor and waits for your
approval there. Nothing moves before that. After you approve, the files only the failure had are
kept under `.gil/revisit-preserved/`, the work files return to the earlier recorded state, and
the next Experiment of the same Chain can be opened. This needs the project folder to be on a
local filesystem GIL has listed (ext4, XFS, Btrfs, tmpfs, overlayfs); elsewhere GIL does not
offer the recovery and keeps every file and record as it is. Tracked-scope projects do not have
this recovery.

**Not available on Linux in this build:** converting older format-4 projects to image reports,
the persistent Companion window and update notices.
Existing projects keep the kind and storage they were started with; installing or updating GIL
never converts a project.

The Monitor is shown by Hosts that support MCP Apps. Whether a given Host displays it is a
property of that Host; the tool answers do not claim that a screen is visible.

## Uninstall

```sh
~/.local/share/gil/bin/gil uninstall
```

removes the `gil` entry from the Host settings it registered. To remove the executable as well:

```sh
~/.local/share/gil/bin/gil uninstall --remove-binary
```

Only the executable and `install.json` recorded by the install are removed, and then the folders
that installation itself created, when they are empty; a folder that was already there stays. A
file at that path that the install did not record, or that was changed afterwards, is kept and
reported, and so is anything else you put in that folder. If only part of the removal could be
done, the command says `PARTIAL`, lists what was removed and what remains, and exits with an error.
The Host registration leaves its own backups and an edit-lock file beside the Host settings file. Projects, their `.gil` records and unrelated settings are never
touched by install or uninstall.

Third-party notices are in `THIRD-PARTY-NOTICES.txt`, `THIRD-PARTY-NOTICES.json` and
`RUST-STDLIB-NOTICES.html`; GIL's own license is `LICENSE`.
