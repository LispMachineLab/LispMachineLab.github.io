One line installs LispM, the open-source Emacs AI agent harness, on macOS, GNU/Linux, Windows, or FreeBSD. GNU Emacs, the live Lisp editor LispM is built on, comes bundled or installed automatically, so you need not know Emacs to begin.

### macOS, GNU/Linux, and FreeBSD

```sh
curl -fsSL https://lispm.ai/install.sh | sh
```

### Windows 10 / 11 (PowerShell)

```powershell
irm https://lispm.ai/install.ps1 | iex
```

The installer scripts at [install.sh](https://github.com/LispMachineLab/lispm-desktop/blob/main/install.sh) and [install.ps1](https://github.com/LispMachineLab/lispm-desktop/blob/main/install.ps1) store all LispM files locally in `~/.lispm` and **never touch your `~/.emacs.d`, `~/.config/emacs`, or existing Emacs binary**:

- **macOS (`macOS 11` or later, Apple silicon or Intel)**: installs Apple's command line tools if missing and puts a standalone `LispM.app` in `Applications` (uninstall: `rm -rf /Applications/LispM.app ~/.lispm`).
- **GNU/Linux (`Debian 12` or `13`, `Ubuntu 22.04` or `24.04`, `amd64` or `arm64`)**: installs LispM's own GNU Emacs 31.1 with xwidgets in `/opt/lispm/emacs` via `apt`, beside any Emacs of the system, and adds `~/.local/bin/lispm` to the applications menu (uninstall: `sudo apt remove lispm-emacs` and remove `~/.lispm` and `~/.local/bin/lispm`).
- **Windows (`Windows 10` or `11`, `x86_64` or `arm64`)**: uses an installed GNU Emacs 30.1+ or installs GNU Emacs and Git via `winget`, adds `lispm` (`%LOCALAPPDATA%\Programs\LispM\lispm.cmd`) to your user `PATH`, and adds a `LispM` shortcut to the Start Menu (pass `LISPM_EMACS_BIN` to target a specific `emacs.exe`; uninstall: remove `~/.lispm`, `%LOCALAPPDATA%\Programs\LispM`, and the Start Menu shortcut).
- **FreeBSD (`amd64` or `arm64`)**: install `curl` first if missing (`pkg install curl`), then run the `install.sh` line above. It uses an installed GNU Emacs 30.1+ (or installs `emacs` and `git` via `pkg`) and adds `~/.local/bin/lispm` and a desktop entry. Pass `LISPM_EMACS_BIN=/path/to/emacs` to target a specific build, install `sbcl` (`pkg install sbcl`) for `lispm-kernel`, and build `editors/emacs` from ports with `XWIDGETS=on` if you need `lispm-browser`.

From then on, Software Update in LispM brings new releases automatically, and running the install line
again updates LispM too. To uninstall LispM, see
[LispM's installation guide](https://github.com/LispMachineLab/lispm-desktop#installation).

## LispM Experimental (GNU Emacs 32)

LispM Experimental runs the same LispM desktop on GNU Emacs 32, still in development, for features
that only Emacs 32 supports, such as OpenGL drawn inside an Emacs buffer for Doom. Once installed,
you can also switch live between GNU Emacs 31 and GNU Emacs 32 inside LispM from Control Panels →
System → Kernel. LispM Experimental runs on macOS only:

```sh
curl -fsSL https://lispm.ai/install.sh | LISPM_EMACS=32 sh
```

Run the same line again to update LispM Experimental. To move `LispM.app` back onto GNU Emacs 31.1:

```sh
curl -fsSL https://lispm.ai/install.sh | LISPM_EMACS=31 sh
```

## Manual install (keep your own Emacs 30.1+)

If you prefer not to run the `curl` installer or want full control over your Emacs setup, install [LispM Desktop](https://github.com/LispMachineLab/lispm-desktop) or [LispM Agent](https://github.com/LispMachineLab/lispm-agent) directly. None of these options replace your `~/.emacs.d`.

### Option 1: Try LispM Desktop cleanly (`--init-directory`)

Run the full LispM Desktop (including Symbolics Open Genera, Mac OS 9 Platinum, Dracula, and Windows 3.2) completely isolated from your `~/.emacs.d`. It installs `lispm-agent`, `lispm-kernel`, `lispm-ui`, and `lispm-browser` on first start:

```sh
git clone https://github.com/LispMachineLab/lispm-desktop ~/.lispm/lispm-desktop
emacs --init-directory ~/.lispm/lispm-desktop
```

### Option 2: Load in your own `~/.emacs.d/init.el` as a regular package

Keep your existing Emacs config, theme, and keybindings. Install `lispm-agent` and its runtime/UI dependencies via `use-package :vc`, then run `M-x lispm` in any project:

```elisp
(use-package lispm-ui
  :vc (:url "https://github.com/LispMachineLab/lispm-ui" :rev :newest))
(use-package lispm-kernel
  :vc (:url "https://github.com/LispMachineLab/lispm-kernel" :lisp-dir "lisp" :rev :newest))
(use-package lispm-auth
  :vc (:url "https://github.com/LispMachineLab/lispm-auth" :rev :newest))
(use-package lispm-agent
  :vc (:url "https://github.com/LispMachineLab/lispm-agent" :lisp-dir "lisp" :rev :newest)
  :config (lispm-mode-line-mode 1))
```

### Optional: LispM Browser

Run LispM Browser, the WebKit browser with Vimium keys, Chrome extensions on macOS, and 11 AI-native S-expression automation tools, in an Emacs 30.1 or later built with xwidgets ([github.com/LispMachineLab/lispm-browser](https://github.com/LispMachineLab/lispm-browser)):

```elisp
(use-package lispm-browser
  :vc (:url "https://github.com/LispMachineLab/lispm-browser" :lisp-dir "lisp" :rev :newest)
  :config (lispm-browser-setup))
```

### Optional standalone plugins

LispM's modular plugins can also be added independently to your Emacs:

- [lispm-acp](https://github.com/LispMachineLab/lispm-acp): standalone Emacs 29.1+ Agent Client Protocol (ACP) client with 8 built-in harness presets (Codex, Claude, Gemini, OpenCode, Copilot, Goose, Qwen, Cursor).
- [lispm-prolog](https://github.com/LispMachineLab/lispm-prolog): Org-mode Prolog query tools (`prolog_query`, `prolog_explain`) backed by `lispm-kernel`'s embedded SBCL Prolog engine.
- [lispm-characters](https://github.com/LispMachineLab/lispm-characters): persistent character personas (`@Ada`), hybrid BM25 and embedding RAG knowledge bases, and ComfyUI portrait generation.

## Ask an agent to install LispM

If you already use Claude Code, Codex, Antigravity, or another coding agent, paste this prompt and let it choose the right setup for your machine:

```text
Install LispM (https://github.com/LispMachineLab/lispm) on this machine.
Check my OS and whether I already have Emacs 30.1+ and ~/.emacs.d:
- If I don't use Emacs yet, run `curl -fsSL https://lispm.ai/install.sh | sh` on macOS, GNU/Linux, or FreeBSD (install curl first on FreeBSD if missing), or `irm https://lispm.ai/install.ps1 | iex` in PowerShell on Windows (keeps everything in ~/.lispm, never touches ~/.emacs.d).
- If I already have Emacs 30.1+, ask me whether to try LispM Desktop isolated (`git clone https://github.com/LispMachineLab/lispm-desktop ~/.lispm/lispm-desktop && emacs --init-directory ~/.lispm/lispm-desktop`) or install `lispm-ui`, `lispm-kernel`, `lispm-auth`, and `lispm-agent` via `use-package :vc` in my ~/.emacs.d/init.el.
Do not overwrite my existing ~/.emacs.d without asking.
```

## Models and API keys

Claude Code and Codex, once installed on your computer, and the LispM App Store's Antigravity,
Hermes, Holon and OpenClaw show beside LispM's own agents in one sidebar over a local message bus. LispM's own agents need
only `OPENAI_API_KEY` or `ANTHROPIC_API_KEY` set in your shell's profile, where `LispM.app` reads
it, or in your own Emacs's environment. For any other local or hosted server speaking the OpenAI
Chat Completions API or Anthropic Messages API over HTTPS, see
[LispM Agent's backends guide](https://github.com/LispMachineLab/lispm-agent#backends).
