![LispM Kernel: Introducing Algebraic Agent](/assets/blog/introduction-to-algebraic-agent/plan-ir-film.mp4 "LispM Kernel: Introducing Algebraic Agent (43 seconds, with sound).")

One benefit of a Lisp Machine is that, because of the power of Lisp, we can control every detail of how an agent-called program works by analyzing and controlling its AST.

In most harness implementations, tool calling is basically a black box. The model sends back JSON or a cmd, and the harness just executes it, so they implement a sandbox or run the agent in a VM to control the dangerous effects.

But actually an isolated VM/sandbox is the worst choice for any control system. It's just some kind of avoidance, avoiding how to determine which execs can be safely parallelized, which execs can be combined, which execs can follow associativity to get better performance, and most importantly, which execs can cause dangerous side effects.

In most programming languages, this is impossible work to analyze completely. In the Unix case, you basically need to analyze every cmd or language it calls.

## Algebraic Runtime

But if everything happens in a Lisp Machine, with Lisp's own homoiconicity, the situation can change.

Because of Lisp's homoiconicity, it's actually an S-exp (an AST), so we can actually mark it with algebraic types. In `lispm-kernel`, we introduced a new feature that represents agent actions as a typed algebraic plan (Plan IR). Before any call or side effect happens, the kernel can check, rewrite, and schedule the AST like a compiler.

For example:

```lisp
(allow (:read-fs)
  (handle (:write-fs :stage-patch)
    (seq
      (par
        (perform :read-file :id "r1" :path "src/plan.lisp" :limit 200)
        (perform :read-file :id "r2" :path "src/agent.lisp" :limit 200))
      (perform :edit-file :id "e1" :path "src/plan.lisp" :old "foo" :new "bar"))))
```

Here you can see pure calls and side effects are separated. `lispm-kernel` knows each operator's own types; whether it runs in the LispM, what kind of side effect it has (I/O, eval, etc.), and what algebraic laws it follows (idempotent, commutative, cacheable, batchable) are marked clearly in the kernel. So before we run this, the kernel computes the effect row for the whole AST.

![Four explicit effect tiers and compile-time algebraic laws in Plan IR](/assets/blog/introduction-to-algebraic-agent/effect-rows.webp "Effect rows and compile-time algebraic laws in Plan IR.")

With this system, we can make func calls more efficient, because we can compose different operators efficiently, run them in parallel or reorder them, and effectively isolate side effects. And this pulls out a more valuable topic: Algebraic Sandbox.

![Side-by-side live trace comparing sequential tool calls against Plan IR parallel waves, stamp cache, deduplication, and staged write barrier](/assets/blog/introduction-to-algebraic-agent/live-race.webp "Sequential tool calls vs. Plan IR parallel waves, stamp cache, and compile-time deduplication.")

## Algebraic Sandbox

As we mentioned before, with Lisp and with Plan IR, we can determine which ops can cause side effects. This lets us dig deeper, and we can build an algebraic sandbox based on it.

Instead of locking the whole agent inside a VM, an algebraic sandbox puts rules directly on the AST before anything runs. In `lispm-kernel`, you can choose a preset like `:read-only`, `:staged`, or `:workspace`, or just pass your own whitelist and blacklist. With `:staged`, `lispm-kernel` catches `:write-fs` calls and returns them as patches instead, so the agent can still work out all its edits without writing anything to disk.

![Algebraic Sandbox policy primitives, built-in presets, and static plus runtime kernel enforcement](/assets/blog/introduction-to-algebraic-agent/algebraic-sandbox.webp "Algebraic Sandbox: policy primitives, presets, and static + runtime enforcement.")

BTW, in the Lisp Machine world, static checking is good enough, but for external effects, such as a tool calling Python, Node, or something else, we still need to fall back to a classic sandbox. LispM uses Anthropic's sandbox for handling non-Lisp side effects. It actually sends them to an external OS sandbox, and refuses to run if no router/policy is registered.

Now Algebraic Agent acts as an experimental part under testing in `lispm-kernel`. You can enable it in the Control Panel, then enjoy the speed and safety powered by Emacs and the Lisp Machine.

![LispM Control Panels Kernel settings with Experimental Algebraic Plan IR enabled](/assets/blog/introduction-to-algebraic-agent/control-panel.webp "Enabling Experimental: Algebraic Plan IR in LispM Control Panels > Kernel.")

Feel free to open an issue or PR on our implementation at [LispMachineLab/lispm](https://github.com/LispMachineLab/lispm) and the kernel repo at [LispMachineLab/lispm-kernel](https://github.com/LispMachineLab/lispm-kernel).
