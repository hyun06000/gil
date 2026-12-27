# GIL for Linux (x86-64, glibc) — unsigned preview, per-user install

This archive holds one executable, `bin/gil`: the GIL Core, the MCP server Agents connect to and
the GIL Monitor. It is built from the same source and with the same features as the macOS
preview of the same version, so a project behaves the same way on both. Node, Cargo and a source
checkout are not used at run time.

It is an **unsigned preview**. `release.json` in this folder lists the SHA-256 of every file, the
source it was built from and the glibc version the executable requires (`elf.glibc_required`).
That value is read from the binary; a list of supported distributions is not stated by this build.

## Install

Check the archive against its published `SHA256SUMS`, extract it to a new folder, then run:

```sh
./bin/gil install
```

- The executable is copied to `~/.local/share/gil/bin/gil` together with `install.json`, which
  records its version and digest. No administrator rights are used and no security setting is
  changed.
- If something else already exists at that path and was not placed by `gil install`, the install
  stops and changes nothing, Host settings included. Move that entry away yourself, then run the
  command again.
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

## Using it

Open an empty folder in your Agent and say "Start a GIL project in this folder." The Agent asks
about the provided data and code in Survey, explores them before planning, and the GIL Monitor appears next to the chat in Hosts that support MCP Apps.
Whether a given Host displays it is a property of that Host; the tool answers do not claim that a
screen is visible.

New projects record knowledge and memory with Self. Use a new folder. Reading new Self records requires support for format 13.
Existing projects keep the storage they were started with; installing or updating GIL never
converts a project.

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
reported. The Host registration leaves its own backups and an edit-lock file beside the Host
settings file. Projects, their `.gil` records and unrelated settings are never touched by install
or uninstall.

Third-party notices are in `THIRD-PARTY-NOTICES.txt`, `THIRD-PARTY-NOTICES.json` and
`RUST-STDLIB-NOTICES.html`; GIL's own license is `LICENSE`.
