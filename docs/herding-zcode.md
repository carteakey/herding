# ZCode CLI integration

This repository includes a ZCode plugin that reports an interactive ZCode CLI session to
the Herdr daemon and teaches the agent how to use the Herdr Team CLI. It uses
ZCode's public `zcode` resume command and plugin hooks; it does not read the
terminal display or depend on ZCode's private runtime files.

## Install the plugin

In ZCode, open **Settings → Plugins → Create → Add marketplace** and select the
`integrations/zcode` directory from this checkout. Install and enable
`herdr-zcode`, then start a new ZCode session in a Herdr pane. The plugin only
reports when `HERDR_ENV=1`, `HERDR_BIN_PATH`, and `HERDR_PANE_ID` are present.
Outside Herdr, the hook exits without running a command. Some ZCode versions
ship the hook runner disabled; ensure `"hooks": {"enabled": true}` in
`~/.zcode/cli/setting.json` or plugin hooks register but never run.

The plugin reports `idle` at session start and stop, `working` when a prompt is
submitted or a tool finishes, and `blocked` when ZCode requests a permission
decision. It sends the ZCode session ID and `zcode --resume <session-id>` to
Herdr so the pane can be restored with that conversation. The Team path proves
the caller through the active ZCode agent record in the selected daemon
snapshot, bound to its host, workspace, and pane. Reports run as a background
child process with no terminal streams; failures are ignored so Herdr cannot
interrupt ZCode. Prompt and tool contents are not forwarded.

The plugin includes the `herdr-team` skill. From a Herdr pane, the agent can use
`herdr-gpui team status`, inspect tasks and bulletin messages, claim and
complete work, and record findings. The Team CLI currently derives its caller
from pane environment values and daemon state; those values alone do not
authenticate the calling process or prove that a replacement agent is the
original member. See the [review notes](herding-review-notes.md).

This integration provides daemon agent identity, activity state, resume
metadata, and Team CLI guidance. It does not attach ZCode's transcript to the native
Herdr chat view or deliver Team messages by injecting terminal input. Herdr
clears an agent report when the CLI exits and the pane returns to its shell.

## Compatibility

The marketplace and plugin use the ZCode `.zcode-plugin/plugin.json` layout
and standard `hooks/hooks.json` location. The hook invokes
`$HERDR_BIN_PATH pane report-agent` with a stable source ID, a timestamp-based
sequence, the session ID, and the public resume command. Herdr added resume
commands in 0.9.2; older versions can still use state reporting but ignore the
resume command.

For the command contract and hook protocol, see the [ZCode CLI host integration
guide](https://github.com/kingsword09/zcode-cli/blob/main/docs/HOST_INTEGRATION.md),
[ZCode hooks](https://zcode.z.ai/en/docs/hooks), and [Add Herdr support to your
agent](https://herdr.dev/tui/docs/add-herdr-support/).

## Troubleshooting

A pane shows an agent only after a hook event reaches the daemon. Reporting is
a chain, and each link fails differently:

1. **Plugin installed and enabled.** `zcode plugins list` shows
   `herdr-zcode [enabled]`.
2. **Hook runner enabled.** Some ZCode versions ship `hooks.enabled: false` in
   `~/.zcode/cli/setting.json`, which disables the runner entirely: the plugin's
   six hooks register but never run, silently. Sessions log their loaded hook
   count to `~/.zcode/cli/log/<date>.jsonl` under
   `bootstrap.app.startup.plugins.completed`; `hookCount: 0` means the runner is
   off. Set `"hooks": {"enabled": true}` and start a new session — a session
   keeps the hook set it loaded at startup.
3. **Pane environment present.** Herdr sets `HERDR_ENV=1`, `HERDR_BIN_PATH`, and
   `HERDR_PANE_ID` in pane processes. The hook exits without reporting when they
   are missing. Inspect a running CLI with `ps -E -p <pid>` or the daemon's
   `herdr pane process-info --pane <ID>`.
4. **Daemon accepted the report.** `herdr api snapshot` shows each pane's
   `agent`, `agent_status`, and, on Herdr 0.9.2+, `agent_session`. To test the
   daemon side directly, run
   `herdr pane report-agent <PANE_ID> --source herdr-zcode --agent zcode --state idle --seq <N>`
   and re-read the snapshot.

Two behaviors are easy to mistake for a broken integration. First, reporting is
event-driven: a pane sitting untouched at the prompt box can show nothing,
because the `SessionStart` report races the CLI's own startup, and the next
report only arrives with the first submitted prompt, tool run, or exit. Second,
Herdr clears a pane's agent report when the CLI exits, so a closed session shows
nothing by design. Hook sequences are timestamp-based; a report with a lower
sequence than the pane's last is accepted but ignored, so a manually crafted
small `--seq` will not override what a live session reported.
