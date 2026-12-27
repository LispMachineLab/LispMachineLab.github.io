//! The blog's pages: the list of posts, and each post; and the page shown
//! at addresses not on the site. Prerender draws them at build time, under
//! the home page's navigation bar and over its footer; they hold no state,
//! and no WebAssembly runs on them.

use yew::prelude::*;

use crate::blog::{HEADLINE, LEAD, POSTS, Picture, Post, markdown, size};
use crate::content::{
    AGENTS_POINTS, AGENTS_SPOTLIGHTS, AGENTS_STAGES, BLOG, BROWSER, BROWSER_FAQS, BROWSER_POINTS,
    BROWSER_STAGES, DESKTOP, DESKTOP_POINTS, DESKTOP_SPOTLIGHTS, DESKTOP_STAGES, DESKTOP_THEMES,
    DOWNLOAD, DesktopTheme, IDEA_POINTS, IDEA_STAGES, Media, QUESTIONS, QUESTIONS_HEADLINE,
    QUESTIONS_LEAD, REMOTE_POINTS, REMOTE_STAGES, STORE_POINTS, STORE_STAGES, Stage,
};

use super::page::{Place, benchmark, footer, navigation, outward, points};

/// The properties of a [`PostPage`].
#[derive(Properties, PartialEq)]
pub struct PostProps {
    /// The post.
    pub post: &'static Post,
}

/// Returns what shows beside a step of LispM Desktop's story on `/desktop/`,
/// with root-relative asset paths so it plays without WebAssembly.
fn desktop_media(media: Media) -> Html {
    match media {
        Media::Loop(clip) => {
            let (width, height) = clip.poster_size();
            let poster = format!("/{}", clip.poster);
            html! {
                <video
                    class="clip"
                    src={format!("/{}", clip.video)}
                    poster={poster.clone()}
                    autoplay=true
                    muted=true
                    loop=true
                    playsinline=true
                    controls=true
                    preload="metadata"
                    aria-label={clip.description}
                >
                    <img
                        class="still"
                        src={poster}
                        alt={clip.description}
                        width={width.to_string()}
                        height={height.to_string()}
                        loading="lazy"
                        decoding="async"
                    />
                </video>
            }
        }
        Media::Picture(picture) => html! {
            <img
                class="still"
                src={format!("/{}", picture.image)}
                alt={picture.description}
                width={picture.width.to_string()}
                height={picture.height.to_string()}
                loading="lazy"
                decoding="async"
            />
        },
    }
}

/// Returns a sequence of story steps with root-relative media paths.
fn subpage_stages(stages: &'static [Stage]) -> Html {
    html! {
        { for stages.iter().map(|stage| html! {
            <div class="story">
                <div class="words">
                    <h3>{ stage.headline }</h3>
                    <p>{ stage.text }</p>
                </div>
                <div class="screen">{ desktop_media(stage.media) }</div>
            </div>
        }) }
    }
}

/// LispM Agent's own page: org-document conversations, Elisp tools, TODO
/// approvals, git-backed memory, multi-agent collaboration with Claude Code
/// and Codex, LispM Office and Characters (@Ada).
#[function_component(Agent)]
pub fn agent() -> Html {
    html! {
        <>
            { navigation(Place::Agent) }
            <main class="desktop-page">
                <header class="blog-head">
                    <p class="eyebrow">{ "LispM Agent" }</p>
                    <h1>{ "An AI agent harness inside GNU Emacs." }</h1>
                    <p class="lead">
                        { "LispM Agent is an open-source Emacs AI agent harness laid out like \
                           Claude Code's chat. Underneath, the conversation is an org document \
                           that serves as model context, its tools are Elisp and MCP functions, \
                           its approvals are TODO entries, and it evaluates live Lisp inside GNU \
                           Emacs." }
                    </p>
                </header>
                <section class="section chapter" id="agent">
                    { points(&IDEA_POINTS) }
                    { subpage_stages(&AGENTS_STAGES) }
                    { for AGENTS_SPOTLIGHTS.iter().map(|spotlight| html! {
                        <div class="spotlight">
                            <h3>{ spotlight.headline }</h3>
                            <p>{ spotlight.text }</p>
                            { spotlight.clip.map(|clip| html! {
                                <div class="screen">{ desktop_media(Media::Loop(clip)) }</div>
                            }).unwrap_or_default() }
                        </div>
                    }) }
                    { points(&AGENTS_POINTS) }
                    <div class="actions">
                        <a class="button primary" href={DOWNLOAD}>
                            { "Download LispM" }
                        </a>
                        { outward("https://github.com/LispMachineLab/lispm-agent", "button", "View on GitHub") }
                    </div>
                </section>
                { benchmark() }
            </main>
            { footer(Place::Agent) }
        </>
    }
}

/// LispM Desktop's own page: the three classic workstation desktops, followed
/// by its workspaces, LispM Browser, Chrome extensions, Focus Mode and Control Panels.
#[function_component(Desktop)]
pub fn desktop() -> Html {
    html! {
        <>
            { navigation(Place::Desktop) }
            <main class="desktop-page">
                <header class="blog-head">
                    <p class="eyebrow">{ "LispM Desktop" }</p>
                    <h1>{ "Three classic desktops, one workspace for agents." }</h1>
                    <p class="lead">
                        { "LispM Desktop turns GNU Emacs into a complete AI agent workstation in \
                           seven languages, ready from the first start. Switch at any time \
                           between Symbolics Open Genera 2.0, Mac OS 9 Platinum & Dracula, and \
                           Windows 3.2, with your files, coding agents, LispM Browser and \
                           Alacritty terminals in one place." }
                    </p>
                </header>
                <section class="section desktop-themes" id="themes">
                    <p class="eyebrow">{ "Three Desktops" }</p>
                    <h2>{ "Different systems, different interactions, all LispM." }</h2>
                    <p class="lead">
                        { "At first start, or at any time in Control Panels → Appearance, switch \
                           LispM Desktop between three classic workstation interfaces." }
                    </p>
                    <ul class="theme-cards">
                        { for DESKTOP_THEMES.iter().map(|theme| html! {
                            <li class="theme-card" id={theme.key}>
                                <a class="theme-media" href={theme.path}>
                                    <img
                                        class="theme-preview"
                                        src={format!("/{}", theme.picture.image)}
                                        alt={theme.picture.description}
                                        width={theme.picture.width.to_string()}
                                        height={theme.picture.height.to_string()}
                                        loading="lazy"
                                        decoding="async"
                                    />
                                </a>
                                <div class="theme-body">
                                    <p class="eyebrow">{ theme.eyebrow }</p>
                                    <h3><a href={theme.path}>{ theme.title }</a></h3>
                                    <p>{ theme.description }</p>
                                    <ul class="theme-highlights">
                                        { for theme.highlights.iter().map(|item| html! {
                                            <li>{ *item }</li>
                                        }) }
                                    </ul>
                                    <code class="theme-setting">{ theme.setting }</code>
                                    <a class="theme-more" href={theme.path}>
                                        { "Watch demos & details →" }
                                    </a>
                                </div>
                            </li>
                        }) }
                    </ul>
                    { subpage_stages(&IDEA_STAGES) }
                </section>
                <section class="section chapter" id="workspaces">
                    <p class="eyebrow">{ "Workspaces & Browser" }</p>
                    <h2>{ "A Finder, an editor, a WebKit browser and Chrome extensions." }</h2>
                    <p class="lead">
                        { "In LispM Desktop, each project gets its own workspace with files, AI \
                           agents, LispM Office pixel desks and shells alongside LispM Browser." }
                    </p>
                    { subpage_stages(&DESKTOP_STAGES) }
                    { for DESKTOP_SPOTLIGHTS.iter().map(|spotlight| html! {
                        <div class="spotlight">
                            <h3>{ spotlight.headline }</h3>
                            <p>{ spotlight.text }</p>
                            { spotlight.clip.map(|clip| html! {
                                <div class="screen">{ desktop_media(Media::Loop(clip)) }</div>
                            }).unwrap_or_default() }
                        </div>
                    }) }
                    { points(&DESKTOP_POINTS) }
                    <div class="actions">
                        <a class="button primary" href={DOWNLOAD}>
                            { "Download LispM" }
                        </a>
                        <a class="button" href={BROWSER}>
                            { "LispM Browser" }
                        </a>
                        { outward("https://github.com/LispMachineLab/lispm-desktop", "button", "View on GitHub") }
                    </div>
                </section>
            </main>
            { footer(Place::Desktop) }
        </>
    }
}

/// The properties of a [`DesktopMode`] subpage.
#[derive(Properties, PartialEq)]
pub struct DesktopModeProps {
    /// The classic workstation desktop mode to present.
    pub theme: &'static DesktopTheme,
}

/// A dedicated subpage for one of LispM Desktop's three classic interaction modes
/// (`/desktop/genera/`, `/desktop/platinum/`, `/desktop/win3/`), with video
/// walkthroughs, text introduction, interface highlights, and Elisp configuration.
#[function_component(DesktopMode)]
pub fn desktop_mode(props: &DesktopModeProps) -> Html {
    let theme = props.theme;
    html! {
        <>
            { navigation(Place::Desktop) }
            <main class="desktop-page mode-page">
                <header class="blog-head">
                    <a class="eyebrow" href={DESKTOP}>
                        { format!("LispM Desktop · {}", theme.eyebrow) }
                    </a>
                    <h1>{ theme.title }</h1>
                    <p class="lead">{ theme.lead }</p>
                    <nav class="mode-switcher" aria-label="LispM Desktop interaction modes">
                        { for DESKTOP_THEMES.iter().map(|item| html! {
                            <a
                                class="mode-pill"
                                href={item.path}
                                aria-current={(item.key == theme.key).then_some("page")}
                            >
                                { item.title }
                            </a>
                        }) }
                    </nav>
                </header>
                <section class="section mode-hero" id="overview">
                    <div class="screen">
                        { desktop_media(Media::Picture(theme.picture)) }
                    </div>
                    <div class="mode-config">
                        <div class="mode-config-head">
                            <h2>{ "Enable this interaction mode" }</h2>
                            <p>
                                { "Select this mode in LispM at first start, switch live in \
                                   Control Panels → Appearance, or add one line to your Emacs \
                                   init file:" }
                            </p>
                        </div>
                        <code class="theme-setting">{ theme.setting }</code>
                    </div>
                </section>
                <section class="section chapter" id="walkthrough">
                    <p class="eyebrow">{ "Video Walkthrough" }</p>
                    <h2>{ "See it in action." }</h2>
                    <p class="lead">{ theme.description }</p>
                    { subpage_stages(theme.stages) }
                </section>
                <section class="section chapter" id="details">
                    <p class="eyebrow">{ "Interaction Model" }</p>
                    <h2>{ "How this workstation works." }</h2>
                    <ul class="mode-highlights">
                        { for theme.highlights.iter().map(|item| html! {
                            <li>{ *item }</li>
                        }) }
                    </ul>
                    { points(theme.points) }
                </section>
                <section class="section questions" id="faq">
                    <p class="eyebrow">{ "FAQ" }</p>
                    <h2>{ format!("{} questions, answered.", theme.title) }</h2>
                    <ul class="answers">
                        { for theme.faqs.iter().map(|question| html! {
                            <li>
                                <h3>{ question.question }</h3>
                                <p>{ question.answer }</p>
                            </li>
                        }) }
                    </ul>
                </section>
                <section class="section chapter" id="other-modes">
                    <p class="eyebrow">{ "Other Modes" }</p>
                    <h2>{ "Switch desktops at any time." }</h2>
                    <ul class="theme-cards other-modes-grid">
                        { for DESKTOP_THEMES.iter().filter(|item| item.key != theme.key).map(|item| html! {
                            <li class="theme-card">
                                <a class="theme-media" href={item.path}>
                                    <img
                                        class="theme-preview"
                                        src={format!("/{}", item.picture.image)}
                                        alt={item.picture.description}
                                        width={item.picture.width.to_string()}
                                        height={item.picture.height.to_string()}
                                        loading="lazy"
                                        decoding="async"
                                    />
                                </a>
                                <div class="theme-body">
                                    <span class="eyebrow">{ item.eyebrow }</span>
                                    <h3><a href={item.path}>{ item.title }</a></h3>
                                    <p>{ item.description }</p>
                                    <a class="theme-more" href={item.path}>
                                        { "Watch demos & details →" }
                                    </a>
                                </div>
                            </li>
                        }) }
                    </ul>
                    <div class="actions">
                        <a class="button primary" href={DOWNLOAD}>
                            { "Download LispM" }
                        </a>
                        <a class="button" href={DESKTOP}>
                            { "All LispM Desktop features" }
                        </a>
                        { outward("https://github.com/LispMachineLab/lispm-desktop", "button", "View on GitHub") }
                    </div>
                </section>
            </main>
            { footer(Place::Desktop) }
        </>
    }
}

/// LispM Browser's own page: WebKit browsing inside GNU Emacs, Vimium-style
/// keyboard hints, Chrome Web Store extensions on macOS 15.4+, proxy support,
/// standalone installation and FAQ.
#[function_component(Browser)]
pub fn browser() -> Html {
    html! {
        <>
            { navigation(Place::Browser) }
            <main class="desktop-page">
                <header class="blog-head">
                    <p class="eyebrow">{ "LispM Browser" }</p>
                    <h1>{ "A WebKit browser inside GNU Emacs." }</h1>
                    <p class="lead">
                        { "LispM Browser brings a native WebKit browser into GNU Emacs via xwidgets: \
                           tabs, history, bookmark.el bookmarks, Vimium-style keyboard hints, a \
                           dedicated proxy, and Chrome Web Store extensions on macOS 15.4+." }
                    </p>
                </header>
                <section class="section chapter" id="browser">
                    { subpage_stages(&BROWSER_STAGES) }
                    <div class="mode-config">
                        <div class="mode-config-head">
                            <h2>{ "Install standalone in your own GNU Emacs" }</h2>
                            <p>
                                { "LispM Browser is fully decoupled with zero dependencies on \
                                   LispM Desktop or LispM Agent. Requires GNU Emacs 30.1+ built \
                                   with xwidgets (macOS NS or Linux WebKitGTK; Chrome extensions \
                                   require macOS 15.4+ and Swift), or install LispM for a prebuilt \
                                   GNU Emacs 31.1 with xwidgets." }
                            </p>
                        </div>
                        <div class="mode-config-code">
                            <code class="theme-setting">
                                { "(use-package lispm-browser :vc (:url \"https://github.com/LispMachineLab/lispm-browser\" :rev :newest) :config (lispm-browser-setup))" }
                            </code>
                            <p class="mode-config-links">
                                { "Standalone releases: " }
                                { outward("https://github.com/LispMachineLab/lispm-browser/releases", "", "github.com/LispMachineLab/lispm-browser/releases") }
                            </p>
                        </div>
                    </div>
                    { points(&BROWSER_POINTS) }
                </section>
                <section class="section questions" id="faq">
                    <p class="eyebrow">{ "FAQ" }</p>
                    <h2>{ "LispM Browser questions, answered." }</h2>
                    <ul class="answers">
                        { for BROWSER_FAQS.iter().map(|question| html! {
                            <li>
                                <h3>{ question.question }</h3>
                                <p>{ question.answer }</p>
                            </li>
                        }) }
                    </ul>
                    <div class="actions">
                        <a class="button primary" href={DOWNLOAD}>
                            { "Download LispM" }
                        </a>
                        { outward("https://github.com/LispMachineLab/lispm-browser/releases", "button", "Standalone Releases") }
                        <a class="button" href={DESKTOP}>
                            { "LispM Desktop" }
                        </a>
                        { outward("https://github.com/LispMachineLab/lispm-browser", "button", "View on GitHub") }
                    </div>
                </section>
            </main>
            { footer(Place::Browser) }
        </>
    }
}

/// The LispM App Store's own page: apps, skills, LispM Office, AI harnesses,
/// classic AI programs and games.
#[function_component(Apps)]
pub fn apps() -> Html {
    html! {
        <>
            { navigation(Place::Apps) }
            <main class="desktop-page">
                <header class="blog-head">
                    <p class="eyebrow">{ "LispM App Store" }</p>
                    <h1>{ "Apps your agents can drive." }</h1>
                    <p class="lead">
                        { "Install open-source Emacs apps, games and external AI harnesses in one \
                           click. Every app brings its manual as a skill so LispM's agents can \
                           drive it; ask for something no app does yet, and LispM searches the \
                           catalog and asks before installing it." }
                    </p>
                </header>
                <section class="section chapter" id="store">
                    { subpage_stages(&STORE_STAGES) }
                    { points(&STORE_POINTS) }
                    <div class="actions">
                        <a class="button primary" href={DOWNLOAD}>
                            { "Download LispM" }
                        </a>
                        <a class="button" href="/mail/">
                            { "LispM Mail" }
                        </a>
                        { outward("https://github.com/LispMachineLab/lispm-store", "button", "View on GitHub") }
                    </div>
                </section>
            </main>
            { footer(Place::Apps) }
        </>
    }
}

/// LispM Remote's own page: QR pairing, peer-to-peer Rings Network transport,
/// phone approvals and redrawn Emacs windows.
#[function_component(Remote)]
pub fn remote() -> Html {
    html! {
        <>
            { navigation(Place::Remote) }
            <main class="desktop-page">
                <header class="blog-head">
                    <p class="eyebrow">{ "LispM Remote" }</p>
                    <h1>{ "Your agents, in your pocket." }</h1>
                    <p class="lead">
                        { "Scan a QR code once. From your phone over encrypted WebRTC, follow \
                           your Emacs AI agents, approve waiting calls and view LispM's windows \
                           peer to peer over Rings Network, with no cloud server in between." }
                    </p>
                </header>
                <section class="section chapter" id="remote">
                    { subpage_stages(&REMOTE_STAGES) }
                    { points(&REMOTE_POINTS) }
                    <div class="actions">
                        <a class="button primary" href={DOWNLOAD}>
                            { "Download LispM" }
                        </a>
                        { outward("https://github.com/LispMachineLab/lispm-remote", "button", "View on GitHub") }
                    </div>
                </section>
            </main>
            { footer(Place::Remote) }
        </>
    }
}

/// The questions people ask about LispM, each answered in full on its own
/// page.
#[function_component(Questions)]
pub fn questions() -> Html {
    html! {
        <>
            { navigation(Place::Questions) }
            <main class="blog">
                <header class="blog-head">
                    <p class="eyebrow">{ "Q&A" }</p>
                    <h1>{ QUESTIONS_HEADLINE }</h1>
                    <p class="lead">{ QUESTIONS_LEAD }</p>
                </header>
                <ul class="answers">
                    { for QUESTIONS.iter().map(|question| html! {
                        <li>
                            <h2>{ question.question }</h2>
                            <p>{ question.answer }</p>
                        </li>
                    }) }
                </ul>
                <div class="actions">
                    <a class="button primary" href={DOWNLOAD}>
                        { "Download LispM" }
                    </a>
                </div>
            </main>
            { footer(Place::Questions) }
        </>
    }
}

/// The list of posts, the latest first.
#[function_component(Blog)]
pub fn blog() -> Html {
    html! {
        <>
            { navigation(Place::Blog) }
            <main class="blog">
                <header class="blog-head">
                    <p class="eyebrow">{ "LispM Blog" }</p>
                    <h1>{ HEADLINE }</h1>
                    <p class="lead">{ LEAD }</p>
                </header>
                <ol class="posts">
                    { for POSTS.iter().map(teaser) }
                </ol>
            </main>
            { footer(Place::Blog) }
        </>
    }
}

/// Returns the width and height of `picture`, as attributes, if they are known.
fn dimensions(picture: Picture) -> (Option<AttrValue>, Option<AttrValue>) {
    let size = size::of(picture.src);
    (
        size.map(|(width, _)| width.to_string().into()),
        size.map(|(_, height)| height.to_string().into()),
    )
}

/// Returns when a post was published, as a `<time>`.
fn date(post: &Post) -> Html {
    html! { <time datetime={post.date.iso()}>{ post.date.long() }</time> }
}

/// Returns a post in the list: its cover, date, author, title and what it
/// is about, all one link to it.
fn teaser(post: &'static Post) -> Html {
    let (width, height) = dimensions(post.cover);
    html! {
        <li>
            <a href={post.path()}>
                <img src={post.cover.src} alt={post.cover.alt} {width} {height} loading="lazy" decoding="async" />
                <div>
                    <p class="byline">{ date(post) }{ " · " }{ post.author.name }</p>
                    <h2>{ post.title }</h2>
                    <p>{ post.description }</p>
                </div>
            </a>
        </li>
    }
}

/// A post: its title, author and date, its cover, its words, and where it
/// was first published.
#[function_component(PostPage)]
pub fn post_page(props: &PostProps) -> Html {
    let post = props.post;
    let author = post.author;
    let body = Html::from_html_unchecked(markdown::to_html(post.body, size::of).into());
    let has_lead_video = post
        .body
        .trim_start()
        .lines()
        .next()
        .is_some_and(|line| line.starts_with("![") && line.contains(".mp4"));
    let (width, height) = dimensions(post.cover);
    html! {
        <>
            { navigation(Place::Blog) }
            <main class="post">
                <article>
                    <header class="post-head">
                        <a class="eyebrow" href={BLOG}>{ "LispM Blog" }</a>
                        <h1>{ post.title }</h1>
                        <p class="byline">
                            { "By " }
                            <a href={author.profile()} target="_blank" rel="noopener">{ author.name }</a>
                            { " · " }{ date(post) }
                        </p>
                    </header>
                    if !has_lead_video {
                        <img class="cover" src={post.cover.src} alt={post.cover.alt} {width} {height} />
                    }
                    <div class="prose">{ body }</div>
                    <footer class="post-end">
                        if let Some(on_x) = post.on_x {
                            <p>
                                { "First published on X by " }
                                <a href={author.profile()} target="_blank" rel="noopener">
                                    { format!("@{}", author.handle) }
                                </a>
                                { ". " }
                                { outward(on_x, "", "Read it there") }
                                { "." }
                            </p>
                        }
                        <div class="actions">
                            <a class="button primary" href={DOWNLOAD}>
                                { "Download LispM" }
                            </a>
                            <a class="button" href={BLOG}>{ "More from the blog" }</a>
                        </div>
                    </footer>
                </article>
            </main>
            { footer(Place::Blog) }
        </>
    }
}

/// The page shown at addresses not on the site: where to go instead.
#[function_component(Missing)]
pub fn missing() -> Html {
    html! {
        <>
            { navigation(Place::Elsewhere) }
            <main class="blog">
                <header class="blog-head">
                    <p class="eyebrow">{ "Not here" }</p>
                    <h1>{ "No page at this address." }</h1>
                    <p class="lead">
                        { "It may have moved, or a letter may be off. LispM, and what we write \
                           about it, are a click away." }
                    </p>
                    <div class="actions">
                        <a class="button primary" href="/">{ "LispM" }</a>
                        <a class="button" href={BLOG}>{ "The blog" }</a>
                    </div>
                </header>
            </main>
            { footer(Place::Elsewhere) }
        </>
    }
}
