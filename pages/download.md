One line installs LispM, the open-source Emacs AI agent harness, on macOS or GNU/Linux. GNU Emacs 31.1, the live Lisp editor LispM is built on, comes bundled, so you need not know Emacs to begin:

```sh
curl -fsSL https://lispm.ai/install.sh | sh
```

The installer script at [install.sh](https://github.com/LispMachineLab/lispm-desktop/blob/main/install.sh)
stores all LispM files locally in `~/.lispm` and **never touches your `~/.emacs.d`, `~/.config/emacs`, or existing Emacs binary**. On a Mac (`macOS 11` or later, on Apple silicon or Intel) LispM
installs Apple's command line tools if they are missing and puts a standalone `LispM.app` in `Applications` (uninstall: `rm -rf /Applications/LispM.app ~/.lispm`). On
GNU/Linux (`Debian 12` or `13`, or `Ubuntu 22.04` or `24.04`, on `amd64` or `arm64`) LispM installs
its own GNU Emacs 31.1 with xwidgets in `/opt/lispm/emacs` via `apt`, beside any Emacs of the
system, and adds `~/.local/bin/lispm` to the applications menu (uninstall: `sudo apt remove lispm-emacs` and remove `~/.lispm` and `~/.local/bin/lispm`).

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
  :vc (:url "https://github.com/LispMachineLab/lispm-kernel" :lisp-dir "runtime/auth" :rev :newest))
(use-package lispm-agent
  :vc (:url "https://github.com/LispMachineLab/lispm-agent" :lisp-dir "lisp" :rev :newest)
  :config (lispm-mode-line-mode 1))
```

### Optional: LispM Browser

Run LispM Browser, the WebKit browser with Vimium keys and Chrome extensions, in an Emacs 30.1 or
later built with xwidgets
([github.com/LispMachineLab/lispm-browser](https://github.com/LispMachineLab/lispm-browser)):

```elisp
(package-vc-install "https://github.com/LispMachineLab/lispm-browser")
(require 'lispm-browser)
(lispm-browser-setup)
```

## Ask an agent to install LispM

If you already use Claude Code, Codex, Antigravity, or another coding agent, paste this prompt and let it choose the right setup for your machine:

```text
Install LispM (https://github.com/LispMachineLab/lispm) on this machine.
Check my OS and whether I already have Emacs 30.1+ and ~/.emacs.d:
- If I don't use Emacs yet, run: curl -fsSL https://lispm.ai/install.sh | sh (keeps everything in ~/.lispm, never touches ~/.emacs.d).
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
