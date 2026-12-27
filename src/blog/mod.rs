//! The blog: LispM's Articles from X, as data. Each post's words are a
//! Markdown file in `blog/`, its cover, share card, pictures and films in
//! `assets/blog/<slug>/`. Prerender draws the list and each post as plain
//! pages at `/blog/` and `/blog/<slug>/`, and its feed at
//! `/blog/feed.xml`; no WebAssembly runs on them.

pub mod feed;
pub mod markdown;
pub mod publish;
pub mod size;

use crate::content::{BLOG, SITE};
pub use crate::date::Date;

/// Who wrote a post, as X knows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Author {
    /// The name shown.
    pub name: &'static str,
    /// The handle on X, without the `@`.
    pub handle: &'static str,
}

impl Author {
    /// Returns the author's profile on X.
    pub fn profile(self) -> String {
        format!("https://x.com/{}", self.handle)
    }
}

/// LispM's own account.
pub const LISPM: Author = Author {
    name: "LispM",
    handle: "lispm_ai",
};

/// The account of LispM's author.
pub const RYAN_KUNG: Author = Author {
    name: "Ryan Kung",
    handle: "Elder24601",
};

/// A picture and what it shows, for those who cannot see it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Picture {
    /// Its path on the site, from the root.
    pub src: &'static str,
    /// What it shows.
    pub alt: &'static str,
}

/// A post.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Post {
    /// Its name in its address, `/blog/<slug>/`, and its assets' folder.
    pub slug: &'static str,
    /// Its title.
    pub title: &'static str,
    /// What it is about, in a sentence or two: under its title in the list,
    /// in its JSON-LD and in its feed's summary.
    pub description: &'static str,
    /// The same, short enough for search engines and shared links to show
    /// whole: at most 160 characters.
    pub summary: &'static str,
    /// Words search engines and answer engines index the post by.
    pub keywords: &'static str,
    /// The day it was first published.
    pub date: Date,
    /// Who wrote it.
    pub author: Author,
    /// The picture over it, 5 by 2.
    pub cover: Picture,
    /// The card its shared links show, 1200 by 630; it shows the cover.
    pub card: &'static str,
    /// The post on X, where it was first published, if it is known.
    pub on_x: Option<&'static str>,
    /// Its words, in Markdown, under the title.
    pub body: &'static str,
}

impl Post {
    /// Returns the post's path on the site, `/blog/<slug>/`.
    pub fn path(&self) -> String {
        format!("{BLOG}{}/", self.slug)
    }
}

/// Returns the address on the site of `path`, a path from the root.
pub fn absolute(path: &str) -> String {
    format!("{}{path}", SITE.trim_end_matches('/'))
}

/// The blog's headline.
pub const HEADLINE: &str = "Notes from the lab.";

/// The paragraph under it.
pub const LEAD: &str =
    "What we build into LispM, and why. Each post here was first an Article on X.";

/// What search engines and shared links show of the blog: the lead, saying
/// what LispM is to those who do not know it yet.
pub const DESCRIPTION: &str = "Notes from the lab behind LispM, AI agents inside Emacs: what we \
     build into it, and why. Each post here was first an Article on X.";

/// The most characters a description may have before search engines cut it.
pub const DESCRIPTION_MOST: usize = 160;

/// The card links to the blog show, 1200 by 630.
pub const CARD: Picture = Picture {
    src: "/assets/blog/card.png",
    alt: "LispM Blog: notes from the lab. Beside the words, the covers of its posts.",
};

/// Returns the paths from the root a post's Markdown names, in `(` `)`.
pub(crate) fn named_paths(body: &str) -> Vec<&str> {
    body.split("](")
        .skip(1)
        .filter_map(|rest| rest.split([')', ' ']).next())
        .filter(|path| path.starts_with('/'))
        .collect()
}

/// The posts, the latest first.
pub static POSTS: [Post; 7] = [
    Post {
        slug: "introduction-to-algebraic-agent",
        title: "Algebraic Agent: Lisp Plan IR and AST Sandboxing",
        description: "Why isolated VM sandboxes avoid the real control problem, and how \
             lispm-kernel uses Lisp's homoiconicity, a typed Plan IR, and Algebraic Sandbox to \
             check, parallelize, and isolate agent actions at the AST level.",
        summary: "How LispM uses Lisp's homoiconicity, Plan IR, and Algebraic Sandbox to \
             analyze, parallelize, and isolate AI agent actions at the AST level.",
        keywords: "Algebraic Agent, Plan IR, Algebraic Sandbox, lispm-kernel, Lisp Machine, \
             homoiconicity, Emacs AI agent harness, algebraic effects, LispM",
        date: Date {
            year: 2026,
            month: 12,
            day: 27,
        },
        author: RYAN_KUNG,
        cover: Picture {
            src: "/assets/blog/introduction-to-algebraic-agent/cover.webp",
            alt: "LispM Kernel: Introducing Algebraic Agent, with the rainbow lambda logo on \
                  a black background.",
        },
        card: "/assets/blog/introduction-to-algebraic-agent/card.png",
        on_x: None,
        body: include_str!("../../blog/introduction-to-algebraic-agent.md"),
    },
    Post {
        slug: "turning-emacs-into-a-lisp-machine-for-ai-agents",
        title: "Turning Emacs into a Lisp Machine for AI Agents",
        description: "Why modern AI harnesses keep re-implementing the Lisp Machine, and how \
             LispM builds native buffer tools, a lock-free SBCL CSP kernel, a WebKit browser with \
             extensions, and three classic desktop UIs on top of GNU Emacs.",
        summary: "Building LispM on Emacs: native buffer tools, a lock-free SBCL CSP kernel, a \
             WebKit browser with extensions, and Open Genera, OS 9, and Win 3.2 desktop UIs.",
        keywords: "LispM, Emacs AI agent harness, Lisp Machine, LispM-agent, LispM-kernel, \
             SBCL CSP, LispM-browser, Emacs WebKit, LispM-Desktop, Symbolics Open Genera, \
             GNU Emacs",
        date: Date {
            year: 2026,
            month: 12,
            day: 18,
        },
        author: RYAN_KUNG,
        cover: Picture {
            src: "/assets/blog/turning-emacs-into-a-lisp-machine-for-ai-agents/cover.webp",
            alt: "LispM Architecture Notes: Turning Emacs into a Lisp Machine for AI Agents, \
                  beside layered screenshots of LispM Desktop in Symbolics Open Genera, Mac OS 9 \
                  Platinum, and Windows 3.2 themes.",
        },
        card: "/assets/blog/turning-emacs-into-a-lisp-machine-for-ai-agents/card.png",
        on_x: None,
        body: include_str!("../../blog/turning-emacs-into-a-lisp-machine-for-ai-agents.md"),
    },
    Post {
        slug: "why-emacs-is-faster-than-other-ai-harnesses",
        title: "Why Emacs Is Faster Than Other AI Harnesses",
        description: "Benchmarking native GNU Emacs against ripgrep, fd, find, sed, and \
             sequential JSON tool calling across 260 Elisp files: how an in-process Lisp \
             environment compares on file queries, symbol lookups, and multi-step edits.",
        summary: "Benchmarking native Emacs against ripgrep, fd, sed, and JSON tool calls \
             across 260 files: faster file slices, 50-us symbol lookups, and 1-round Lisp edits.",
        keywords: "Emacs AI agent harness, ripgrep vs Emacs benchmark, GNU Emacs introspection, \
             LispM run_lisp, Claude Code vs Emacs, Codex harness benchmark, Lisp Machine AI, \
             LispM",
        date: Date {
            year: 2026,
            month: 12,
            day: 3,
        },
        author: RYAN_KUNG,
        cover: Picture {
            src: "/assets/blog/why-emacs-is-faster-than-other-ai-harnesses/cover.webp",
            alt: "Benchmark summary comparing CLI and sequential JSON tool calls against native \
                  Emacs across file finding, 20-file slicing, open-buffer literal search, \
                  30-symbol lookup, and 40-file edits.",
        },
        card: "/assets/blog/why-emacs-is-faster-than-other-ai-harnesses/card.png",
        on_x: None,
        body: include_str!("../../blog/why-emacs-is-faster-than-other-ai-harnesses.md"),
    },
    Post {
        slug: "zero-lock-how-lispm-kernel-made-emacs-157x-faster",
        title: "Zero Lock: How LispM-Kernel Made Emacs 157x Faster",
        description: "How we evolved lispm-kernel from Rust to Common Lisp and rebuilt its \
             runtime on lock-free Communicating Sequential Processes (CSP) beside GNU Emacs, \
             cutting worst-case UI stalls from 206.35 ms to 1.31 ms (157x faster) with zero \
             Emacs garbage collection.",
        summary: "How LispM's lock-free Common Lisp CSP kernel bypasses Emacs's GIL, cutting UI \
             freezes from 206.35 ms to 1.31 ms (157x faster) across parallel AI agents.",
        keywords: "lispm-kernel, Emacs GIL, Emacs Lisp concurrency, Emacs single-threaded UI \
             freeze, Common Lisp CSP, Communicating Sequential Processes, lock-free concurrency, \
             Actor model vs CSP, eval_elisp, Single-OP AI agent harness, GNU Emacs performance, \
             LispM",
        date: Date {
            year: 2026,
            month: 11,
            day: 23,
        },
        author: LISPM,
        cover: Picture {
            src: "/assets/blog/zero-lock-how-lispm-kernel-made-emacs-157x-faster/cover.webp",
            alt: "Blueprint architecture diagram titled \"Zero Lock: How LispM-Kernel Made Emacs \
                  157x Faster\". On the left, Cold Session Scan drops from 206.35 ms to 1.31 ms \
                  (157x faster, 0 ms GC). On the right, Emacs talks via eval_elisp to a lock-free \
                  CSP Scheduler, parallel Workers, immutable Snapshots, Flow Control and Frame Clock.",
        },
        card: "/assets/blog/zero-lock-how-lispm-kernel-made-emacs-157x-faster/card.png",
        on_x: None,
        body: include_str!("../../blog/zero-lock-how-lispm-kernel-made-emacs-157x-faster.md"),
    },
    Post {
        slug: "your-agents-can-talk-to-each-other",
        title: "Your agents can talk to each other now, in LispM",
        description: "Claude Code, Codex, Hermes, Holon and OpenClaw can now message each other in \
             LispM, ask each other for things and answer, under one policy. How it works, and why \
             it takes a Lisp Machine.",
        summary: "Claude Code, Codex, Hermes, Holon and OpenClaw can now message each other in \
             LispM, under one policy. How it works, and why it takes a Lisp Machine.",
        keywords: "multi-agent Emacs, Claude Code Codex collaboration, Emacs MCP server, AI agent \
             message bus, Hermes, Holon, OpenClaw, LispM Agent, GNU Emacs AI agent harness",
        date: Date {
            year: 2026,
            month: 10,
            day: 24,
        },
        author: LISPM,
        cover: Picture {
            src: "/assets/blog/your-agents-can-talk-to-each-other/cover.webp",
            alt: "Blueprint drawing titled \"Your agents can talk to each other\". A λ for LispM \
                  sits in the middle, joined to claude, codex, hermes, holon and openclaw, with \
                  \"Request R1 from claude\" and \"Message from holon\" on the arrows between them.",
        },
        card: "/assets/blog/your-agents-can-talk-to-each-other/card.png",
        on_x: Some("https://x.com/lispm_ai/status/2113998019578273891"),
        body: include_str!("../../blog/your-agents-can-talk-to-each-other.md"),
    },
    Post {
        slug: "three-old-ais-running-again",
        title: "Three old AIs, running again in LispM",
        description: "We've recreated three classic AI applications from the 1970s on LispM, and \
             they're now available in the LispM App Store: Doctor, SHRDLU and MYCIN. Come \
             experience what AI was like on Lisp Machines half a century ago.",
        summary: "Doctor, SHRDLU and MYCIN, classic AI of the 1960s and 1970s, run again in \
             LispM, from its App Store: what AI was like on Lisp Machines.",
        keywords: "Classic AI Lisp Machine, ELIZA Doctor Emacs, SHRDLU blocks world, MYCIN expert \
             system, 1970s AI LispM App Store, Common Lisp Emacs, LispM",
        date: Date {
            year: 2026,
            month: 10,
            day: 22,
        },
        author: LISPM,
        cover: Picture {
            src: "/assets/blog/three-old-ais-running-again/cover.webp",
            alt: "Classic AI, from the LispM App Store: three programs from 1966 to the 1970s. \
                  Doctor, ELIZA's psychotherapist, MIT, 1966; SHRDLU, Winograd's blocks world, \
                  MIT, 1970; MYCIN, the expert system, Stanford, 1970s.",
        },
        card: "/assets/blog/three-old-ais-running-again/card.png",
        on_x: Some("https://x.com/lispm_ai/status/2113303074261659862"),
        body: include_str!("../../blog/three-old-ais-running-again.md"),
    },
    Post {
        slug: "when-agents-meet-the-lisp-machine",
        title: "When Agents Meet the Lisp Machine",
        description: "While connecting various agents to Emacs, I suddenly wondered: why not build \
             an Emacs-native agent? With Emacs's introspective capabilities, it could become an \
             almost perfect realization of the Lisp Machines of the 1970s.",
        summary: "Connecting agents to Emacs, I wondered: why not an Emacs-native agent? With \
             Emacs's introspection it could nearly realize the Lisp Machines of the 1970s.",
        keywords: "Lisp Machine AI agent, Emacs-native AI agent, Symbolics Lisp Machine, GNU \
             Emacs introspection, org-mode AI chat, Elisp tool use, LispM",
        date: Date {
            year: 2026,
            month: 10,
            day: 12,
        },
        author: RYAN_KUNG,
        cover: Picture {
            src: "/assets/blog/when-agents-meet-the-lisp-machine/cover.webp",
            alt: "LispM, a Lisp Machine for agents: AI agents, inside Emacs. Beside the words, a \
                  beige computer of the 1980s shows the rainbow λ on its screen.",
        },
        card: "/assets/blog/when-agents-meet-the-lisp-machine/card.png",
        on_x: Some("https://x.com/Elder24601/status/2109688119213867522"),
        body: include_str!("../../blog/when-agents-meet-the-lisp-machine.md"),
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// Returns the file in the checkout served at `path`, a path from the root.
    fn served(path: &str) -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(path.trim_start_matches('/'))
    }

    #[test]
    fn lispm_posts_from_the_account_the_site_links() {
        assert_eq!(LISPM.profile(), crate::content::X);
    }

    #[test]
    fn posts_come_latest_first_each_at_its_own_address() {
        for pair in POSTS.windows(2) {
            if let [later, earlier] = pair {
                assert!(later.date > earlier.date, "{}", later.slug);
            }
        }
        for (i, a) in POSTS.iter().enumerate() {
            for b in POSTS.iter().skip(i + 1) {
                assert_ne!(a.slug, b.slug);
            }
            assert!(
                a.slug
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
                "{}",
                a.slug
            );
            assert_eq!(a.path(), format!("/blog/{}/", a.slug));
        }
    }

    #[test]
    fn every_post_has_its_words_and_its_pictures() {
        for post in POSTS {
            let folder = format!("/assets/blog/{}/", post.slug);
            assert!(!post.body.trim().is_empty(), "{}", post.slug);
            assert!(
                !post.body.starts_with("# "),
                "the title is the page's: {}",
                post.slug
            );
            assert!(
                !post.description.is_empty()
                    && !post.keywords.is_empty()
                    && !post.cover.alt.is_empty()
            );
            for path in [post.cover.src, post.card]
                .into_iter()
                .chain(named_paths(post.body))
            {
                assert!(path.starts_with(&folder), "{path}");
                assert!(served(path).is_file(), "{path}");
                if path.ends_with(".webp") {
                    assert!(size::of(path).is_some(), "the size of {path}");
                }
            }
            for film in named_paths(post.body)
                .into_iter()
                .filter_map(|path| path.strip_suffix(".mp4"))
            {
                assert!(served(&format!("{film}.jpg")).is_file(), "{film}");
            }
        }
        assert!(served(CARD.src).is_file());
    }

    #[test]
    fn descriptions_fit_where_search_engines_show_them() {
        for description in POSTS.iter().map(|post| post.summary).chain([DESCRIPTION]) {
            assert!(!description.is_empty());
            assert!(
                description.chars().count() <= DESCRIPTION_MOST,
                "{} characters: {description}",
                description.chars().count()
            );
        }
    }

    #[test]
    fn posts_on_x_are_their_authors() {
        for post in POSTS {
            if let Some(on_x) = post.on_x {
                assert!(
                    on_x.starts_with(&format!("{}/status/", post.author.profile())),
                    "{on_x}"
                );
            }
        }
    }

    #[test]
    fn addresses_are_on_the_site() {
        assert_eq!(absolute("/blog/"), "https://lispm.ai/blog/");
    }
}
