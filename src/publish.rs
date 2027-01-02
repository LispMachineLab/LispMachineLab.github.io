//! What is written beside the page for crawlers and language models, all
//! from [`crate::content`]: the page rendered into index.html before
//! WebAssembly loads, JSON-LD describing the site, LispM, the projects it
//! is made of and the screenshots and videos that show it, and llms.txt,
//! the page as Markdown.
//!
//! The JSON-LD is one graph of nodes that name each other by id: LispM, the
//! organization, is the same node on every page, the blog's included, so
//! search engines and language models know the site, the app, the posts
//! and the accounts on GitHub and X as one thing.

use std::fmt::{self, Write as _};

use crate::content::{
    Anchor, BACKENDS, BENCHMARK_EYEBROW, BENCHMARK_HEADLINE, BENCHMARK_LEAD, BENCHMARK_ROWS,
    BENCHMARK_STATS, BROWSER, BROWSER_DESCRIPTION, BROWSER_FAQS, BROWSER_KEYWORDS, BROWSER_POINTS,
    BROWSER_STAGES, CHAPTERS, CREDITS, Chapter, Clip, DEFINITION, DESCRIPTION, DESKTOP_THEMES,
    DOWNLOAD, DOWNLOAD_LEAD, DOWNLOAD_STEPS, EXPERIMENTAL, EXPERIMENTAL_BACK,
    EXPERIMENTAL_HEADLINE, EXPLORE_CARDS, FILM, HOME_QUESTION_COUNT, IDEA, IDEA_HEADLINE,
    IDEA_POINTS, IDEA_STAGES, INSTALL_BACK, INSTALL_EXPERIMENTAL, INSTALLATION, INSTALLER,
    INSTALLER_DOES, INSTALLER_SOURCE, INSTALLER_UPDATES, INSTALLER_WINDOWS_SOURCE, Illustration,
    LICENSE, Media, ORGANIZATION, OWN_EMACS, OWN_EMACS_HEADLINE, PROJECTS, Platform, Point,
    Project, QUESTIONS, QUESTIONS_HEADLINE, Question, REQUIREMENTS, RIST_INSTITUTE, SITE, TAGLINE,
    TITLE, X, illustrations,
};
#[cfg(not(target_arch = "wasm32"))]
use crate::content::{Spotlight, Stage};

/// The id of the element the page is rendered into and hydrated in.
pub const ROOT_ID: &str = "app";

/// Why the page could not be put into index.html.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PublishError {
    /// index.html has no empty `<div id="app"></div>` to render into.
    NoRoot,
    /// index.html has no `</head>` to put the JSON-LD before.
    NoHead,
}

impl fmt::Display for PublishError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PublishError::NoRoot => {
                write!(f, "index.html has no empty <div id=\"{ROOT_ID}\"></div>")
            }
            PublishError::NoHead => write!(f, "index.html has no </head>"),
        }
    }
}

impl std::error::Error for PublishError {}

/// Returns `index` with `page` in its root element and `head` before `</head>`.
///
/// Pre: `index` holds one empty root element and a `</head>`.
/// Post: the result differs from `index` only by `page` and `head`, inserted there.
pub fn insert_page(index: &str, page: &str, head: &str) -> Result<String, PublishError> {
    let root = format!("<div id=\"{ROOT_ID}\"></div>");
    let (before_root, after_root) = index.split_once(&root).ok_or(PublishError::NoRoot)?;
    let (before_head, after_head) = before_root
        .split_once("</head>")
        .ok_or(PublishError::NoHead)?;
    Ok(format!(
        "{before_head}{head}</head>{after_head}<div id=\"{ROOT_ID}\">{page}</div>{after_root}"
    ))
}

/// Returns `text` as a JSON string, safe inside an HTML `<script>` too.
pub(crate) fn json_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            // `<` and `>` escaped, a `</script>` in the text cannot end the element.
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Returns a JSON array of `items`, each already JSON.
pub(crate) fn json_array(items: impl Iterator<Item = String>) -> String {
    format!("[{}]", items.collect::<Vec<_>>().join(","))
}

/// LispM's mark, the rainbow λ, from the root, and its side in pixels.
pub(crate) const LOGO: (&str, u32) = ("assets/lispm-lambda.png", 1254);

/// GNU Emacs, what LispM is built on: its home, and the encyclopedia's page
/// that names it.
const EMACS: (&str, &str) = (
    "https://www.gnu.org/software/emacs/",
    "https://en.wikipedia.org/wiki/Emacs",
);

/// The encyclopedia's page on the Lisp Machine, whose ideas LispM carries:
/// named as what the page mentions, not as LispM, which it is not.
const LISP_MACHINE: &str = "https://en.wikipedia.org/wiki/Lisp_machine";

/// What LispM is about, as words to search it by.
pub const KEYWORDS: &str = "Emacs Lisp AI agent harness, Emacs AI agent harness, Emacs-native \
     agent runtime, Emacs agent harness, GNU Emacs AI coding agent, LispM, Lisp Machine, Emacs \
     Lisp tool use, Elisp agent, org-mode AI chat, MCP Emacs, Agent Client Protocol Emacs, \
     lispm-acp, Claude Code Emacs, Codex Emacs, Antigravity, Hermes, gptel, agent-shell, \
     macher-agent, anvil.el, FrontierHarness, Terminal-Bench, Common Lisp Emacs kernel, \
     lispm-kernel, lock-free CSP, Algebraic Agent, algebraic effects, effect handlers, effect \
     rows, Typed Plan IR, Algebraic Sandbox, Wave-Boundary Continuations, SBCL Prolog Emacs, \
     lispm-prolog, lispm-ui, lispm-characters, AI browser automation Emacs";

/// The JSON-LD nodes that every page names by id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Node {
    /// LispM, the organization behind the site, the app and the posts.
    Organization,
    /// The site.
    WebSite,
    /// LispM.app.
    Application,
}

impl Node {
    /// Returns the node's id: the site's address and a fragment.
    pub(crate) fn id(self) -> String {
        let fragment = match self {
            Node::Organization => "organization",
            Node::WebSite => "website",
            Node::Application => "app",
        };
        format!("{SITE}#{fragment}")
    }

    /// Returns a reference to the node, by its id.
    pub(crate) fn reference(self) -> String {
        format!("{{\"@id\":{}}}", json_string(&self.id()))
    }
}

/// Returns a JSON-LD document of `nodes`, each already JSON.
pub(crate) fn graph(nodes: impl Iterator<Item = String>) -> String {
    format!(
        "{{\"@context\":\"https://schema.org\",\"@graph\":{}}}",
        json_array(nodes)
    )
}

/// Returns LispM, the organization, as a schema.org Organization: its name
/// as people know it, LispMachineLab as GitHub does, its mark, and its
/// accounts.
pub(crate) fn organization() -> String {
    let (logo, side) = LOGO;
    format!(
        "{{\"@type\":\"Organization\",\"@id\":{},\"name\":\"LispM\",\
         \"alternateName\":\"LispMachineLab\",\"url\":{},\"logo\":{{\"@type\":\"ImageObject\",\
         \"url\":{},\"width\":{side},\"height\":{side}}},\"sameAs\":{}}}",
        json_string(&Node::Organization.id()),
        json_string(SITE),
        json_string(&format!("{SITE}{logo}")),
        json_array(
            [ORGANIZATION, X, RIST_INSTITUTE]
                .into_iter()
                .map(json_string)
        ),
    )
}

/// Returns the site as a schema.org WebSite.
pub(crate) fn website() -> String {
    format!(
        "{{\"@type\":\"WebSite\",\"@id\":{},\"name\":\"LispM\",\
         \"alternateName\":[\"LispM Emacs AI Agent Harness\",\"LispMachineLab\"],\"url\":{},\
         \"description\":{},\"inLanguage\":\"en\",\"publisher\":{}}}",
        json_string(&Node::WebSite.id()),
        json_string(SITE),
        json_string(DEFINITION),
        Node::Organization.reference(),
    )
}

/// Returns the id of `page`'s BreadcrumbList node.
pub(crate) fn breadcrumb_id(page: &str) -> String {
    format!("{page}#breadcrumb")
}

/// Returns `crumbs`, from the home page to `page`, as a schema.org
/// BreadcrumbList.
pub(crate) fn breadcrumb(page: &str, crumbs: &[(&str, &str)]) -> String {
    let items = crumbs.iter().enumerate().map(|(index, (name, url))| {
        format!(
            "{{\"@type\":\"ListItem\",\"position\":{},\"name\":{},\"item\":{}}}",
            index + 1,
            json_string(name),
            json_string(url),
        )
    });
    format!(
        "{{\"@type\":\"BreadcrumbList\",\"@id\":{},\"itemListElement\":{}}}",
        json_string(&breadcrumb_id(page)),
        json_array(items),
    )
}

/// Returns `selectors` as a schema.org SpeakableSpecification: the parts of
/// a page an answer engine or screen reader may read aloud as its summary.
pub(crate) fn speakable(selectors: &[&str]) -> String {
    format!(
        "{{\"@type\":\"SpeakableSpecification\",\"cssSelector\":{}}}",
        json_array(selectors.iter().copied().map(json_string)),
    )
}

/// Returns GNU Emacs as a schema.org SoftwareApplication.
fn emacs() -> String {
    let (home, encyclopedia) = EMACS;
    format!(
        "{{\"@type\":\"SoftwareApplication\",\"name\":\"GNU Emacs\",\"url\":{},\"sameAs\":{}}}",
        json_string(home),
        json_string(encyclopedia),
    )
}

/// Formats `items` as schema.org Question objects, each with its answer.
pub(crate) fn format_questions<'a>(items: impl Iterator<Item = &'a Question>) -> String {
    json_array(items.map(|question| {
        format!(
            "{{\"@type\":\"Question\",\"name\":{},\"acceptedAnswer\":{{\"@type\":\"Answer\",\
             \"text\":{}}}}}",
            json_string(question.question),
            json_string(question.answer),
        )
    }))
}

/// Returns all questions as schema.org Questions (used on `/qa/`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn questions() -> String {
    format_questions(QUESTIONS.iter())
}

/// Returns the core questions rendered visibly on `/` as schema.org Questions.
fn home_questions() -> String {
    format_questions(QUESTIONS.iter().take(HOME_QUESTION_COUNT))
}

/// Returns the unique screenshots and stills visibly rendered on the home page `/`:
/// the three classic desktop themes, the four Classic Lisp Machine stages, and the
/// pillar cards' screenshots.
pub(crate) fn home_illustrations() -> Vec<Illustration> {
    let mut list = Vec::new();
    let mut push_unique = |item: Illustration| {
        if !list
            .iter()
            .any(|existing: &Illustration| existing.media.still() == item.media.still())
        {
            list.push(item);
        }
    };
    for theme in &DESKTOP_THEMES {
        push_unique(Illustration {
            headline: theme.title,
            media: Media::Picture(theme.picture),
        });
    }
    for stage in &IDEA_STAGES {
        push_unique(Illustration {
            headline: stage.headline,
            media: stage.media,
        });
    }
    for card in &EXPLORE_CARDS {
        push_unique(Illustration {
            headline: card.title,
            media: Media::Picture(card.picture),
        });
    }
    list
}

/// Returns the home page as a schema.org WebPage, about LispM.app, that is
/// also a FAQPage for the core questions visibly rendered on `/`. It mentions
/// Emacs and the Lisp Machine, so LispM is known apart from the machines of
/// the 1970s that share its name, and names the screenshots and videos rendered on `/`.
fn home_page() -> String {
    format!(
        "{{\"@type\":[\"WebPage\",\"FAQPage\"],\"@id\":{site},\"url\":{site},\"name\":{},\
         \"description\":{},\"keywords\":{},\"inLanguage\":\"en\",\"isPartOf\":{},\"about\":{},\
         \"breadcrumb\":{{\"@id\":{}}},\"primaryImageOfPage\":{{\"@type\":\"ImageObject\",\
         \"url\":\"https://lispm.ai/assets/social/lispm-card.png\",\"width\":1200,\"height\":630}},\
         \"image\":{},\
         \"speakable\":{},\
         \"mentions\":[{},{{\"@type\":\"Thing\",\"name\":\"Lisp machine\",\"sameAs\":{}}}],\
         \"video\":{},\"mainEntity\":{}}}",
        json_string(TITLE),
        json_string(DESCRIPTION),
        json_string(KEYWORDS),
        Node::WebSite.reference(),
        Node::Application.reference(),
        json_string(&breadcrumb_id(SITE)),
        json_array(home_illustrations().into_iter().map(screenshot)),
        speakable(&[
            "h1",
            ".hero .subtitle",
            ".hero .summary",
            "#idea .lead",
            "#benchmark .lead",
            "#explore .lead",
            "#questions .answers",
        ]),
        emacs(),
        json_string(LISP_MACHINE),
        json_array(
            home_videos().map(|(_, clip)| format!("{{\"@id\":{}}}", json_string(&video_id(clip))))
        ),
        home_questions(),
        site = json_string(SITE),
    )
}

/// Returns the videos visibly rendered on the home page (`FILM` and `IDEA_STAGES`).
pub(crate) fn home_videos() -> impl Iterator<Item = (&'static str, Clip)> {
    std::iter::once((TAGLINE, FILM)).chain(
        IDEA_STAGES
            .iter()
            .filter_map(|stage| stage.media.clip().map(|clip| (stage.headline, clip))),
    )
}

/// Returns the videos visibly rendered in `stages` and `spotlights` on a subpage.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn stage_videos(
    stages: &'static [Stage],
    spotlights: &'static [Spotlight],
) -> Vec<(&'static str, Clip)> {
    stages
        .iter()
        .filter_map(|stage| stage.media.clip().map(|clip| (stage.headline, clip)))
        .chain(
            spotlights
                .iter()
                .filter_map(|spotlight| spotlight.clip.map(|clip| (spotlight.headline, clip))),
        )
        .collect()
}

/// Returns the id of `clip`'s VideoObject node: the video's address.
pub(crate) fn video_id(clip: Clip) -> String {
    format!("{SITE}{}", clip.video)
}

/// Returns a clip as a schema.org VideoObject, about LispM.app: named by the
/// headline it illustrates, its poster the thumbnail, dated the day it was
/// first published on the page.
pub(crate) fn video((headline, clip): (&str, Clip)) -> String {
    format!(
        "{{\"@type\":\"VideoObject\",\"@id\":{url},\"name\":{},\"description\":{},\
         \"thumbnailUrl\":{},\"contentUrl\":{url},\"encodingFormat\":\"video/mp4\",\
         \"uploadDate\":{},\"about\":{},\"publisher\":{}}}",
        json_string(headline),
        json_string(clip.description),
        json_string(&format!("{SITE}{}", clip.poster)),
        json_string(&clip.published.iso()),
        Node::Application.reference(),
        Node::Organization.reference(),
        url = json_string(&video_id(clip)),
    )
}

/// Returns a clip or a still beside the chapters as a schema.org
/// ImageObject: the still it shows first, a clip's poster or the picture,
/// named by the headline it illustrates, its caption what it shows, and its
/// dimensions in pixels.
pub(crate) fn screenshot(illustration: Illustration) -> String {
    let (width, height) = illustration.media.size();
    format!(
        "{{\"@type\":\"ImageObject\",\"url\":{},\"name\":{},\"caption\":{},\"width\":{width},\"height\":{height}}}",
        json_string(&format!("{SITE}{}", illustration.media.still())),
        json_string(illustration.headline),
        json_string(illustration.media.description()),
    )
}

/// Returns a project as a schema.org SoftwareSourceCode.
fn source_code(project: &Project) -> String {
    format!(
        "{{\"@type\":\"SoftwareSourceCode\",\"@id\":{repository},\"name\":{},\
         \"description\":{},\"codeRepository\":{repository},\"programmingLanguage\":{},\
         \"license\":{},\"runtimePlatform\":\"GNU Emacs\",\"publisher\":{}}}",
        json_string(project.name),
        json_string(project.description),
        json_array(
            project
                .languages
                .iter()
                .map(|language| json_string(language))
        ),
        json_string(LICENSE),
        Node::Organization.reference(),
        repository = json_string(project.repository),
    )
}

/// Returns the systems LispM runs on, each with its releases and processors.
fn operating_systems() -> String {
    Platform::ALL
        .iter()
        .map(|platform| format!("{}: {}", platform.name(), platform.requirements()))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Returns LispM as a schema.org SoftwareApplication: free, for the Mac and
/// GNU/Linux, installed by the line on the page, its screenshots the stills
/// beside the chapters. The film's poster, a title, is no screenshot.
pub(crate) fn application() -> String {
    format!(
        "{{\"@type\":\"SoftwareApplication\",\"@id\":{},\"name\":\"LispM\",\
         \"alternateName\":\"LispM Emacs AI Agent Harness\",\"url\":{},\
         \"description\":{},\"applicationCategory\":\"DeveloperApplication\",\
         \"operatingSystem\":{},\"downloadUrl\":{},\"installUrl\":{},\"screenshot\":{},\
         \"offers\":{{\"@type\":\"Offer\",\"price\":\"0\",\"priceCurrency\":\"USD\"}},\
         \"isAccessibleForFree\":true,\"license\":{},\"publisher\":{},\"isBasedOn\":{},\
         \"keywords\":{}}}",
        json_string(&Node::Application.id()),
        json_string(SITE),
        json_string(&format!("{DEFINITION} {DOWNLOAD_LEAD}")),
        json_string(&operating_systems()),
        json_string(&format!("{SITE}{INSTALLER}")),
        json_string(&format!("{SITE}{}", DOWNLOAD.trim_start_matches('/'))),
        json_array(illustrations().map(screenshot)),
        json_string(LICENSE),
        Node::Organization.reference(),
        emacs(),
        json_string(KEYWORDS),
    )
}

/// Returns the JSON-LD describing LispM, the site, the home page, LispM.app,
/// the projects it is made of and the videos visibly rendered on `/`.
pub fn json_ld() -> String {
    graph(
        [
            organization(),
            website(),
            breadcrumb(SITE, &[("LispM", SITE)]),
            home_page(),
            application(),
        ]
        .into_iter()
        .chain(PROJECTS.iter().map(source_code))
        .chain(home_videos().map(video)),
    )
}

/// Returns what prerender puts before `</head>`: the JSON-LD.
pub fn head() -> String {
    format!(
        "<script type=\"application/ld+json\">{}</script>",
        json_ld()
    )
}

/// Returns `points` as a Markdown list.
fn markdown_points(points: &[Point]) -> String {
    points
        .iter()
        .map(|point| {
            format!(
                "- **{}**: {}\n",
                point.title.trim_end_matches('.'),
                point.text
            )
        })
        .collect()
}

/// Returns a chapter as a Markdown section.
fn markdown_chapter(chapter: &Chapter) -> String {
    let mut out = format!(
        "## {}: {}\n\n{}\n\n",
        chapter.eyebrow, chapter.headline, chapter.lead
    );
    if chapter.anchor == Anchor::Desktop {
        out.push_str("### The Three Desktops\n\n");
        for theme in &DESKTOP_THEMES {
            let _ = writeln!(
                out,
                "#### [{} — {}]({SITE}{})\n\n{}\n\nSetting: `{}`\n",
                theme.eyebrow,
                theme.title,
                theme.path.trim_start_matches('/'),
                theme.lead,
                theme.setting
            );
            for item in theme.highlights {
                let _ = writeln!(out, "- {item}");
            }
            out.push('\n');
            for faq in theme.faqs {
                let _ = writeln!(out, "- **{}** {}", faq.question, faq.answer);
            }
            out.push('\n');
        }
    }
    for stage in chapter.stages {
        let _ = writeln!(out, "- **{}** {}", stage.headline, stage.text);
    }
    if !chapter.stages.is_empty() {
        out.push('\n');
    }
    for spotlight in chapter.spotlights {
        let _ = writeln!(out, "### {}\n\n{}\n", spotlight.headline, spotlight.text);
        if !spotlight.points.is_empty() {
            out.push_str(&markdown_points(spotlight.points));
            out.push('\n');
        }
    }
    out.push_str(&markdown_points(chapter.points));
    let _ = writeln!(out, "\nCode: {}\n", chapter.repository);
    out
}

/// Returns LispM Browser's dedicated page as a Markdown section for llms.txt:
/// its URL, summary, keywords, video walkthroughs, feature points and FAQs.
fn markdown_browser() -> String {
    let mut out = format!(
        "## [LispM Browser]({SITE}{})\n\n{BROWSER_DESCRIPTION}\n\nKeywords: {BROWSER_KEYWORDS}\n\n",
        BROWSER.trim_start_matches('/'),
    );
    for stage in &BROWSER_STAGES {
        let _ = writeln!(out, "- **{}** {}", stage.headline, stage.text);
    }
    out.push('\n');
    out.push_str(&markdown_points(&BROWSER_POINTS));
    out.push('\n');
    for faq in &BROWSER_FAQS {
        let _ = writeln!(out, "- **{}** {}", faq.question, faq.answer);
    }
    out.push_str("\nCode: https://github.com/LispMachineLab/lispm-browser\n\n");
    out
}

/// Returns how to install the projects that stand on their own in your
/// own Emacs, as a Markdown section.
fn markdown_own_emacs() -> String {
    let mut out = format!("## {OWN_EMACS_HEADLINE}\n\n{OWN_EMACS}\n\n");
    for project in &PROJECTS {
        if let Some(install) = project.install {
            let _ = write!(
                out,
                "### {}\n\n{}\n\n```{}\n{}\n```\n\nRepository: {}\n\n",
                project.name,
                install.audience,
                install.snippet.language.fence(),
                install.snippet.code,
                project.repository,
            );
        }
    }
    out
}

/// Returns the projects LispM is made of, as a Markdown list.
fn markdown_projects() -> String {
    let mut out = String::from("## The projects\n\n");
    for project in &PROJECTS {
        let _ = writeln!(
            out,
            "- [{}]({}): {}",
            project.name, project.repository, project.description
        );
    }
    out.push('\n');
    out
}

/// Returns how to install LispM, as a Markdown section.
fn markdown_download() -> String {
    let mut out = format!("## Download LispM\n\n{DOWNLOAD_LEAD} {REQUIREMENTS}\n\n");
    for platform in Platform::ALL {
        let _ = writeln!(
            out,
            "- **{}**: {}",
            platform.name(),
            platform.requirements()
        );
    }
    out.push('\n');
    for (number, step) in DOWNLOAD_STEPS.iter().enumerate() {
        let _ = write!(out, "{}. **{}**", number + 1, step.title);
        if !step.text.is_empty() {
            let _ = write!(out, " {}", step.text);
        }
        out.push('\n');
        if let Some(snippet) = step.snippet {
            let _ = writeln!(
                out,
                "\n   ```{}\n   {}\n   ```\n",
                snippet.language.fence(),
                snippet.code
            );
        }
        if let Some((label, snippet)) = step.alt {
            let _ = writeln!(
                out,
                "   {label}\n\n   ```{}\n   {}\n   ```\n",
                snippet.language.fence(),
                snippet.code
            );
        }
    }
    let _ = write!(
        out,
        "\nThe line runs [install.sh]({INSTALLER_SOURCE}) (or [install.ps1]({INSTALLER_WINDOWS_SOURCE}) on Windows), which{INSTALLER_DOES}"
    );
    for platform in Platform::ALL {
        let _ = write!(out, " {}", platform.installer());
    }
    let _ = writeln!(
        out,
        " {INSTALLER_UPDATES} To uninstall, see [LispM Desktop's installation guide]({INSTALLATION}).\n"
    );
    let _ = writeln!(
        out,
        "### {EXPERIMENTAL_HEADLINE}\n\n{EXPERIMENTAL}\n\n```{}\n{}\n```\n\n{EXPERIMENTAL_BACK} `{INSTALL_BACK}`\n",
        INSTALL_EXPERIMENTAL.language.fence(),
        INSTALL_EXPERIMENTAL.code
    );
    out
}

/// Returns the questions as a Markdown section, each answered.
fn markdown_questions() -> String {
    let mut out = format!("## {QUESTIONS_HEADLINE}\n\n");
    for question in &QUESTIONS {
        let _ = write!(out, "### {}\n\n{}\n\n", question.question, question.answer);
    }
    out
}

/// Writes `clip` under `headline` into `out`, as Markdown: its poster,
/// described, linking to its video.
fn markdown_clip(out: &mut String, headline: &str, clip: Clip) {
    let _ = write!(
        out,
        "### {headline}\n\n[![{}]({SITE}{})]({SITE}{})\n\n",
        clip.description, clip.poster, clip.video
    );
}

/// Returns what LispM looks like, as a Markdown section: the film, then every
/// clip and still beside the chapters, each under the headline it
/// illustrates.
fn markdown_screenshots() -> String {
    let mut out = String::from(
        "## Screenshots\n\nWhat LispM looks like: the film, then every clip and still on the page, \
         each under the headline it shows beside. A clip is its poster, linking to the video.\n\n",
    );
    markdown_clip(&mut out, TAGLINE, FILM);
    for illustration in illustrations() {
        match illustration.media {
            Media::Loop(clip) => markdown_clip(&mut out, illustration.headline, clip),
            Media::Picture(picture) => {
                let _ = write!(
                    out,
                    "### {}\n\n![{}]({SITE}{})\n\n",
                    illustration.headline, picture.description, picture.image
                );
            }
        }
    }
    out
}

/// Returns the FrontierHarness 1.0 30-task evaluation summary and table
/// as a Markdown section for llms.txt.
fn markdown_benchmark() -> String {
    let mut out = format!("## {BENCHMARK_EYEBROW}: {BENCHMARK_HEADLINE}\n\n{BENCHMARK_LEAD}\n\n");
    for stat in &BENCHMARK_STATS {
        let _ = writeln!(
            out,
            "- **{}**: {} ({})",
            stat.label, stat.value, stat.detail
        );
    }
    out.push_str(
        "\n| Harness | Pass Rate | Median Cost / Pass | Effective Cost / Pass | Warm Cache Hit | Median Time |\n\
         | --- | --- | --- | --- | --- | --- |\n",
    );
    for row in &BENCHMARK_ROWS {
        let _ = writeln!(
            out,
            "| {} | {} ({}) | {} | {} | {} | {} |",
            row.harness,
            row.pass_rate,
            row.passed,
            row.median_cost,
            row.effective_cost,
            row.cache_hit,
            row.median_time
        );
    }
    out.push('\n');
    out
}

/// Returns llms.txt: the page as Markdown, after llmstxt.org. What LispM
/// is comes first, then the questions people ask, then how to get it.
pub fn llms_txt() -> String {
    let mut out = format!("# LispM\n\n> {DEFINITION}\n\n{TAGLINE}\n\nKeywords: {KEYWORDS}\n\n");
    out.push_str(&markdown_questions());
    out.push_str(&markdown_download());
    let _ = write!(out, "## {IDEA_HEADLINE}\n\n{IDEA}\n\n");
    for stage in &IDEA_STAGES {
        let _ = writeln!(out, "- **{}** {}", stage.headline, stage.text);
    }
    out.push('\n');
    out.push_str(&markdown_points(&IDEA_POINTS));
    out.push('\n');
    out.push_str(&markdown_benchmark());
    for chapter in &CHAPTERS {
        out.push_str(&markdown_chapter(chapter));
    }
    out.push_str(&markdown_browser());
    out.push_str(&markdown_own_emacs());
    out.push_str(&markdown_projects());
    out.push_str(&markdown_screenshots());
    let _ = writeln!(
        out,
        "## Links\n\n\
         - [LispM Agent]({SITE}agent/)\n\
         - [LispM Desktop]({SITE}desktop/)\n\
         - [Symbolics Open Genera 2.0 Mode]({SITE}desktop/genera/)\n\
         - [Mac OS 9 Platinum & Dracula Mode]({SITE}desktop/platinum/)\n\
         - [Windows 3.2 Workstation Mode]({SITE}desktop/win3/)\n\
         - [LispM Browser]({SITE}browser/)\n\
         - [LispM App Store]({SITE}apps/)\n\
         - [LispM Remote]({SITE}lispm-remote/)\n\
         - [Download LispM]({SITE}download/)\n\
         - [Questions & Answers]({SITE}qa/)\n\
         - [LispMachineLab on GitHub]({ORGANIZATION})\n\
         - [LispM on X]({X})\n\
         - [Ryan Institute of Science and Technology (RIST)]({RIST_INSTITUTE})\n\
         - [The film]({SITE}{}): {}\n\
         - [Model servers for LispM Agent]({BACKENDS})\n\n\
         LispM's projects are all free software, under the GNU Affero General Public License, version 3 or later. {CREDITS}",
        FILM.video, FILM.description,
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::INSTALL;

    const INDEX: &str =
        "<html><head><title>t</title></head><body><div id=\"app\"></div></body></html>";

    #[test]
    fn insert_page_fills_the_root_and_the_head() {
        let html = insert_page(INDEX, "<main>page</main>", "<script>x</script>");
        assert_eq!(
            html.as_deref(),
            Ok(
                "<html><head><title>t</title><script>x</script></head><body><div id=\"app\"><main>page</main></div></body></html>"
            )
        );
    }

    #[test]
    fn insert_page_needs_an_empty_root_and_a_head() {
        assert_eq!(
            insert_page("<head></head><body></body>", "", ""),
            Err(PublishError::NoRoot)
        );
        assert_eq!(
            insert_page("<div id=\"app\"></div>", "", ""),
            Err(PublishError::NoHead)
        );
        let rendered = insert_page(INDEX, "x", "").unwrap_or_default();
        assert_eq!(insert_page(&rendered, "x", ""), Err(PublishError::NoRoot));
    }

    #[test]
    fn json_strings_cannot_end_a_script() {
        assert_eq!(json_string("a \"b\" \\ c"), "\"a \\\"b\\\" \\\\ c\"");
        assert_eq!(json_string("</script>"), "\"\\u003c/script\\u003e\"");
        assert_eq!(json_string("a\nb\u{1}"), "\"a\\nb\\u0001\"");
    }

    #[test]
    fn the_json_ld_names_every_project_and_no_script_ends_in_it() {
        let ld = json_ld();
        assert!(ld.starts_with("{\"@context\":\"https://schema.org\",\"@graph\":[{"));
        for project in PROJECTS {
            assert!(
                ld.contains(&format!("\"@id\":{}", json_string(project.repository))),
                "{}",
                project.name
            );
        }
        assert!(ld.contains("\"downloadUrl\":\"https://lispm.ai/install.sh\""));
        assert!(ld.contains("\"installUrl\":\"https://lispm.ai/download/\""));
        assert!(ld.contains("\"price\":\"0\""));
        assert!(
            ld.contains("\"isBasedOn\":{\"@type\":\"SoftwareApplication\",\"name\":\"GNU Emacs\"")
        );
        assert!(ld.contains("\"@type\":[\"WebPage\",\"FAQPage\"]"));
        assert_eq!(
            ld.matches("\"@type\":\"Question\"").count(),
            HOME_QUESTION_COUNT
        );
        for platform in Platform::ALL {
            assert!(ld.contains(platform.requirements()), "{}", platform.name());
        }
        assert!(ld.contains(&format!(
            "\"sameAs\":[{},{},{}]",
            json_string(ORGANIZATION),
            json_string(X),
            json_string(RIST_INSTITUTE),
        )));
        assert!(!head().trim_end_matches("</script>").contains("</script"));
        assert_eq!(ld.matches('{').count(), ld.matches('}').count());
        assert_eq!(ld.matches('[').count(), ld.matches(']').count());
    }

    #[test]
    fn the_json_ld_shows_lispm_in_its_screenshots_and_videos() {
        let ld = json_ld();
        let url = |path: &str| json_string(&format!("{SITE}{path}"));
        for illustration in illustrations() {
            assert!(
                ld.contains(&format!(
                    "{{\"@type\":\"ImageObject\",\"url\":{},\"name\":{}",
                    url(illustration.media.still()),
                    json_string(illustration.headline)
                )),
                "{}",
                illustration.headline
            );
        }
        assert!(
            !ld.contains(&format!("\"url\":{}", url(FILM.poster))),
            "the film's title is no screenshot"
        );
        for (headline, clip) in home_videos() {
            let id = json_string(&video_id(clip));
            assert_eq!(
                ld.matches(&format!("{{\"@type\":\"VideoObject\",\"@id\":{id},"))
                    .count(),
                1,
                "{headline}"
            );
            assert_eq!(
                ld.matches(&format!("{{\"@id\":{id}}}")).count(),
                1,
                "{headline}"
            );
            assert!(ld.contains(&format!(
                "\"thumbnailUrl\":{},\"contentUrl\":{id},\"encodingFormat\":\"video/mp4\",\
                 \"uploadDate\":{}",
                url(clip.poster),
                json_string(&clip.published.iso())
            )));
        }
    }

    #[test]
    fn every_node_named_is_in_the_graph_once() {
        let ld = json_ld();
        for node in [Node::Organization, Node::WebSite, Node::Application] {
            let id = format!("\"@id\":{}", json_string(&node.id()));
            let named = ld.matches(&format!("{id}}}")).count();
            let defined = ld.matches(&format!("{id},")).count();
            assert_eq!(defined, 1, "{} is defined once", node.id());
            assert!(named > 0, "{} is named", node.id());
        }
        let crumbs = format!("\"@id\":{}", json_string(&breadcrumb_id(SITE)));
        assert_eq!(ld.matches(&format!("{crumbs},")).count(), 1);
        assert_eq!(ld.matches(&format!("{crumbs}}}")).count(), 1);
        assert!(ld.contains("\"@type\":\"SpeakableSpecification\""));
        assert_eq!(Node::Organization.id(), "https://lispm.ai/#organization");
    }

    #[test]
    fn robots_txt_welcomes_search_and_ai_crawlers_with_content_signals() {
        let robots =
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/static/robots.txt"))
                .unwrap_or_default();
        assert!(robots.contains(
            "Content-Signal: search=yes, ai-input=yes, ai-retrieval=yes, ai-train=yes\n"
        ));
        for agent in [
            "Googlebot",
            "bingbot",
            "OAI-SearchBot",
            "GPTBot",
            "ClaudeBot",
            "PerplexityBot",
            "Google-Extended",
            "Applebot-Extended",
            "*",
        ] {
            assert!(
                robots.contains(&format!("User-agent: {agent}\n")),
                "{agent}"
            );
        }
        assert!(robots.contains("Allow: /\n"));
        assert!(robots.contains(&format!("Sitemap: {SITE}sitemap.xml")));
    }

    #[test]
    fn the_index_has_the_title_and_description_search_engines_show() {
        let index = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/index.html"))
            .unwrap_or_default();
        assert!(index.contains(&format!("<title>{TITLE}</title>")));
        assert!(index.contains(&format!("name=\"description\" content=\"{DESCRIPTION}\"")));
        assert!(index.contains(&format!("name=\"keywords\" content=\"{KEYWORDS}\"")));
        assert!(
            index.contains("<link rel=\"alternate\" hreflang=\"en\" href=\"https://lispm.ai/\" />")
        );
        assert!(index.contains(
            "<link rel=\"alternate\" hreflang=\"x-default\" href=\"https://lispm.ai/\" />"
        ));
        assert!(index.contains("<link rel=\"llms-txt\" href=\"https://lispm.ai/llms.txt\" />"));
        assert!(
            index
                .contains("<link rel=\"llms-full-txt\" href=\"https://lispm.ai/llms-full.txt\" />")
        );
        assert!(index.contains(
            "<link rel=\"sitemap\" type=\"application/xml\" href=\"https://lispm.ai/sitemap.xml\" />"
        ));
        for text in [TITLE, DESCRIPTION, KEYWORDS] {
            assert!(
                !text.contains(['"', '&', '<', '>']),
                "{text} needs no escaping"
            );
        }
    }

    #[test]
    fn llms_txt_tells_every_chapter_and_project_and_how_to_install_them() {
        let text = llms_txt();
        assert!(text.starts_with("# LispM\n\n> "));
        for chapter in CHAPTERS {
            assert!(text.contains(chapter.headline), "{}", chapter.eyebrow);
        }
        for project in PROJECTS {
            assert!(text.contains(project.repository), "{}", project.name);
            if let Some(install) = project.install {
                assert!(text.contains(install.snippet.code), "{}", project.name);
            }
        }
        assert!(text.contains("Focus Mode, a Lisp Machine's console."));
        assert!(text.contains("Chrome extensions, inside Emacs."));
        assert!(text.contains(INSTALL_EXPERIMENTAL.code));
        for platform in Platform::ALL {
            assert!(
                text.contains(platform.requirements()),
                "{}",
                platform.name()
            );
            assert!(text.contains(platform.installer()), "{}", platform.name());
        }
        assert!(text.starts_with(&format!("# LispM\n\n> {DEFINITION}\n")));
        for question in QUESTIONS {
            assert!(text.contains(&format!("### {}\n\n{}", question.question, question.answer)));
        }
        let download = text.find(INSTALL.code).unwrap_or(usize::MAX);
        let idea = text.find(IDEA_HEADLINE).unwrap_or(0);
        assert!(download < idea, "the download comes first");
        assert!(text.ends_with('\n'));
    }

    #[test]
    fn llms_txt_shows_every_still_under_its_headline() {
        let text = llms_txt();
        let section = text
            .split_once("## Screenshots\n\n")
            .map(|(_, rest)| rest)
            .unwrap_or_default();
        assert!(section.contains(&format!(
            "### {TAGLINE}\n\n[![{}]({SITE}{})]({SITE}{})\n\n",
            FILM.description, FILM.poster, FILM.video
        )));
        for illustration in illustrations() {
            let media = illustration.media;
            let image = format!("![{}]({SITE}{})", media.description(), media.still());
            let shown = match media.clip() {
                Some(clip) => format!("[{image}]({SITE}{})", clip.video),
                None => image,
            };
            assert!(
                section.contains(&format!("### {}\n\n{shown}\n\n", illustration.headline)),
                "{}",
                illustration.headline
            );
            assert!(
                !media.description().contains(['[', ']']),
                "{} needs no escaping",
                illustration.headline
            );
        }
    }
}
