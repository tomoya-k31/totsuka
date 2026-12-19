> 🌐 **English** · [日本語](README.ja.md)

<!-- rumdl-disable MD033 -->
<p align="center">
  <img src="apps/macos/Resources/Assets.xcassets/AppIcon.appiconset/icon_256x256.png" alt="totsuka app icon" width="128" height="128">
</p>
<!-- rumdl-enable MD033 -->

# totsuka

**AI-driven dev-flow automation.** totsuka detects task instructions from your
task sources (GitHub Issues, Notion, Slack mentions), matches them to
workflows, and orchestrates them to AI coding agents (herdr, orca, Rex) — each in
its own git worktree — then publishes the result as a pull request or writes
it back to the source.

- **Task sources**: GitHub Issues / Projects, Notion databases, Slack mentions
  (drafts replied under your own name after your approval)
- **Agents**: [herdr](https://herdr.dev/), [orca](https://www.onorca.dev/) and
  [Rex](https://www.superlogical.com/rex/)
  — third-party agent IDEs, each driven over totsuka's plugin protocol
- **Isolation**: one task = one repo = one worktree = one branch
- **Output policies**: open a pull request, write back to the source, or none
- **Local-first**: a single CLI binary, no daemon, secrets stay in your own
  secret store (1Password, Keychain, env, or a command)

> Status: pre-1.0, targeting the v1 scope — see the
> [releases page](https://github.com/tomoya-k31/totsuka/releases) for the
> current version. macOS only for now; the code is XDG-compliant and
> platform boundaries are abstracted for a future Linux port.

## Prerequisites

totsuka orchestrates agents; it does not bundle one. Install at least one
agent IDE and point a workflow at it:

- **[herdr](https://herdr.dev/)** — **0.7.5 or newer is required**. The plugin
  reads herdr's own version from `ping` during `initialize` and refuses
  anything older with `CONFIG_INVALID`. There is no upper bound: a newer herdr
  is never refused.
- **[orca](https://www.onorca.dev/)** — driven through the `orca` CLI.

## Install

### Homebrew

```sh
brew install tomoya-k31/tap/totsuka
```

That is the whole install: no `sudo`, no tree to place by hand, and no
quarantine attribute to clear. Homebrew fetches the release tarball with plain
`curl`, which does not set `com.apple.quarantine` — measured on macOS 15.7.3,
on the binary and on the bundled plugins.

Homebrew requires trust for third-party taps.
**Naming the formula grants it in the same command**: the install prints one
line — `==> Trusted formula tomoya-k31/tap/totsuka` — and carries on. There is
no prompt to answer.

Upgrade with `brew upgrade totsuka`; the release workflow points the formula at
each new release.

### Prebuilt tarball (GitHub Releases)

For a machine without Homebrew. Download the macOS universal tarball from the
[latest release](https://github.com/tomoya-k31/totsuka/releases/latest). It
contains `totsuka` **and the bundled plugins**, so keep the tree together and
symlink the binary onto your `PATH`:

```sh
tar -xzf totsuka-*-macos-universal.tar.gz
sudo rm -rf /usr/local/lib/totsuka
sudo mv totsuka-*-macos-universal /usr/local/lib/totsuka
sudo ln -sf /usr/local/lib/totsuka/totsuka /usr/local/bin/totsuka
```

The whole directory moves, not just the binary: `totsuka` looks for the bundled
plugins next to itself, which is how `totsuka setup` installs them with no path
from you. Keeping the tree in place also means adding or reinstalling a plugin
later needs no second download.

Everything is ad-hoc–signed. If Gatekeeper blocks it, clear the quarantine
attribute on the whole tree once:

```sh
sudo xattr -dr com.apple.quarantine /usr/local/lib/totsuka
```

### From source

```sh
cargo install --git https://github.com/tomoya-k31/totsuka orchestrator-cli
```

This installs the CLI only. Plugins are built from a checkout — see
[the plugin development guide](docs/plugin-dev-guide.md).

## Quickstart (5 minutes, 1 task)

```sh
# 1. Pick the plugins you will use. That is the only question. `setup` installs
#    them and writes a config.toml with every setting totsuka understands in it,
#    commented out, then tells you where the file is.
totsuka setup                                  # or: --plugins github,herdr,macos

# 2. Open that file and uncomment what you need. At minimum a [[repositories]]
#    block, `[plugins.<name>] enabled = true` for what you installed, that
#    plugin's own [<name>] table, and a [[workflows]] block — the recipe section
#    at the end of the file has combinations that work, ready to uncomment.
$EDITOR ~/.config/totsuka/config.toml

# 3. Register the secrets it listed. It never handles the values itself, so it
#    prints one ready-to-paste command per secret, e.g.
security add-generic-password -U -s totsuka -a github-token -w '<the token>'

# 4. Check, then run one cycle (add --watch to keep polling).
totsuka config validate # the config parses and hangs together
totsuka doctor          # the environment around it is ready
totsuka run --dry-run   # preview: which task -> which repo -> which agent
totsuka run             # execute: fetch -> dispatch -> monitor -> publish
```

**Nothing is active until you edit the file.** `setup` writes one live line —
`version = 1` — and leaves everything else as documentation. That is the point:
every option is in front of you, in the file you already have open, instead of
being reachable only through questions a wizard happened to ask. It also means
the plugins it installed are **not** enabled: `totsuka config validate` launches
every enabled plugin, so enabling one before its token reference exists would
make the command that confirms your setup fail on the setup itself.

**`doctor` stays red until after your first `totsuka run`**, even with every
secret registered: the `state-db` check fails while the state database does not
exist, and only `run` creates it. So the order above is the order that goes
green. It may still print `warn:` lines (an unset hook token, no bundled
plugins); those are advisory and do not fail it.

Inspect progress with `totsuka status`, drill into a task with
`totsuka task show <id>`, and follow logs with `totsuka logs -f`.

Re-running `setup` later appends the sections your config does not have yet and
never rewrites a line you wrote — so `totsuka setup --plugins notion` is how you
get the commented `[notion]` skeleton months after your first run.

To bring up a second machine, copy the config file itself: it contains secret
*references* (`op://…`, `keychain:…`), never values, so it is safe in your
dotfiles.

```sh
cp ~/.config/totsuka/config.toml ~/dotfiles/totsuka-config.toml
```

New machine, dev checkout, token rotation, and recovery are covered end to end
in the [setup playbook](docs/setup-playbook.md).

### Or let your AI agent write the config

If you start totsuka from the menu bar app, the `totsuka-config` agent skill
builds `config.toml` with you one confirmed step at a time — sources, projects,
repositories and workflows — instead of the commented template. It reads keys
from your installed `totsuka` (`config schema`), writes with `config set`,
stores every secret as a `secret:` reference the app asks for at **Start**, and
never sees a secret value. It needs totsuka 0.10.5 or later and the app.

```sh
npx skills add tomoya-k31/totsuka --skill totsuka-config
```

Then ask your agent, e.g. "set up totsuka for my GitHub board".

For scheduled prompts (routines: "every weekday at 9, check the dependencies
and open a PR"), the `totsuka-routine` skill writes and checks the routine
files with you:

```sh
npx skills add tomoya-k31/totsuka --skill totsuka-routine
```

To have a routine start one task per item ("one review per labelled PR"),
the `totsuka-submit` skill teaches the agent `totsuka task submit`:

```sh
npx skills add tomoya-k31/totsuka --skill totsuka-submit
```

## Documentation

- **What totsuka is**: [docs/orchestrator-spec.md](./docs/orchestrator-spec.md)
- **Setup playbook**: [docs/setup-playbook.md](./docs/setup-playbook.md)
- **Slack setup**: [docs/slack-setup.md](./docs/slack-setup.md)
- **Configuration reference**: [docs/config-reference.md](./docs/config-reference.md)
- **Operations guide** (doctor / worktree cleanup / FAQ): [docs/operations-guide.md](./docs/operations-guide.md)
- **Plugin development guide**: [docs/plugin-dev-guide.md](./docs/plugin-dev-guide.md)
- **Table of contents**: [docs/index.md](./docs/index.md) · **Changelog**: [CHANGELOG.md](./CHANGELOG.md)

Those pages are generated from [`ai-docs/`](./ai-docs/), an
[Open Knowledge Format (OKF) v0.2](https://raw.githubusercontent.com/GoogleCloudPlatform/knowledge-catalog/refs/heads/main/okf/SPEC.md)
Knowledge Bundle holding the repository's full knowledge — design decisions,
measurements, and history. Read that if you are working on totsuka itself.

## Contributing

Conventional Commits are required (`type(scope): description`). Releases are cut
by merging the [release-please](https://github.com/googleapis/release-please)
Release PR. Docs changes are validated by `bash scripts/okf-lint.sh ai-docs`.

## License

[MIT](./LICENSE).
