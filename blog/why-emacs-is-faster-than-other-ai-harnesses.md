One month ago, out of sudden curiosity, I built [LispM](https://lispm.ai/), an AI harness based on Emacs. My initial motivation was seeing a lot of discussion about which harness is better. As you know, nowadays we have dozens of harnesses, and all of them try to use your browser, your applications, and your computer. What made me curious was: if we look back to Emacs, how will it perform?

As you can see, there is no editor war today, and the trending score of Emacs has dropped sharply over the last ten years. But I have a good reason to believe that Emacs is the best harness for AI, because Emacs is the descendant of the Lisp Machine. It was actually built for AI, just 70s AI.

While modern editors and harnesses try to make themselves all-in-one tools and move closer and closer to an operating system, we can see Emacs already is an operating system. It used to be a joke from Unix purists, and nowadays it has become an advantage.

This article is not about how great LispM is. Indeed it has a classic UI, repackaged apps, and did a lot of things for newbies. What I want to talk about in this article is why Emacs is faster than other harnesses.

When we talk about benchmarks for a harness, we usually talk about three things: file and text processing (how fast the harness finds a file, reads slices, and searches across a repo), code introspection (how fast it looks up function signatures, symbols, and docstrings), and multi-step compose cost (if a job takes a dozen steps, how many rounds the model uses).

So first we ran a benchmark comparing `rg`, `fd`, `find`, `grep`, and `sed` with native Emacs on LispM's own repo (260 Elisp files, 8.58 MB, ~200k lines).

![Benchmark table comparing ls, fd, rg --files, find, sed, grep, and ripgrep against native Emacs disk and open-buffer operations across 260 Elisp files](/assets/blog/why-emacs-is-faster-than-other-ai-harnesses/fig-1.webp)

Multi-core `rg` is still the fastest on cold regex search across the whole repo. In all the other cases, native Emacs wins. Finding files is 5x to 8x faster than `rg --files` and `fd`, reading 20 file slices is 69x to 1,593x faster than `sed`, and literal search in open buffers takes around 2 ms (1.8x to 4.3x faster than `rg -F`, while also seeing unsaved edits in the buffer).

Second, we tested code introspection by looking up 30 symbols in the repo along with their signatures and docstrings.

![Benchmark table comparing 30-symbol lookup latency across grep, per-symbol ripgrep, single batched ripgrep, and Emacs describe_symbol](/assets/blog/why-emacs-is-faster-than-other-ai-harnesses/fig-2.webp)

Even if we put all 30 symbols into one batched `rg` command, it still takes 7.9 to 13.1 ms and misses macro-generated definitions. In Emacs, `describe_symbol` gets all 30 in about 50 microseconds, around 1.5 microseconds per symbol.

Third, we tested a 40-file edit job: reading 40 files for `Copyright (C) 2025` and updating the 10 files that have it.

![Benchmark table comparing 50 sequential JSON tool rounds (45,455 tokens) against 1 LispM run_lisp round (255 tokens)](/assets/blog/why-emacs-is-faster-than-other-ai-harnesses/fig-3.webp)

With normal JSON tool calling, the model has to do 40 reads and 10 edits in 50 separate rounds. In LispM, tools are just Lisp functions, so the model sends one short loop and runs the whole job in 1 round:

```lisp
(dolist (file (directory-files "lisp" t "\\.el\\'"))
  (when (string-search "Copyright (C) 2025" (read_file :path file))
    (edit_file :path file
               :old-text "Copyright (C) 2025"
               :new-text "Copyright (C) 2026")))
```

That brings 50 rounds and 45,455 tokens down to 1 round and 255 tokens, taking about a second instead of a minute of waiting on API calls.

Since LispM is written in Elisp, we also tested [Rings](https://github.com/RingsNetwork/rings-node), a Rust repo (1,002 `.rs` files, 13.63 MB, ~360k lines), without `treesit` and with `treesit`.

![Benchmark table on 1,002 Rust files comparing CLI tools against Emacs without treesit and Emacs with treesit](/assets/blog/why-emacs-is-faster-than-other-ai-harnesses/fig-4.webp)

On 1,002 Rust files, `rg` wins cold search on Linux, Emacs buffers still win on slices and open files, and `treesit` brings 30-symbol lookup down to 5 microseconds.

Emacs is 50 years old, and I honestly thought building on top of it meant giving up speed. After running the benchmarks, the result was the exact opposite.
