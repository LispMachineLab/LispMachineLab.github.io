//! The page's data, checked against itself and the assets.

use super::*;
use std::path::Path;

/// Every section, top to bottom.
const ALL: [Anchor; 11] = [
    Anchor::Film,
    Anchor::Idea,
    Anchor::Benchmark,
    Anchor::Explore,
    Anchor::Agents,
    Anchor::Desktop,
    Anchor::Store,
    Anchor::Remote,
    Anchor::Trust,
    Anchor::Start,
    Anchor::Questions,
];

fn clips() -> impl Iterator<Item = Clip> {
    std::iter::once(FILM).chain(illustrations().filter_map(|i| i.media.clip()))
}

fn pictures() -> impl Iterator<Item = Picture> {
    illustrations().filter_map(|i| match i.media {
        Media::Picture(picture) => Some(picture),
        Media::Loop(_) => None,
    })
}

#[test]
fn illustrations_are_every_stage_then_every_spotlight_clip() {
    let mut told = illustrations();
    for stage in IDEA_STAGES {
        assert_eq!(
            told.next(),
            Some(Illustration {
                headline: stage.headline,
                media: stage.media,
            })
        );
    }
    for chapter in CHAPTERS {
        if chapter.anchor == Anchor::Desktop {
            for theme in DESKTOP_THEMES {
                assert_eq!(
                    told.next(),
                    Some(Illustration {
                        headline: theme.title,
                        media: Media::Picture(theme.picture),
                    })
                );
            }
        }
        for stage in chapter.stages {
            assert_eq!(
                told.next(),
                Some(Illustration {
                    headline: stage.headline,
                    media: stage.media,
                })
            );
        }
        for spotlight in chapter.spotlights {
            if let Some(clip) = spotlight.clip {
                assert_eq!(
                    told.next(),
                    Some(Illustration {
                        headline: spotlight.headline,
                        media: Media::Loop(clip),
                    })
                );
            }
        }
    }
    assert_eq!(told.next(), None);
}

#[test]
fn every_clip_was_published_once_the_page_opened() {
    for clip in clips() {
        assert!(clip.published >= OPENED, "{}", clip.video);
    }
}

#[test]
fn anchors_have_distinct_ids() {
    for (i, a) in ALL.iter().enumerate() {
        for b in ALL.iter().skip(i + 1) {
            assert_ne!(a.id(), b.id());
        }
    }
}

#[test]
fn every_chapter_has_its_own_section() {
    for (i, a) in CHAPTERS.iter().enumerate() {
        assert!(ALL.contains(&a.anchor), "{}", a.eyebrow);
        for b in CHAPTERS.iter().skip(i + 1) {
            assert_ne!(a.anchor, b.anchor);
        }
    }
}

#[test]
fn every_clip_and_poster_is_in_the_assets() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for clip in clips() {
        assert!(
            clip.video.ends_with(".mp4") && root.join(clip.video).is_file(),
            "{}",
            clip.video
        );
        assert!(
            clip.poster.ends_with(".jpg") && root.join(clip.poster).is_file(),
            "{}",
            clip.poster
        );
        assert!(
            clip.description.contains("LispM"),
            "every clip alt/caption must name LispM: {}",
            clip.description
        );
        let (w, h) = clip.poster_size();
        assert!(w >= 1280 && h >= 720, "{}", clip.poster);
    }
}

#[test]
fn every_picture_is_in_the_assets_at_its_size() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut seen = 0;
    for picture in pictures().chain(EXPLORE_CARDS.iter().map(|card| card.picture)) {
        let bytes = std::fs::read(root.join(picture.image)).unwrap_or_default();
        assert_eq!(
            crate::blog::size::webp(&bytes),
            Some((picture.width, picture.height)),
            "{}",
            picture.image
        );
        assert!(
            picture.description.contains("LispM"),
            "every picture alt/caption must name LispM: {}",
            picture.description
        );
        seen += 1;
    }
    assert!(seen > 0);
}

#[test]
fn every_clip_is_told_once() {
    let all = clips().map(|clip| clip.video).collect::<Vec<_>>();
    for (i, a) in all.iter().enumerate() {
        assert!(!all.iter().skip(i + 1).any(|b| b == a), "{a}");
    }
}

#[test]
fn links_stay_in_the_organization() {
    for link in PROJECTS
        .iter()
        .map(|p| p.repository)
        .chain(CHAPTERS.iter().map(|c| c.repository))
        .chain([ORGANIZATION, BACKENDS])
    {
        assert!(link.starts_with(ORGANIZATION), "{link}");
    }
}

#[test]
fn snippets_install_from_their_own_repository() {
    for project in PROJECTS {
        if let Some(install) = project.install {
            assert!(
                install.snippet.code.contains(project.repository),
                "{}",
                project.name
            );
            assert!(!install.snippet.code.ends_with('\n'), "{}", project.name);
        }
    }
}

#[test]
fn the_projects_on_their_own_come_first() {
    let first_without = PROJECTS
        .iter()
        .position(|p| p.install.is_none())
        .unwrap_or(PROJECTS.len());
    assert!(
        PROJECTS
            .iter()
            .skip(first_without)
            .all(|p| p.install.is_none())
    );
    assert!(first_without > 0);
}

#[test]
fn every_chapter_makes_its_points() {
    for chapter in CHAPTERS {
        assert!(!chapter.points.is_empty(), "{}", chapter.eyebrow);
    }
}

#[test]
fn the_experimental_lines_are_the_install_line_choosing_an_emacs() {
    for (emacs, line) in [("32", INSTALL_EXPERIMENTAL.code), ("31", INSTALL_BACK)] {
        assert_eq!(
            line,
            INSTALL
                .code
                .replace("| sh", &format!("| LISPM_EMACS={emacs} sh"))
        );
    }
}

#[test]
fn the_install_line_runs_the_installer_served_here() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    assert_eq!(INSTALL.code, format!("curl -fsSL {SITE}{INSTALLER} | sh"));
    let served = std::fs::read_to_string(root.join("static").join(INSTALLER)).unwrap_or_default();
    assert!(served.starts_with("#!/bin/sh\n"));
    let source = INSTALLER_SOURCE
        .replace("github.com", "raw.githubusercontent.com")
        .replace("/blob/main/", "/${release:-main}/");
    assert!(served.contains(&source), "{source}");
    assert!(
        served
            .contains("https://api.github.com/repos/LispMachineLab/lispm-desktop/releases/latest")
    );
    let index = std::fs::read_to_string(root.join("index.html")).unwrap_or_default();
    assert!(index.contains(&format!("rel=\"copy-file\" href=\"static/{INSTALLER}\"")));
    assert!(INSTALLER_SOURCE.starts_with(ORGANIZATION));

    assert_eq!(
        INSTALL_WINDOWS.code,
        format!("irm {SITE}{INSTALLER_WINDOWS} | iex")
    );
    let served_win =
        std::fs::read_to_string(root.join("static").join(INSTALLER_WINDOWS)).unwrap_or_default();
    let source_win = INSTALLER_WINDOWS_SOURCE
        .replace("github.com", "raw.githubusercontent.com")
        .replace("/blob/main/", "/$ref/");
    assert!(served_win.contains(&source_win), "{source_win}");
    assert!(
        served_win
            .contains("https://api.github.com/repos/LispMachineLab/lispm-desktop/releases/latest")
    );
    assert!(index.contains(&format!(
        "rel=\"copy-file\" href=\"static/{INSTALLER_WINDOWS}\""
    )));
    assert!(INSTALLER_WINDOWS_SOURCE.starts_with(ORGANIZATION));
}

#[test]
fn the_steps_hold_the_install_line_once() {
    let lines = DOWNLOAD_STEPS
        .iter()
        .filter_map(|step| step.snippet)
        .collect::<Vec<_>>();
    assert_eq!(lines, [INSTALL]);
    let alts = DOWNLOAD_STEPS
        .iter()
        .filter_map(|step| step.alt.map(|(_, snippet)| snippet))
        .collect::<Vec<_>>();
    assert_eq!(alts, [INSTALL_WINDOWS]);
    assert!(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(APP_ICON)
            .is_file()
    );
}

#[test]
fn ids_are_named() {
    assert_eq!(Anchor::Start.id(), "start");
    assert_eq!(Anchor::Agents.id(), "agent");
    assert_eq!(Anchor::Benchmark.id(), "benchmark");
}

#[test]
fn frontier_harness_benchmark_rows_are_complete_and_neutral() {
    assert_eq!(BENCHMARK_STATS.len(), 4);
    assert_eq!(BENCHMARK_ROWS.len(), 13);
    assert_eq!(BENCHMARK_ROWS.iter().filter(|r| r.is_lispm).count(), 1);
    assert_eq!(
        BENCHMARK_ROWS
            .iter()
            .find(|r| r.is_lispm)
            .map(|r| (r.harness, r.pass_rate, r.passed)),
        Some(("LispM", "66.7%", "20/30"))
    );
    for row in BENCHMARK_ROWS {
        assert!(!row.harness.is_empty());
        assert!(!row.harness.contains('★'), "{}", row.harness);
        assert!(row.pass_rate.ends_with('%'));
        assert!(row.passed.ends_with("/30"));
        assert!(row.median_cost.starts_with('$'));
        assert!(row.effective_cost.starts_with('$'));
        assert!(row.cache_hit.ends_with('%'));
        assert!(row.median_seconds > 0);
    }
}

#[test]
fn copy_stays_neutral_without_ranking_boasts() {
    let texts = [
        TITLE,
        DESCRIPTION,
        SUMMARY,
        AGENT_DESCRIPTION,
        BENCHMARK_HEADLINE,
        BENCHMARK_LEAD,
    ]
    .into_iter()
    .chain(BENCHMARK_STATS.iter().map(|s| s.detail))
    .chain(EXPLORE_CARDS.iter().map(|c| c.text))
    .chain(QUESTIONS.iter().map(|q| q.answer));
    for text in texts {
        let lower = text.to_ascii_lowercase();
        for forbidden in ["#1", "#2", "★", "fastest", "100%"] {
            assert!(!lower.contains(forbidden), "{forbidden} in {text}");
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("index.html")).unwrap_or_default();
    let lower_index = index.to_ascii_lowercase();
    for forbidden in ["#1", "#2", "★", "fastest"] {
        assert!(
            !lower_index.contains(forbidden),
            "{forbidden} in index.html"
        );
    }
}

#[test]
fn everywhere_lispm_is_told_it_is_built_on_emacs_and_the_lisp_machine() {
    for text in [DESCRIPTION, DEFINITION, IDEA] {
        assert!(
            text.contains("Emacs") && text.contains("Lisp Machine"),
            "{text}"
        );
    }
    for text in [
        TITLE,
        DESCRIPTION,
        DEFINITION,
        HERO_SUBTITLE,
        SUMMARY,
        AGENT_DESCRIPTION,
    ] {
        let lower = text.to_ascii_lowercase();
        assert!(
            lower.contains("emacs") && lower.contains("agent") && lower.contains("harness"),
            "{text}"
        );
    }
    assert!(HOME_QUESTION_COUNT > 0 && HOME_QUESTION_COUNT <= QUESTIONS.len());
    let first = QUESTIONS.first().map(|question| question.answer);
    assert!(first.is_some_and(|answer| answer.starts_with(DEFINITION)));
    for question in QUESTIONS {
        assert!(question.question.ends_with('?'), "{}", question.question);
        assert!(!question.answer.is_empty());
    }
}

#[test]
fn every_desktop_mode_subpage_has_valid_meta_videos_and_points() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for theme in DESKTOP_THEMES {
        assert_eq!(theme.path, format!("/desktop/{}/", theme.key));
        assert!(
            theme.meta_title.chars().count() <= 60,
            "{}",
            theme.meta_title
        );
        assert!(
            theme.meta_description.chars().count() <= 160,
            "{}",
            theme.meta_description
        );
        assert!(
            !theme.keywords.is_empty() && theme.keywords.contains("LispM"),
            "{}",
            theme.key
        );
        assert!(
            !theme.lead.is_empty() && theme.lead.contains("LispM"),
            "{}",
            theme.key
        );
        assert!(!theme.stages.is_empty(), "{}", theme.key);
        assert!(!theme.points.is_empty(), "{}", theme.key);
        for point in theme.points {
            assert!(point.text.contains("LispM"), "{}", point.text);
        }
        assert!(!theme.faqs.is_empty(), "{}", theme.key);
        for faq in theme.faqs {
            assert!(faq.question.ends_with('?'), "{}", faq.question);
            assert!(faq.answer.contains("LispM"), "{}", faq.answer);
        }
        let mut videos = 0;
        for stage in theme.stages {
            if let Some(clip) = stage.media.clip() {
                assert!(
                    clip.video.ends_with(".mp4") && root.join(clip.video).is_file(),
                    "{}",
                    clip.video
                );
                assert!(
                    clip.poster.ends_with(".jpg") && root.join(clip.poster).is_file(),
                    "{}",
                    clip.poster
                );
                assert!(clip.description.contains("LispM"), "{}", clip.description);
                videos += 1;
            }
        }
        assert!(videos > 0, "mode {} must include video demos", theme.key);
    }
}

#[test]
fn browser_page_has_valid_meta_videos_points_and_faqs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    assert_eq!(BROWSER, "/browser/");
    assert!(BROWSER_DESCRIPTION.chars().count() <= 160);
    assert!(BROWSER_KEYWORDS.contains("LispM Browser"));
    assert_eq!(BROWSER_STAGES.len(), 2);
    for stage in BROWSER_STAGES {
        let clip = stage.media.clip();
        assert!(clip.is_some(), "{}", stage.headline);
        if let Some(clip) = clip {
            assert!(root.join(clip.video).is_file(), "{}", clip.video);
            assert!(root.join(clip.poster).is_file(), "{}", clip.poster);
            assert!(clip.description.contains("LispM"), "{}", clip.description);
        }
    }
    assert!(!BROWSER_POINTS.is_empty());
    for point in BROWSER_POINTS {
        assert!(point.text.contains("LispM Browser"), "{}", point.text);
    }
    assert!(!BROWSER_FAQS.is_empty());
    for faq in BROWSER_FAQS {
        assert!(faq.question.ends_with('?'), "{}", faq.question);
        assert!(faq.answer.contains("LispM Browser"), "{}", faq.answer);
    }
}

#[test]
fn the_title_and_description_fit_where_search_engines_show_them() {
    assert!(TITLE.chars().count() <= 60, "{TITLE}");
    assert!(DESCRIPTION.chars().count() <= 160, "{DESCRIPTION}");
}

#[test]
fn a_desktop_is_offered_its_platform_and_other_browsers_the_mac() {
    for (agent, platform) in [
        (
            "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) \
             Chrome/141.0.0.0 Safari/537.36",
            Platform::Linux,
        ),
        (
            "Mozilla/5.0 (X11; Ubuntu; Linux aarch64; rv:144.0) Gecko/20100101 Firefox/144.0",
            Platform::Linux,
        ),
        (
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 \
             (KHTML, like Gecko) Version/26.0 Safari/605.1.15",
            Platform::Mac,
        ),
        (
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
             (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36",
            Platform::Windows,
        ),
        (
            "Mozilla/5.0 (X11; FreeBSD amd64; rv:144.0) Gecko/20100101 Firefox/144.0",
            Platform::FreeBsd,
        ),
        (
            "Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) \
             Chrome/141.0.0.0 Mobile Safari/537.36",
            Platform::Mac,
        ),
        (
            "Mozilla/5.0 (X11; CrOS x86_64 14541.0.0) AppleWebKit/537.36 \
             (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36",
            Platform::Mac,
        ),
        (
            "Mozilla/5.0 (iPhone; CPU iPhone OS 18_6 like Mac OS X) AppleWebKit/605.1.15 \
             (KHTML, like Gecko) Version/18.6 Mobile/15E148 Safari/604.1",
            Platform::Mac,
        ),
        ("", Platform::Mac),
    ] {
        assert_eq!(Platform::of_user_agent(agent), platform, "{agent}");
    }
}

#[test]
fn every_platform_is_told_what_it_needs_and_what_the_line_does_there() {
    for platform in Platform::ALL {
        assert!(
            platform
                .download()
                .ends_with(platform.name().trim_start_matches("GNU/"))
        );
        assert!(
            platform.requirements().ends_with('.'),
            "{}",
            platform.name()
        );
        assert!(
            platform.installer().starts_with("On "),
            "{}",
            platform.name()
        );
    }
    assert!(Platform::Linux.installer().contains("/opt/lispm/emacs"));
    assert!(Platform::Windows.installer().contains("winget"));
    assert!(Platform::FreeBsd.installer().contains("pkg"));
    assert!(DOWNLOAD_LEAD.contains(Platform::Linux.name()));
    assert!(DOWNLOAD_LEAD.contains(Platform::Windows.name()));
    assert!(DOWNLOAD_LEAD.contains(Platform::FreeBsd.name()));
    assert!(DESCRIPTION.contains("macOS, Linux, Windows and FreeBSD"));
    assert!(
        QUESTIONS
            .iter()
            .all(|question| !question.answer.contains("Mac app"))
    );
    assert!(INSTALLATION.starts_with(ORGANIZATION));
}
