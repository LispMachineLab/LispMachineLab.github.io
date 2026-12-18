Lately I've seen a lot of debate comparing different AI harnesses. Whether people focus on computer use or file search speed, most of these features are things Emacs has done for a long time. For 50 years, Emacs's philosophy has been that the user never has to leave Emacs. The AI era hits the exact same point: an AI agent shouldn't have to leave Emacs either. In practice, every harness today is trying to re-implement a Lisp Machine.

So I started building a set of tools on Emacs that both newcomers and long-time Emacs users can actually benefit from. Here are the [GitHub org](https://github.com/LispMachineLab) and [website](https://lispm.ai/) upfront, in case you want to throw them straight into an AI to inspect.

## Emacs for Agent

The minimal core of LispM is [LispM-agent](https://github.com/LispMachineLab/lispm). Unlike other harnesses that shell out to `rg`, `grep`, or `sed`, it only relies on Emacs's own buffer primitives (`search-forward`, `re-search-forward`, `buffer-substring`, and so on). All file operations can run through `run_elisp`, and the interaction uses S-expressions as much as possible.

In most cases, this ends up much faster than `rg`, `grep`, and `sed` on both Linux and macOS (multi-core `rg` still wins on full-repo regex search; in the table below, the Buffer column is for files already open in Emacs, and Disk is cold reads):

![Benchmark table comparing ls, fd, rg --files, find, sed, grep, and ripgrep against native Emacs disk and open-buffer operations across 260 Elisp files](/assets/blog/turning-emacs-into-a-lisp-machine-for-ai-agents/fig-1.webp)

It's not just file search. Looking up a symbol's signature, docstring, and source file is another big difference. `describe_symbol` queries Emacs's live `obarray` directly instead of scanning source files on disk, and it also finds macro-generated definitions that `grep` and `rg` completely miss:

![Benchmark table comparing 30-symbol lookup latency across grep, per-symbol ripgrep, single batched ripgrep, and Emacs describe_symbol](/assets/blog/turning-emacs-into-a-lisp-machine-for-ai-agents/fig-2.webp)

LispM-agent also lets different agents talk to each other through shared buffers (for example, Claude, Codex, Antigravity, and LispM-agent communicating side by side), along with subagent visualization.

Next, because Emacs is single-threaded (its threads are cooperative and sit behind one global lock), heavy async work freezes easily. To fix that, I built [LispM-kernel](https://github.com/LispMachineLab/lispm/tree/main/runtime/kernel). I first wrote a version in Rust, then rewrote it in SBCL using a lock-free CSP architecture so all interactions stay asynchronous. On heavy async workloads, it runs 157x faster than bare Emacs. I wrote a separate [blog post](https://lispm.ai/blog/zero-lock-how-lispm-kernel-made-emacs-157x-faster/) covering the details.

For broader computer use, I built [LispM-browser](https://github.com/LispMachineLab/lispm-browser) on top of Emacs's built-in WebKit (it needs the compile-time flag, which Homebrew seems to enable by default now). The reason I wrapped it instead of just calling raw WebKit is that you often need browser extension support.

## Emacs for Human

Emacs's popularity has been dropping for years, so shipping an out-of-the-box UI for newcomers seemed like a reasonable idea. LispM-Desktop comes with three UI styles.

First is a Symbolics Open Genera style for Lisp Machine purists: completely flat, starting with a system prompt right away.

![LispM Desktop in Symbolics Open Genera monochrome style with the Dynamic Lisp Listener and Appearance panel](/assets/blog/turning-emacs-into-a-lisp-machine-for-ai-agents/ui-genera.webp)

Second are Mac OS 9 (Platinum) and Windows 3.2 styles, for longtime Mac and Windows users (I don't even own a Windows machine, though I grew up using Win 3.2, so this was partly for my own nostalgia).

![LispM Desktop in Mac OS 9 Platinum theme with desktop icons and Appearance settings](/assets/blog/turning-emacs-into-a-lisp-machine-for-ai-agents/ui-os9.webp)

![LispM Desktop in Windows 3.2 navy and VGA grey theme with desktop icons and Appearance settings](/assets/blog/turning-emacs-into-a-lisp-machine-for-ai-agents/ui-win3.webp)

For other apps that make Emacs easier to pick up, we wrapped them with LispM-UI so their interaction changes depending on which OS mode you pick. There is also a built-in App Store for installing them:

![LispM App Store showing SHRDLU under Classic AI inside the Mac OS 9 Platinum desktop](/assets/blog/turning-emacs-into-a-lisp-machine-for-ai-agents/ui-store.webp)

## Decoupling and Current Status

I know a lot of Emacs users hate monolithic setups, so I tried to keep everything decoupled and avoid turning this into another Spacemacs.

Both LispM-agent and LispM-browser can be used standalone (if you find places that are still coupled, please open an issue). At first I split this project into nearly 40 separate repos, and only recently started merging related pieces back together so it isn't scattered everywhere.

Right now I mainly use LispM myself and fix things as I go. The project accidentally grew pretty large, so I'd really appreciate more users and contributors.

Issues and feedback are welcome: [GitHub](https://github.com/LispMachineLab/lispm) and [lispm.ai](https://lispm.ai/).
