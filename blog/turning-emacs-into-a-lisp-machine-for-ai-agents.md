Recently I saw a lot of people comparing different AI harnesses. But if you look at what they actually talk about, computer use or file search speed, Emacs has been doing all of that for a long time. For 50 years, the idea of Emacs was to let users do everything without leaving Emacs. AI hits the same idea: let the agent do everything without leaving Emacs. Basically, every harness today is trying to build a Lisp Machine again.

So I decided to build a set of things on Emacs that work for both beginners and longtime Emacs users. Here is the [GitHub org](https://github.com/LispMachineLab) and [website](https://lispm.ai/) first, in case you are impatient and want to hand them straight to an AI.

## Emacs for Agent

How does LispM work? The smallest part is [LispM-agent](https://github.com/LispMachineLab/lispm). It does not depend on external tools like `rg`, `grep`, or `sed`. Instead it only uses what Emacs buffers already have (`search-forward`, `re-search-forward`, `buffer-substring`, etc.). Every file operation can go through `run_elisp`, and the interaction uses S-expressions whenever possible.

In my tests, this is much faster than `rg`, `grep`, and `sed` on both Linux and macOS (multi-core `rg` is still faster on full-repo regex search; in the table below, Buffer means the files are already open in Emacs, and Disk means reading from disk):

![Benchmark table comparing ls, fd, rg --files, find, sed, grep, and ripgrep against native Emacs disk and open-buffer operations across 260 Elisp files](/assets/blog/turning-emacs-into-a-lisp-machine-for-ai-agents/fig-1.webp)

File search is only one part of it. When you want to check a symbol's signature, docstring, or where it came from, `describe_symbol` just reads Emacs's `obarray` in memory instead of grepping source files, and it also catches macro definitions that `grep` and `rg` miss:

![Benchmark table comparing 30-symbol lookup latency across grep, per-symbol ripgrep, single batched ripgrep, and Emacs describe_symbol](/assets/blog/turning-emacs-into-a-lisp-machine-for-ai-agents/fig-2.webp)

LispM-agent also lets different agents talk to each other through shared buffers, like Claude, Codex, Antigravity, and LispM-agent talking to each other, plus visualizing subagents.

Second, Emacs is single-threaded (its threads are cooperative behind one global lock), so async code hangs easily. Because of that I wrote [LispM-kernel](https://github.com/LispMachineLab/lispm/tree/main/runtime/kernel). I started with a Rust version, then rewrote it in SBCL with a lock-free CSP design so everything stays async. Under heavy async events it runs 157x faster than plain Emacs ([more details in this post](https://lispm.ai/blog/zero-lock-how-lispm-kernel-made-emacs-157x-faster/)).

For general computer use, I used Emacs's built-in WebKit (you need to enable it at compile time, though Homebrew seems to include it by default now) to build [LispM-browser](https://github.com/LispMachineLab/lispm-browser). I did not just call raw WebKit directly because a lot of the time you still need browser extensions.

## Emacs for Human

Interest in Emacs has been going down for years, so giving newcomers an out-of-the-box UI seemed like a good idea. LispM-Desktop comes with three UI styles.

The first is Symbolics Open Genera style for Lisp Machine purists, completely flat, starting with a system prompt.

![LispM Desktop in Symbolics Open Genera monochrome style with the Dynamic Lisp Listener and Appearance panel](/assets/blog/turning-emacs-into-a-lisp-machine-for-ai-agents/ui-genera.webp)

The second is Mac OS 9 (Platinum) and Windows 3.2 style, for people used to Mac or Windows (I don't have a Windows machine, but I used Win 3.2 as a kid, so this was partly for my own nostalgia).

![LispM Desktop in Mac OS 9 Platinum theme with desktop icons and Appearance settings](/assets/blog/turning-emacs-into-a-lisp-machine-for-ai-agents/ui-os9.webp)

![LispM Desktop in Windows 3.2 navy and VGA grey theme with desktop icons and Appearance settings](/assets/blog/turning-emacs-into-a-lisp-machine-for-ai-agents/ui-win3.webp)

We also wrapped some other apps with LispM-UI so they behave differently depending on which OS mode you use. There is a built-in App Store to install them:

![LispM App Store showing SHRDLU under Classic AI inside the Mac OS 9 Platinum desktop](/assets/blog/turning-emacs-into-a-lisp-machine-for-ai-agents/ui-store.webp)

## Decoupling and Some Thoughts

I know many people in the Emacs community dislike big coupled configs, so I tried to keep things decoupled and avoid turning into Spacemacs.

Both LispM-agent and LispM-browser work on their own (if you find anything still coupled, please open an issue). When I first started, I ended up with almost 40 repos, and only recently began merging related ones so it is not too scattered.

Right now I mostly use LispM myself and fix bugs as I run into them. I accidentally let the project get pretty big, so I hope more users and developers will try it out.

Feel free to open issues or complain on [GitHub](https://github.com/LispMachineLab/lispm), or check [lispm.ai](https://lispm.ai/).
