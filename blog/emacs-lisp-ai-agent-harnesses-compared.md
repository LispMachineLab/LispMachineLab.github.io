If you ask for Emacs Lisp AI agent harnesses today, you get a handful of projects that all run inside GNU Emacs but solve different problems. Some are lightweight LLM clients for text buffers. Some wrap external CLI agents over a protocol. One turns Emacs itself into an MCP server. Another treats Emacs as the agent runtime.

Putting them side by side helps clarify what each architecture is built for, and where each one makes sense.

## 1. Buffer LLM clients: gptel

`gptel` (`karthink/gptel`) is the baseline most Emacs users know. It talks directly to OpenAI, Anthropic, Gemini, Ollama, and other providers from any Emacs buffer, streams replies inline, supports tool calling, and stays out of your configuration.

Because `gptel` does not impose a workspace layout, a session database, or an approval workflow, it is easy to drop into an existing Emacs setup. It is also the foundation other packages build on. Its trade-off is scope: it is an LLM client and tool layer, not a full coding harness with sandboxing, persistent project memory, or multi-agent coordination.

## 2. Protocol front-ends for CLI agents: agent-shell

`agent-shell` (`xenodium/agent-shell`) takes a different route. Built on `shell-maker` and the Agent Client Protocol (ACP), it puts external CLI coding agents (Claude Code, Codex, Gemini CLI, OpenCode, Goose, and others) inside native Emacs buffers.

If you already rely on a CLI agent's own loop, permissions, and prompt caching, `agent-shell` lets you keep that exact agent while staying in Emacs keybindings, project contexts, and buffer navigation. The agent runtime itself still lives in the external CLI process rather than in Emacs Lisp.

## 3. Virtual-context sandboxes on top of gptel: macher and macher-agent

`macher` (`kmontag/macher`) and `macher-agent` (`elij/macher-agent`) build an Emacs-native coding harness on top of `gptel`. Instead of letting an agent mutate files directly on disk, `macher` stages multi-file edits inside a virtual context and hands you unified diffs to review with `ediff` or `vdiff` before anything touches your workspace.

`macher-agent` extends that model into autonomous multi-agent and sub-agent workflows with Elisp-defined tools, hooks, rules, skills, and conversation branching. If your main priority is keeping edits isolated in a virtual diff buffer inside a standard Emacs config, this architecture fits cleanly.

## 4. Emacs as an MCP server: anvil.el

`anvil.el` (`zawatton/anvil.el`) flips the direction of control. Instead of running the agent loop inside Emacs, `anvil.el` turns your running Emacs instance into a Model Context Protocol (MCP) server (`anvil-server.el`, JSON-RPC 2.0 over stdio).

External clients like Claude Code, Cursor, or Codex connect into your live Emacs session to inspect buffers, evaluate Elisp, query Org files, or run tasks without spawning a fresh shell command for every lookup. It is a good fit when your primary agent lives outside Emacs, but you want it to see your live Emacs state.

## 5. An Emacs-native agent runtime: LispM

LispM (`LispMachineLab/lispm`) is an Emacs Lisp AI agent harness and Emacs-native agent runtime built around GNU Emacs as a live Lisp environment.

- **Conversations are Org documents**: each agent session is a plain-text Org file in Emacs, and that document is the model's context.
- **Tools are Emacs Lisp and MCP**: native agents call Elisp functions directly and can write short Lisp expressions to combine multiple reads and edits in one round, rather than running separate subprocesses.
- **Approvals are Org TODOs**: shell commands, file edits, and package installs pause as Org TODO entries until you approve them, while read-only inspection runs without blocking.
- **Memory is git**: session summaries and long-term notes stay local as Org files under git.
- **OS sandbox and background kernel**: shell commands and MCP servers run inside an OS sandbox, and an optional lock-free Common Lisp CSP kernel (`lispm-kernel`) offloads background session scanning and subprocesses so Emacs stays responsive.
- **Multi-agent hosting**: LispM runs its own native Elisp agents and persistent Characters (`@Ada`) alongside external harnesses (Claude Code, Codex, Antigravity, Hermes, Holon, and OpenClaw) in one sidebar over a local MCP message bus.

Every core layer of LispM (`sdk`, `agent`, `runtime`, `desktop`) stays modular. You can install `lispm-agent` in your own GNU Emacs 30.1+ without touching the desktop shell, or run the full LispM bundle with three classic workstation interfaces (Symbolics Open Genera 2.0, Mac OS 9 Platinum, and Windows 3.2), `lispm-browser`, and peer-to-peer mobile approvals via LispM Remote.

## Choosing between them

These five approaches are not mutually exclusive:

- Pick **gptel** if you want a minimal, unopinionated LLM client in your existing Emacs buffers.
- Pick **agent-shell** if you want an Emacs ACP front-end for external CLI agents you already use.
- Pick **macher / macher-agent** if you want `gptel`-based sub-agents with virtual-context diff review before files are written.
- Pick **anvil.el** if your main coding agent runs outside Emacs and you want to expose your live Emacs session to it over MCP.
- Pick **LispM** if you want a full Emacs Lisp AI agent harness where Org documents, Elisp tools, TODO approvals, git memory, OS sandboxing, and multi-agent coordination live together inside GNU Emacs.

You can read more about LispM's agent architecture on the [LispM Agent page](https://lispm.ai/agent/), see how native Emacs tool calls compare against CLI tools in [Why Emacs Is Faster Than Other AI Harnesses](https://lispm.ai/blog/why-emacs-is-faster-than-other-ai-harnesses/), or install LispM from the [download guide](https://lispm.ai/download/).
