//! Small inline SVG icons (decorative: always `aria-hidden`). Stroke uses `currentColor`.

use leptos::prelude::*;

// Some icons are used only by the development design preview for now.
#[cfg_attr(not(debug_assertions), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Icon {
    Dashboard,
    Profiles,
    ActionPlan,
    History,
    Settings,
    Sun,
    Moon,
    Form,
    Shield,
    Gauge,
    ChevronUp,
    ChevronRight,
    Warning,
    External,
    Globe,
    Lock,
    Key,
    Palette,
    Info,
    Sparkles,
    Refresh,
    Copy,
    Link,
    Check,
    /// Status shapes (`docs/design/simple-mode-v2.md`): always shown with a word.
    StatusGood,
    StatusLook,
    StatusAct,
    StatusUnknown,
}

fn paths(kind: Icon) -> &'static [&'static str] {
    match kind {
        Icon::Dashboard => &[
            "M4 4h6v7H4z",
            "M14 4h6v4h-6z",
            "M14 12h6v8h-6z",
            "M4 15h6v5H4z",
        ],
        Icon::Profiles => &[
            "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8z",
            "M4 20c1.5-4 4.5-6 8-6s6.5 2 8 6",
        ],
        Icon::ActionPlan => &[
            "M9 6h11",
            "M9 12h11",
            "M9 18h11",
            "M4 6l1 1 2-2",
            "M4 12l1 1 2-2",
            "M4 18l1 1 2-2",
        ],
        Icon::History => &[
            "M12 21a9 9 0 1 0-9-9",
            "M3 12l-1.5-1.5M3 12l1.5-1.5",
            "M12 7v5l3 2",
        ],
        Icon::Settings => &[
            "M4 7h10", "M18 7h2", "M4 17h4", "M12 17h8", "M16 5v4", "M10 15v4",
        ],
        Icon::Sun => &[
            "M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8z",
            "M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4",
        ],
        Icon::Moon => &["M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5z"],
        Icon::Form => &["M6 3h9l3 3v15H6z", "M9 10h6", "M9 14h6", "M9 18h3"],
        Icon::Shield => &[
            "M12 3l8 3v6c0 4.5-3.4 8.3-8 9-4.6-.7-8-4.5-8-9V6z",
            "M9 12l2 2 4-4",
        ],
        Icon::Gauge => &["M4 18a8 8 0 1 1 16 0", "M12 18l4-6", "M12 18h.01"],
        Icon::ChevronUp => &["M6 15l6-6 6 6"],
        Icon::ChevronRight => &["M9 6l6 6-6 6"],
        Icon::Warning => &["M12 4l9 16H3z", "M12 10v4", "M12 17h.01"],
        Icon::External => &[
            "M14 4h6v6",
            "M20 4l-9 9",
            "M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5",
        ],
        Icon::Globe => &[
            "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z",
            "M3 12h18",
            "M12 3c2.5 2.6 3.7 5.6 3.7 9s-1.2 6.4-3.7 9c-2.5-2.6-3.7-5.6-3.7-9S9.5 5.6 12 3z",
        ],
        Icon::Lock => &["M6 11h12v9H6z", "M8.5 11V8a3.5 3.5 0 0 1 7 0v3"],
        Icon::Key => &[
            "M8 15a4 4 0 1 0 0-8 4 4 0 0 0 0 8z",
            "M11 12h10",
            "M17 12v3",
            "M20 12v2",
        ],
        Icon::Palette => &[
            "M12 21a9 9 0 1 1 9-9c0 2-1.5 3-3 3h-2a2 2 0 0 0-1.5 3.3c.6.8.1 2.7-2.5 2.7z",
            "M7.5 11h.01M10 7.5h.01M14.5 7.5h.01",
        ],
        Icon::Info => &[
            "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z",
            "M12 11v5",
            "M12 8h.01",
        ],
        Icon::Sparkles => &[
            "M12 4l1.8 4.2L18 10l-4.2 1.8L12 16l-1.8-4.2L6 10l4.2-1.8z",
            "M19 16l.7 1.5L21 18l-1.3.5L19 20l-.7-1.5L17 18l1.3-.5z",
        ],
        Icon::Refresh => &[
            "M20 11a8 8 0 0 0-14.7-4.3",
            "M4 4v4h4",
            "M4 13a8 8 0 0 0 14.7 4.3",
            "M20 20v-4h-4",
        ],
        Icon::Check => &["M5 12.5l4.5 4.5L19 7.5"],
        Icon::Link => &[
            "M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1",
            "M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1",
        ],
        Icon::Copy => &["M9 9h11v11H9z", "M5 15H4V4h11v1"],
        // Circle with a check mark.
        Icon::StatusGood => &[
            "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z",
            "M8 12.3l2.7 2.7L16 9.7",
        ],
        // Triangle with an exclamation mark.
        Icon::StatusLook => &["M12 3.5l9.5 16.5h-19z", "M12 10v4.5", "M12 17.5h.01"],
        // Octagon with a cross.
        Icon::StatusAct => &[
            "M8.3 3h7.4L21 8.3v7.4L15.7 21H8.3L3 15.7V8.3z",
            "M9 9l6 6M15 9l-6 6",
        ],
        // Circle with a question mark.
        Icon::StatusUnknown => &[
            "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z",
            "M9.6 9.3a2.5 2.5 0 0 1 4.8.9c0 1.7-2.4 2.2-2.4 3.6",
            "M12 17h.01",
        ],
    }
}

pub(crate) fn icon(kind: Icon) -> impl IntoView {
    icon_with_class(kind, "icon")
}

pub(crate) fn icon_with_class(kind: Icon, class: &'static str) -> impl IntoView {
    view! {
        <svg
            class=class
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.8"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
            focusable="false"
        >
            {paths(kind).iter().map(|d| view! { <path d=*d /> }).collect_view()}
        </svg>
    }
}
