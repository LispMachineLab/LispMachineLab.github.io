//! The pages that stand alone: the interactive download guide, LispM Mail's
//! page, and the privacy policy. Prerender draws them at build time under the
//! home page's navigation bar and over its footer; no WebAssembly runs on
//! them, and the download guide ships a tiny inline script for its tabs and
//! copy buttons.

use yew::prelude::*;

use crate::blog::{markdown, size};
use crate::content::{
    AGENT_INSTALL_HEADLINE, AGENT_INSTALL_SNIPPET, AGENT_INSTALL_TEXT, APP_ICON, BACKENDS,
    DOWNLOAD_HEADLINE, DOWNLOAD_LEAD, DOWNLOAD_STEPS, EXPERIMENTAL, EXPERIMENTAL_BACK,
    EXPERIMENTAL_HEADLINE, INSTALL_BACK, INSTALL_EXPERIMENTAL, INSTALLATION, INSTALLER_DOES,
    INSTALLER_SOURCE, INSTALLER_UPDATES, Language, MANUAL_PACKAGE_HEADLINE, MANUAL_PACKAGE_SNIPPET,
    MANUAL_PACKAGE_TEXT, MANUAL_TRY_HEADLINE, MANUAL_TRY_SNIPPET, MANUAL_TRY_TEXT, Platform,
    REQUIREMENTS, Snippet, Step,
};
use crate::pages::Page;

use super::page::{Place, footer, navigation, outward};

/// The snippet that installs LispM Browser in an existing Emacs 30.1+.
const BROWSER_INSTALL_SNIPPET: Snippet = Snippet {
    language: Language::EmacsLisp,
    code: "(package-vc-install \"https://github.com/LispMachineLab/lispm-browser\")\n\
           (require 'lispm-browser)\n\
           (lispm-browser-setup)",
};

/// The command that uninstalls LispM on macOS.
const UNINSTALL_MAC_SNIPPET: Snippet = Snippet {
    language: Language::Terminal,
    code: "rm -rf /Applications/LispM.app ~/.lispm",
};

/// The command that uninstalls LispM on GNU/Linux.
const UNINSTALL_LINUX_SNIPPET: Snippet = Snippet {
    language: Language::Terminal,
    code: "sudo apt remove lispm-emacs\nrm -rf ~/.lispm ~/.local/bin/lispm",
};

/// The command that switches LispM.app back onto GNU Emacs 31.1.
const INSTALL_BACK_SNIPPET: Snippet = Snippet {
    language: Language::Terminal,
    code: INSTALL_BACK,
};

/// Inline script enabling tab switching, clipboard copy buttons, and deep-link
/// disclosure on `/download/` without loading WebAssembly.
const DOWNLOAD_SCRIPT: &str = r#"(function(){
  var switcher = document.querySelector('[data-install-tabs]');
  if (switcher) {
    var tabs = Array.prototype.slice.call(switcher.querySelectorAll('[role="tab"]'));
    var panels = Array.prototype.slice.call(switcher.querySelectorAll('[role="tabpanel"]'));
    var activate = function(name) {
      tabs.forEach(function(tab) {
        var on = tab.getAttribute('data-tab') === name;
        tab.classList.toggle('is-active', on);
        tab.setAttribute('aria-selected', on ? 'true' : 'false');
        tab.setAttribute('tabindex', on ? '0' : '-1');
      });
      panels.forEach(function(panel) {
        panel.hidden = panel.getAttribute('data-panel') !== name;
      });
    };
    tabs.forEach(function(tab, idx) {
      tab.addEventListener('click', function() {
        activate(tab.getAttribute('data-tab'));
      });
      tab.addEventListener('keydown', function(e) {
        if (e.key === 'ArrowRight' || e.key === 'ArrowLeft') {
          e.preventDefault();
          var next = tabs[(idx + (e.key === 'ArrowRight' ? 1 : tabs.length - 1)) % tabs.length];
          activate(next.getAttribute('data-tab'));
          next.focus();
        }
      });
    });
  }
  document.querySelectorAll('.code .copy').forEach(function(btn) {
    var timer = null;
    btn.addEventListener('click', function() {
      var figure = btn.closest('.code');
      var code = figure && figure.querySelector('pre code');
      if (!code || !navigator.clipboard) return;
      navigator.clipboard.writeText(code.textContent || '').then(function() {
        btn.textContent = 'Copied';
        btn.classList.add('settled');
        if (timer) clearTimeout(timer);
        timer = setTimeout(function() {
          btn.textContent = 'Copy';
          btn.classList.remove('settled');
        }, 1800);
      }).catch(function() {
        btn.textContent = 'Could not copy';
      });
    });
  });
  if (window.location.hash === '#experimental') {
    var exp = document.getElementById('experimental');
    if (exp && exp.tagName === 'DETAILS') exp.open = true;
  }
})();"#;

/// The properties of a [`Standalone`] page.
#[derive(Properties, PartialEq)]
pub struct StandaloneProps {
    /// The page.
    pub page: &'static Page,
}

/// Renders a static code snippet with the same chrome and Copy button as the
/// home page's [`super::code::Code`] component.
fn static_code(snippet: Snippet) -> Html {
    let prompt = matches!(snippet.language, Language::Prompt);
    html! {
        <figure class={classes!("code", prompt.then_some("is-prompt"))}>
            <figcaption>
                <span>{ snippet.language.name() }</span>
                <button type="button" class="copy" aria-live="polite">
                    { "Copy" }
                </button>
            </figcaption>
            <pre><code>{ snippet.code }</code></pre>
        </figure>
    }
}

/// Renders one numbered step of the one-line installer.
fn static_step(step: &Step) -> Html {
    html! {
        <li>
            <h4>{ step.title }</h4>
            if !step.text.is_empty() {
                <p>{ step.text }</p>
            }
            { for step.snippet.map(static_code) }
        </li>
    }
}

/// Renders the dedicated interactive `/download/` page, sharing the home
/// page's `Get LispM.` tab switcher and card layout, followed by clearly
/// separated sections for models, updates/uninstall, and Emacs 32 experimental.
fn download_page(page: &'static Page) -> Html {
    let script = Html::from_html_unchecked(format!("<script>{DOWNLOAD_SCRIPT}</script>").into());
    html! {
        <>
            { navigation(Place::Download) }
            <main class="download-page">
                <section class="section start download-top">
                    <p class="eyebrow">{ page.eyebrow }</p>
                    <h1>{ DOWNLOAD_HEADLINE }</h1>
                    <p class="lead">{ DOWNLOAD_LEAD }</p>

                    <div class="install-switcher" data-install-tabs="">
                        <div class="install-tabs" role="tablist" aria-label="Install methods">
                            <button
                                type="button"
                                role="tab"
                                class="install-tab is-active"
                                data-tab="one-line"
                                aria-selected="true"
                                tabindex="0"
                            >
                                { "One-line install" }
                            </button>
                            <button
                                type="button"
                                role="tab"
                                class="install-tab"
                                data-tab="manual"
                                aria-selected="false"
                                tabindex="-1"
                            >
                                { "Manual install" }
                            </button>
                            <button
                                type="button"
                                role="tab"
                                class="install-tab"
                                data-tab="agent"
                                aria-selected="false"
                                tabindex="-1"
                            >
                                { "Ask an agent" }
                            </button>
                        </div>

                        <div role="tabpanel" data-panel="one-line">
                            <div class="download">
                                <div class="app">
                                    <img
                                        src={format!("/{APP_ICON}")}
                                        alt="LispM's icon, the rainbow λ"
                                        width="128"
                                        height="128"
                                    />
                                    <h3>{ "LispM" }</h3>
                                    <dl class="systems">
                                        { for Platform::ALL.iter().map(|platform| html! {
                                            <div>
                                                <dt>{ platform.name() }</dt>
                                                <dd>{ platform.requirements() }</dd>
                                            </div>
                                        }) }
                                    </dl>
                                    <p>{ REQUIREMENTS }</p>
                                </div>
                                <ol class="steps">
                                    { for DOWNLOAD_STEPS.iter().map(static_step) }
                                </ol>
                                <p class="installer">
                                    { "The line runs " }{ outward(INSTALLER_SOURCE, "", "install.sh") }{ ", which" }
                                    { INSTALLER_DOES }
                                    { for Platform::ALL.iter().map(|platform| html! { <>{ " " }{ platform.installer() }</> }) }
                                    { " " }{ INSTALLER_UPDATES }{ " To uninstall, see below or " }
                                    { outward(INSTALLATION, "", "LispM's installation guide") }{ "." }
                                </p>
                            </div>
                        </div>

                        <div role="tabpanel" data-panel="manual" hidden=true>
                            <div class="download">
                                <div class="app">
                                    <h3>{ "Manual install" }</h3>
                                    <p>{ "Keep your own Emacs 30.1+ and never touch ~/.emacs.d." }</p>
                                </div>
                                <ol class="steps">
                                    <li>
                                        <h4>{ MANUAL_TRY_HEADLINE }</h4>
                                        <p>{ MANUAL_TRY_TEXT }</p>
                                        { static_code(MANUAL_TRY_SNIPPET) }
                                    </li>
                                    <li>
                                        <h4>{ MANUAL_PACKAGE_HEADLINE }</h4>
                                        <p>{ MANUAL_PACKAGE_TEXT }</p>
                                        { static_code(MANUAL_PACKAGE_SNIPPET) }
                                    </li>
                                    <li>
                                        <h4>{ "Optional: LispM Browser (xwidgets)" }</h4>
                                        <p>{ "Run the WebKit browser with Vimium keys and Chrome extensions in any Emacs 30.1+ built with xwidgets:" }</p>
                                        { static_code(BROWSER_INSTALL_SNIPPET) }
                                    </li>
                                </ol>
                            </div>
                        </div>

                        <div role="tabpanel" data-panel="agent" hidden=true>
                            <div class="download">
                                <div class="app">
                                    <h3>{ "Ask an agent" }</h3>
                                    <p>{ "Let your coding agent pick the safest install path for your machine." }</p>
                                </div>
                                <ol class="steps">
                                    <li>
                                        <h4>{ AGENT_INSTALL_HEADLINE }</h4>
                                        <p>{ AGENT_INSTALL_TEXT }</p>
                                        { static_code(AGENT_INSTALL_SNIPPET) }
                                    </li>
                                </ol>
                            </div>
                        </div>
                    </div>
                </section>

                <section class="section download-band" id="models">
                    <p class="eyebrow">{ "After install" }</p>
                    <h2>{ "Models and API keys." }</h2>
                    <p class="lead">
                        { "Claude Code and Codex (once installed), plus the LispM App Store's Antigravity, Hermes, Holon, and OpenClaw, appear beside LispM's own agents in one sidebar." }
                    </p>
                    <div class="download-cards">
                        <div class="download-card">
                            <h3>{ "LispM's built-in agents" }</h3>
                            <p>
                                { "Set " }<code>{ "OPENAI_API_KEY" }</code>{ " or " }<code>{ "ANTHROPIC_API_KEY" }</code>
                                { " in your shell profile, where " }<code>{ "LispM.app" }</code>
                                { " reads it, or in your own Emacs environment." }
                            </p>
                        </div>
                        <div class="download-card">
                            <h3>{ "Other local or hosted servers" }</h3>
                            <p>
                                { "Any server speaking the OpenAI Chat Completions API or Anthropic Messages API over HTTPS works out of the box. See " }
                                { outward(BACKENDS, "", "LispM Agent's backends guide") }{ "." }
                            </p>
                        </div>
                    </div>
                </section>

                <section class="section download-band" id="uninstall">
                    <p class="eyebrow">{ "Maintenance" }</p>
                    <h2>{ "Update and uninstall." }</h2>
                    <p class="lead">
                        { "Software Update inside LispM brings new releases automatically, and running the install line again updates LispM too. Everything lives in " }
                        <code>{ "~/.lispm" }</code>{ ", leaving your existing Emacs untouched." }
                    </p>
                    <div class="download-cards">
                        <div class="download-card">
                            <h3>{ "Uninstall on Mac" }</h3>
                            <p>{ "Remove the standalone app bundle and local LispM directory:" }</p>
                            { static_code(UNINSTALL_MAC_SNIPPET) }
                        </div>
                        <div class="download-card">
                            <h3>{ "Uninstall on GNU/Linux" }</h3>
                            <p>{ "Remove the bundled Emacs package, local directory, and launcher:" }</p>
                            { static_code(UNINSTALL_LINUX_SNIPPET) }
                        </div>
                    </div>
                </section>

                <section class="section download-band">
                    <details class="download-disclosure" id="experimental">
                        <summary>
                            <div>
                                <p class="eyebrow">{ "macOS only · Experimental" }</p>
                                <h2>{ format!("{EXPERIMENTAL_HEADLINE} (GNU Emacs 32)") }</h2>
                            </div>
                            <span class="disclosure-cue" aria-hidden="true" />
                        </summary>
                        <div class="disclosure-body">
                            <p class="disclosure-lead">
                                { EXPERIMENTAL }{ " Once installed, you can also switch live between GNU Emacs 31 and GNU Emacs 32 inside LispM from Control Panels → System → Kernel." }
                            </p>
                            <div class="download-cards">
                                <div class="download-card">
                                    <h3>{ "Install or update Emacs 32" }</h3>
                                    <p>{ "Run the same line again anytime to update LispM Experimental:" }</p>
                                    { static_code(INSTALL_EXPERIMENTAL) }
                                </div>
                                <div class="download-card">
                                    <h3>{ "Switch back to Emacs 31.1" }</h3>
                                    <p>{ EXPERIMENTAL_BACK }</p>
                                    { static_code(INSTALL_BACK_SNIPPET) }
                                </div>
                            </div>
                        </div>
                    </details>
                </section>
            </main>
            { footer(Place::Download) }
            { script }
        </>
    }
}

/// A page that stands alone: its eyebrow and headline over its words, set
/// as a post's are. The download guide renders its own interactive layout.
#[function_component(Standalone)]
pub fn standalone(props: &StandaloneProps) -> Html {
    let page = props.page;
    if page.path == crate::content::DOWNLOAD {
        return download_page(page);
    }
    let body = Html::from_html_unchecked(markdown::to_html(page.body, size::of).into());
    html! {
        <>
            { navigation(Place::Elsewhere) }
            <main class="standalone">
                <article>
                    <header class="standalone-head">
                        <p class="eyebrow">{ page.eyebrow }</p>
                        <h1>{ page.title }</h1>
                    </header>
                    <div class="prose">{ body }</div>
                </article>
            </main>
            { footer(Place::Elsewhere) }
        </>
    }
}
