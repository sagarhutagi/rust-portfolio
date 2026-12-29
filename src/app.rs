use leptos::ev;
use leptos::prelude::*;
use leptos_meta::{provide_meta_context, Link, Meta, Script, Title};
use leptos_router::{
    components::{Route, Router, Routes, A},
    hooks::{use_location, use_params_map},
    ParamSegment, StaticSegment,
};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

use crate::data::{
    achievements, blog_json_ld, blog_posts, certificates, collection_json_ld, currently_exploring,
    experiences, find_blog_post, find_project, get_adjacent_projects, project_json_ld, projects,
    APPROACH_SUMMARY, CORE_INTERESTS, EMAIL, GITHUB_URL, IDENTITY, LAST_UPDATED, LINKEDIN_URL,
    LOCATION, NAME, ROLE, SITE_URL, UNIVERSITY_NAME, UNIVERSITY_URL,
};
use crate::lab::{
    expected_attempts, format_duration_secs, format_with_commas, is_valid_onion_prefix,
    mine_onion_batch, search_portfolio,
};

fn scroll_to_top() {
    if let Some(window) = web_sys::window() {
        window.scroll_to_with_x_and_y(0.0, 0.0);
    }
}

#[wasm_bindgen(inline_js = "
export function run_theme_transition(x, y, btn, apply) {
    const prefersReduced = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (prefersReduced || typeof document.startViewTransition !== 'function') {
        apply();
        return;
    }
    let cx = x;
    let cy = y;
    if (btn && typeof btn.getBoundingClientRect === 'function') {
        const rect = btn.getBoundingClientRect();
        cx = rect.left + rect.width / 2;
        cy = rect.top + rect.height / 2;
    }
    const vw = document.documentElement.clientWidth || window.innerWidth;
    const vh = document.documentElement.clientHeight || window.innerHeight;
    const maxRadius = Math.hypot(
        Math.max(cx, vw - cx),
        Math.max(cy, vh - cy)
    );
    const duration = 750;
    const easing = 'cubic-bezier(0.22, 1, 0.36, 1)';
    const transition = document.startViewTransition(() => {
        apply();
    });
    if (btn && typeof btn.animate === 'function') {
        btn.animate(
            [
                { transform: 'scale(1)' },
                { transform: 'scale(0.88)', offset: 0.25 },
                { transform: 'scale(1.1)', offset: 0.6 },
                { transform: 'scale(1)' }
            ],
            {
                duration: 400,
                easing: 'ease-out'
            }
        );
        const icon = btn.querySelector('.theme-icon');
        if (icon && typeof icon.animate === 'function') {
            icon.animate(
                [
                    { transform: 'rotate(-90deg) scale(0.72)', opacity: 0.4 },
                    { transform: 'rotate(0deg) scale(1)', opacity: 1 }
                ],
                {
                    duration: 360,
                    easing
                }
            );
        }
    }
    const diameter = maxRadius * 2;
    const ring = document.createElement('span');
    ring.style.cssText = `position:fixed;left:${cx}px;top:${cy}px;width:${diameter}px;height:${diameter}px;border-radius:50%;pointer-events:none;z-index:9999;border:2px solid rgba(128,128,128,0.4);will-change:transform,opacity;transform:translate(-50%,-50%) scale(0);opacity:0;`;
    document.body.appendChild(ring);
    const ringAnim = ring.animate(
        [
            { transform: 'translate(-50%, -50%) scale(0)', opacity: 0.75 },
            { transform: 'translate(-50%, -50%) scale(1)', opacity: 0 }
        ],
        {
            duration,
            easing
        }
    );
    ringAnim.onfinish = () => ring.remove();
    transition.ready.then(() => {
        document.documentElement.animate(
            [
                { clipPath: `circle(0px at ${cx}px ${cy}px)` },
                { clipPath: `circle(${maxRadius}px at ${cx}px ${cy}px)` }
            ],
            {
                duration,
                easing,
                pseudoElement: '::view-transition-new(root)'
            }
        );
    }).catch(() => {});
}
")]
extern "C" {
    fn run_theme_transition(
        x: f64,
        y: f64,
        btn: Option<web_sys::Element>,
        apply: &JsValue,
    );
}

#[derive(Clone, Copy)]
struct ThemeState(RwSignal<bool>);

fn initial_theme_is_dark() -> bool {
    let Some(w) = web_sys::window() else {
        return false;
    };
    if let Ok(Some(storage)) = w.local_storage() {
        if let Ok(Some(saved)) = storage.get_item("theme") {
            if saved == "dark" {
                return true;
            }
            if saved == "light" {
                return false;
            }
        }
    }
    w.match_media("(prefers-color-scheme: dark)")
        .ok()
        .flatten()
        .map(|m| m.matches())
        .unwrap_or(false)
}

fn apply_theme_to_dom(dark: bool) {
    let Some(w) = web_sys::window() else {
        return;
    };
    if let Ok(Some(storage)) = w.local_storage() {
        let _ = storage.set_item("theme", if dark { "dark" } else { "light" });
    }
    if let Some(doc) = w.document() {
        if let Some(root) = doc.document_element() {
            let _ = root.set_attribute("data-theme", if dark { "dark" } else { "light" });
        }
        if let Ok(Some(bg)) = doc.query_selector(".page-bg") {
            let class_name = if dark { "page-bg theme-dark" } else { "page-bg" };
            let _ = bg.set_attribute("class", class_name);
        }
        if let Ok(Some(meta)) = doc.query_selector("meta[name='theme-color']") {
            let _ = meta.set_attribute("content", if dark { "#0d0d0c" } else { "#f6f6f6" });
        }
    }
}

// ─────────────────────────────
// LOGO & HEADER
// ─────────────────────────────

#[component]
fn LogoMark() -> impl IntoView {
    view! {
        <svg class="logo-mark" width="38" height="33" viewBox="0 0 318 274" fill="none" aria-hidden="true">
            <path fill="currentColor" fill-rule="evenodd" d="M 317,30 L 290,42 L 269,112 C 266.71,114.27 263.73,113.71 261.12,114.39 C 260.00,114.68 258.96,115.20 257.87,115.56 C 256.35,116.06 254.75,116.27 253.18,116.58 C 252.05,116.81 250.94,117.09 249.81,117.40 C 243.55,119.11 237.02,121.58 230.83,123.45 C 229.60,123.82 228.38,124.17 227.16,124.54 C 225.15,125.15 223.14,125.80 221.14,126.45 C 219.13,127.09 217.12,127.73 215.13,128.46 C 214.05,128.85 212.97,129.28 211.88,129.63 C 209.88,130.28 207.85,130.70 205.84,131.39 C 201.93,132.73 198.11,135.09 193.95,135.76 C 191.81,136.10 189.58,136.00 188.00,138.00 C 187.32,135.53 188.25,132.72 188.72,129.81 C 189.75,123.36 188.49,116.38 184.98,111.02 C 179.11,102.03 166.95,97.59 156.48,94.20 C 149.14,91.83 142.64,89.97 135.11,87.68 C 126.80,85.16 117.24,82.13 113.02,74.95 C 112.30,73.71 111.73,72.34 111.37,70.92 C 110.82,68.69 110.81,66.31 111.27,64.11 C 112.53,58.15 117.31,53.46 122.20,49.14 C 133.42,39.23 145.23,31.26 157.94,25.02 C 162.56,22.75 167.31,20.71 172.08,18.67 C 185.88,12.80 199.97,6.99 214.18,3.56 C 219.74,2.21 225.33,1.24 231.00,0.00 L 211,0 C 195.05,2.32 177.65,5.73 161.83,10.51 C 148.14,14.64 135.63,19.80 122.39,26.27 C 103.57,35.47 83.26,47.34 77.65,66.83 C 76.56,70.60 76.03,74.67 77.13,78.26 C 78.16,81.64 80.64,84.61 83.65,86.92 C 88.66,90.77 95.12,92.80 101.24,94.60 C 103.95,95.39 106.58,96.13 109.23,96.74 C 120.50,99.33 131.91,99.44 144.03,103.27 C 152.64,105.99 161.61,110.60 163.26,118.09 C 163.88,120.89 163.47,124.10 162.45,126.99 C 158.18,139.13 143.10,145.76 131.49,151.71 C 127.10,153.96 123.21,156.11 119.16,158.28 C 73.30,182.86 7.67,209.40 0.00,270.00 C 19.36,237.82 52.51,217.88 84.84,201.54 C 94.93,196.44 104.93,191.69 115.21,187.10 C 143.92,174.28 174.74,162.71 204.11,151.21 C 226.08,142.60 247.23,134.04 267.00,118.00 L 244,221 L 270,207 Z M 182,172 C 170.20,176.74 159.76,186.63 152.00,197.00 L 134,273 L 162,257 Z M 205,63 L 177,76 C 173.69,80.50 172.54,85.35 174.46,88.58 C 176.24,91.57 180.65,93.17 184.63,95.32 C 187.77,97.02 190.64,99.07 192.37,101.78 C 193.35,103.31 193.96,105.06 194.00,107.00 Z"/>
        </svg>
    }
}

#[component]
fn SiteHeader() -> impl IntoView {
    let location = use_location();
    let pathname = move || location.pathname.get();
    let ThemeState(is_dark) = expect_context::<ThemeState>();

    view! {
        <header class="header">
            <div class="logo">
                <A href="/" attr:class="logo-link" attr:aria-label="Sagar Hutagi's personal homepage">
                    <LogoMark/>
                    <span class="logo-name">{NAME}</span>
                </A>
            </div>
            <nav class="nav" aria-label="Primary navigation">
                <A
                    href="/"
                    attr:class=move || if pathname() == "/" { "active" } else { "" }
                >
                    "Home"
                </A>
                <A
                    href="/projects"
                    attr:class=move || {
                        let p = pathname();
                        if p == "/projects" || p == "/work" || p.starts_with("/project/") {
                            "active"
                        } else {
                            ""
                        }
                    }
                >
                    "Projects"
                </A>
                <A
                    href="/writing"
                    attr:class=move || {
                        let p = pathname();
                        if p == "/writing" || p == "/blog" || p.starts_with("/blog/") {
                            "active"
                        } else {
                            ""
                        }
                    }
                >
                    "Writing"
                </A>
                <a href=GITHUB_URL target="_blank" rel="noopener noreferrer">"GitHub"</a>
                <button
                    type="button"
                    class="theme-toggle"
                    aria-label=move || if is_dark.get() { "Switch to light mode" } else { "Switch to dark mode" }
                    title=move || if is_dark.get() { "Switch to light mode" } else { "Switch to dark mode" }
                    on:click=move |ev: web_sys::MouseEvent| {
                        let btn = ev
                            .current_target()
                            .and_then(|t| t.dyn_into::<web_sys::Element>().ok());
                        let x = ev.client_x() as f64;
                        let y = ev.client_y() as f64;
                        let apply = Closure::once_into_js(move || {
                            let next_dark = !is_dark.get_untracked();
                            is_dark.set(next_dark);
                            apply_theme_to_dom(next_dark);
                        });
                        run_theme_transition(x, y, btn, &apply);
                    }
                >
                    <span class="theme-icon">
                        {move || if is_dark.get() {
                            view! {
                                <svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                    <circle cx="12" cy="12" r="5"/>
                                    <path d="M12 2v2"/>
                                    <path d="M12 20v2"/>
                                    <path d="m4.93 4.93 1.41 1.41"/>
                                    <path d="m17.66 17.66 1.41 1.41"/>
                                    <path d="M2 12h2"/>
                                    <path d="M20 12h2"/>
                                    <path d="m6.34 17.66-1.41 1.41"/>
                                    <path d="m19.07 4.93-1.41 1.41"/>
                                </svg>
                            }.into_any()
                        } else {
                            view! {
                                <svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                                    <path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/>
                                </svg>
                            }.into_any()
                        }}
                    </span>
                </button>
            </nav>
        </header>
    }
}

#[component]
fn SiteFooter() -> impl IntoView {
    view! {
        <footer class="footer">
            "Sagar Hutagi © 2026 · "
            <a href=GITHUB_URL target="_blank" rel="noopener noreferrer">"GitHub"</a>
            " · "
            <a href=LINKEDIN_URL target="_blank" rel="noopener noreferrer">"LinkedIn"</a>
            " · "
            <a href=format!("mailto:{}", EMAIL)>{EMAIL}</a>
        </footer>
    }
}

// ─────────────────────────────
// APP / ROUTER
// ─────────────────────────────

#[component]
fn PageEffects() -> impl IntoView {
    let location = use_location();
    Effect::new(move |_| {
        let _ = location.pathname.get();
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            if let Ok(Some(main)) = doc.query_selector("main.content") {
                if let Ok(html_el) = main.dyn_into::<web_sys::HtmlElement>() {
                    let _ = html_el.class_list().remove_1("content-anim");
                    let _ = html_el.offset_width();
                    let _ = html_el.class_list().add_1("content-anim");
                }
            }
        }
    });
    ()
}

#[component]
fn ScrollToTopButton() -> impl IntoView {
    let visible = RwSignal::new(false);

    let _handle = window_event_listener(ev::scroll, move |_| {
        if let Some(w) = web_sys::window() {
            if let Ok(y) = w.scroll_y() {
                visible.set(y > 320.0);
            }
        }
    });

    view! {
        <button
            type="button"
            class=move || if visible.get() { "scroll-top visible" } else { "scroll-top" }
            aria-label="Scroll to top"
            title="Scroll to top"
            on:click=move |_| {
                if let Some(w) = web_sys::window() {
                    let opts = web_sys::ScrollToOptions::new();
                    opts.set_top(0.0);
                    opts.set_behavior(web_sys::ScrollBehavior::Smooth);
                    w.scroll_to_with_scroll_to_options(&opts);
                }
            }
        >
            "↑ top"
        </button>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    let is_dark = RwSignal::new(initial_theme_is_dark());
    provide_context(ThemeState(is_dark));

    Effect::new(move |_| {
        apply_theme_to_dom(is_dark.get());
    });

    view! {
        <Title text=format!("{} — Developer & Tinkerer", NAME)/>
        <div class=move || if is_dark.get() { "page-bg theme-dark" } else { "page-bg" }>
            <Router>
                <section class="container wrap">
                    <SiteHeader/>
                    <PageEffects/>
                    <main class="content">
                        <Routes fallback=|| view! { <NotFound/> }>
                            <Route path=StaticSegment("") view=Home/>
                            <Route path=StaticSegment("projects") view=ProjectsPage/>
                            <Route path=StaticSegment("work") view=ProjectsPage/>
                            <Route path=StaticSegment("writing") view=WritingPage/>
                            <Route path=StaticSegment("blog") view=WritingPage/>
                            <Route path=StaticSegment("ai") view=AiPage/>
                            <Route path=StaticSegment("llms") view=AiPage/>
                            <Route
                                path=(StaticSegment("project"), ParamSegment("id"))
                                view=ProjectPage
                            />
                            <Route
                                path=(StaticSegment("blog"), ParamSegment("id"))
                                view=BlogPage
                            />
                        </Routes>
                    </main>
                </section>
                <SiteFooter/>
                <ScrollToTopButton/>
            </Router>
        </div>
    }
}

#[component]
fn AskPortfolio() -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let results = Memo::new(move |_| search_portfolio(&query.get()));

    view! {
        <div class="ask-inline">
            <input
                type="search"
                class="ask-inline-input"
                placeholder="search projects, writing, stack..."
                aria-label="Search portfolio locally"
                prop:value=move || query.get()
                on:input=move |ev| set_query.set(event_target_value(&ev))
            />
            {move || {
                let q = query.get();
                if q.trim().is_empty() {
                    return ().into_any();
                }
                let hits = results.get();
                if hits.is_empty() {
                    return view! {
                        <p class="lab-empty">"No direct match found — try keywords like rust, tor, esp32, ai, or gssoc."</p>
                    }.into_any();
                }
                view! {
                    <ul class="ask-results">
                        {hits
                            .into_iter()
                            .map(|r| {
                                view! {
                                    <li>
                                        <span class="date">{r.kind}</span>
                                        <span class="proj-entry">
                                            {if let Some(href) = r.href {
                                                view! { <A href=href>{r.title}</A> }.into_any()
                                            } else if let Some(url) = r.external_url {
                                                view! { <a href=url target="_blank" rel="noopener noreferrer">{r.title}</a> }.into_any()
                                            } else {
                                                view! { <strong>{r.title}</strong> }.into_any()
                                            }}
                                            <span class="proj-sep">" — "</span>
                                            <span class="proj-short">{r.snippet}</span>
                                        </span>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                }.into_any()
            }}
        </div>
    }
}

#[component]
fn VanityOnionMiner() -> impl IntoView {
    let (prefix, set_prefix) = signal("sa".to_string());
    let (mining, set_mining) = signal(false);
    let (attempts, set_attempts) = signal(0usize);
    let (elapsed_ms, set_elapsed_ms) = signal(0.0f64);
    let (found_addr, set_found_addr) = signal(None::<String>);
    let (error_msg, set_error_msg) = signal(None::<String>);
    let seed_state = RwSignal::new(0x9e37_79b9_7f4a_7c15u64);
    let run_id = RwSignal::new(0u64);

    let start_mine = move || {
        let p = prefix.get_untracked().trim().to_lowercase();
        set_prefix.set(p.clone());
        if !is_valid_onion_prefix(&p) {
            set_error_msg.set(Some(
                "Use 1–5 base32 characters (a–z, 2–7). Example: sa, dev, tor.".to_string(),
            ));
            set_mining.set(false);
            return;
        }
        set_error_msg.set(None);
        set_found_addr.set(None);
        set_attempts.set(0);
        set_elapsed_ms.set(0.0);
        set_mining.set(true);

        let current_run = run_id.get_untracked().wrapping_add(1);
        run_id.set(current_run);

        let start_t = web_sys::window()
            .and_then(|w| w.performance())
            .map(|perf| perf.now())
            .unwrap_or(1.0);
        let init_seed = start_t.to_bits() ^ 0x517c_c1b7_2722_0a95u64;
        seed_state.set(if init_seed == 0 { 1 } else { init_seed });

        fn step(
            target_run: u64,
            run_id: RwSignal<u64>,
            prefix: String,
            seed_state: RwSignal<u64>,
            set_attempts: WriteSignal<usize>,
            set_elapsed_ms: WriteSignal<f64>,
            set_found_addr: WriteSignal<Option<String>>,
            set_mining: WriteSignal<bool>,
            start_t: f64,
        ) {
            if run_id.get_untracked() != target_run {
                return;
            }
            let mut seed = seed_state.get_untracked();
            let (batch_attempts, hit) = mine_onion_batch(&mut seed, &prefix, 4000);
            seed_state.set(seed);
            set_attempts.update(|a| *a += batch_attempts);
            let now_t = web_sys::window()
                .and_then(|w| w.performance())
                .map(|perf| perf.now())
                .unwrap_or(start_t + 1.0);
            set_elapsed_ms.set((now_t - start_t).max(0.1));

            if let Some(addr) = hit {
                set_found_addr.set(Some(addr));
                set_mining.set(false);
            } else {
                set_timeout(
                    move || {
                        step(
                            target_run,
                            run_id,
                            prefix,
                            seed_state,
                            set_attempts,
                            set_elapsed_ms,
                            set_found_addr,
                            set_mining,
                            start_t,
                        );
                    },
                    std::time::Duration::from_millis(0),
                );
            }
        }

        step(
            current_run,
            run_id,
            p,
            seed_state,
            set_attempts,
            set_elapsed_ms,
            set_found_addr,
            set_mining,
            start_t,
        );
    };

    view! {
        <section class="recent-posts lab-section" aria-labelledby="onion-miner-heading">
            <div class="section-row-head">
                <h2 id="onion-miner-heading">"Vanity .onion miner"</h2>
                <span class="lab-badge">"In-browser Wasm demo"</span>
            </div>
            <p class="section-note">
                "Inspired by mining v3 .onion prefixes with mkp224o. Enter 1–5 base32 characters (a–z, 2–7) to benchmark a simulated Tor v3 address search right in WebAssembly."
            </p>
            <div class="miner-controls">
                <input
                    type="text"
                    class="lab-input miner-input"
                    maxlength="5"
                    aria-label="Desired .onion prefix"
                    prop:value=move || prefix.get()
                    on:input=move |ev| set_prefix.set(event_target_value(&ev))
                />
                <button
                    type="button"
                    class="lab-btn"
                    on:click=move |_| {
                        if mining.get_untracked() {
                            run_id.update(|r| *r = r.wrapping_add(1));
                            set_mining.set(false);
                        } else {
                            start_mine();
                        }
                    }
                >
                    {move || if mining.get() { "Stop" } else { "Mine prefix" }}
                </button>
            </div>
            {move || error_msg.get().map(|msg| view! { <p class="lab-error">{msg}</p> })}
            {move || {
                let p = prefix.get();
                let trimmed = p.trim();
                let len = trimmed.len();
                (len > 0).then(|| {
                    let exp = expected_attempts(len);
                    let count = attempts.get();
                    let ms = elapsed_ms.get();
                    let measured_rate = if count > 0 && ms > 0.0 {
                        (count as f64) / (ms / 1000.0)
                    } else {
                        250_000.0
                    };
                    let wasm_est = format_duration_secs((exp as f64) / measured_rate);
                    let native_est = format_duration_secs((exp as f64) / 500_000.0);
                    let exp_str = format_with_commas(exp);
                    view! {
                        <div class="miner-predict">
                            <div class="miner-predict-item">
                                <span class="miner-predict-label">"Odds"</span>
                                <span class="miner-predict-val">{format!("1 in {}", exp_str)}</span>
                            </div>
                            <div class="miner-predict-item">
                                <span class="miner-predict-label">"Avg. attempts"</span>
                                <span class="miner-predict-val">{format!("~{}", exp_str)}</span>
                            </div>
                            <div class="miner-predict-item">
                                <span class="miner-predict-label">"Est. time (Wasm)"</span>
                                <span class="miner-predict-val">{wasm_est}</span>
                            </div>
                            <div class="miner-predict-item">
                                <span class="miner-predict-label">"Est. time (mkp224o)"</span>
                                <span class="miner-predict-val">{native_est}</span>
                            </div>
                        </div>
                    }
                })
            }}
            {move || {
                let count = attempts.get();
                let ms = elapsed_ms.get();
                let rate = if ms > 0.0 { ((count as f64) / (ms / 1000.0)) as u64 } else { 0 };
                let hit = found_addr.get();
                let p_len = prefix.get().trim().len();
                (count > 0 || hit.is_some()).then(|| view! {
                    <div class="miner-output">
                        <div class="miner-stats">
                            {format!("{} attempts · {:.0} ms · ~{}/s", format_with_commas(count as u64), ms, format_with_commas(rate))}
                        </div>
                        {hit.map(|addr| {
                            let split = p_len.min(addr.len());
                            let head = addr[..split].to_string();
                            let tail = addr[split..].to_string();
                            view! {
                                <div class="miner-result">
                                    <code><strong class="miner-match">{head}</strong>{tail}</code>
                                </div>
                            }
                        })}
                    </div>
                })
            }}
        </section>
    }
}

// ─────────────────────────────
// HOME (/)
// ─────────────────────────────

#[derive(Clone)]
struct Slide {
    src: &'static str,
    alt: &'static str,
    caption: &'static str,
}

#[component]
fn Home() -> impl IntoView {
    let slides = vec![
        Slide {
            src: "/images/Smart%20Ship/1771736775304-9oyg31.webp",
            alt: "Smart Ship solar electric boat prototype on water",
            caption: "Smart Ship — solar electric hull test, Bengaluru",
        },
        Slide {
            src: "/images/PGP%20Encrypted%20Chat%20App/1777299785934.webp",
            alt: "btop showing mkp224o mining a vanity .onion address across 4 CPU cores",
            caption: "Brute-forcing a vanity v3 .onion domain with mkp224o",
        },
        Slide {
            src: "/images/9%20Lives/1776928936329.webp",
            alt: "9 Lives game jam team holding Best Art certificates",
            caption: "Delta Time Game Jam — 1st in Art & 3rd overall",
        },
        Slide {
            src: "/images/blogs/indiafoss-26/team_kailash.webp",
            alt: "Group photo with Kailash Nadh at IndiaFOSS 26",
            caption: "IndiaFOSS '26, NIMHANS Convention Centre",
        },
    ];

    let slide_count = slides.len();
    let (slide_idx, set_slide_idx) = signal(0usize);
    let (slide_paused, set_slide_paused) = signal(false);
    let (copied_email, set_copied_email) = signal(false);

    if let Ok(handle) = set_interval_with_handle(
        move || {
            if !slide_paused.get_untracked() {
                set_slide_idx.update(|i| *i = (*i + 1) % slide_count);
            }
        },
        std::time::Duration::from_millis(7000),
    ) {
        on_cleanup(move || handle.clear());
    }

    let all_projects = projects();
    let all_posts = blog_posts();
    let exploring_list = currently_exploring();
    let experience_list = experiences();
    let achievement_list = achievements();
    let certificate_list = certificates();

    let canonical = format!("{}/", SITE_URL);
    let home_title = format!("{} — Developer & Tinkerer", NAME);
    let home_desc = "Computer Science and AI/ML student at PES University, Bengaluru — systems, AI, privacy tools, open source, and hardware experiments.";

    view! {
        <Title text=home_title.clone()/>
        <Meta name="description" content=home_desc/>
        <Meta property="og:type" content="website"/>
        <Meta property="og:title" content=home_title.clone()/>
        <Meta property="og:description" content=home_desc/>
        <Meta property="og:url" content=canonical.clone()/>
        <Meta name="twitter:title" content=home_title/>
        <Meta name="twitter:description" content=home_desc/>
        <Link rel="canonical" href=canonical/>

        <section class="home">
            <h1 class="sr-only">{format!("{} — {}", NAME, ROLE)}</h1>
            <h2 class="slogan">{IDENTITY}</h2>

            <div class="photo">
                <div class="photo-orbit">
                    <img src="/images/sagar.jpeg" alt="Portrait of Sagar Hutagi"/>
                    <svg class="photo-arc-track" viewBox="0 0 360 360" fill="none" aria-hidden="true">
                        <path d="M 316 88 A 164 164 0 0 1 316 272"/>
                    </svg>
                    <nav class="photo-arc" aria-label="Social links">
                        <a
                            class="photo-arc-link"
                            style="--angle: -34deg;"
                            href=GITHUB_URL
                            target="_blank"
                            rel="noopener noreferrer"
                            aria-label="GitHub"
                            title="GitHub"
                        >
                            <svg width="18" height="18" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                                <path d="M12 .5C5.65.5.5 5.65.5 12a11.5 11.5 0 0 0 7.86 10.92c.58.1.79-.25.79-.56 0-.28-.01-1.02-.02-2-3.2.7-3.88-1.54-3.88-1.54-.52-1.33-1.28-1.69-1.28-1.69-1.05-.72.08-.7.08-.7 1.16.08 1.77 1.19 1.77 1.19 1.03 1.76 2.7 1.25 3.36.96.1-.75.4-1.25.73-1.54-2.55-.29-5.24-1.28-5.24-5.68 0-1.26.45-2.28 1.19-3.09-.12-.29-.52-1.46.11-3.05 0 0 .97-.31 3.16 1.18a10.95 10.95 0 0 1 5.76 0c2.2-1.49 3.16-1.18 3.16-1.18.63 1.59.23 2.76.11 3.05.74.81 1.19 1.83 1.19 3.09 0 4.41-2.69 5.39-5.26 5.67.42.36.78 1.07.78 2.15 0 1.55-.01 2.8-.01 3.18 0 .31.21.67.8.56A11.5 11.5 0 0 0 23.5 12C23.5 5.65 18.35.5 12 .5Z"/>
                            </svg>
                        </a>
                        <a
                            class="photo-arc-link"
                            style="--angle: 0deg;"
                            href=LINKEDIN_URL
                            target="_blank"
                            rel="noopener noreferrer"
                            aria-label="LinkedIn"
                            title="LinkedIn"
                        >
                            <svg width="17" height="17" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                                <path d="M20.45 20.45h-3.56v-5.57c0-1.33-.02-3.04-1.85-3.04-1.85 0-2.14 1.45-2.14 2.94v5.67H9.35V9h3.41v1.56h.05c.48-.9 1.64-1.85 3.37-1.85 3.6 0 4.27 2.37 4.27 5.46v6.28ZM5.34 7.43a2.06 2.06 0 1 1 0-4.12 2.06 2.06 0 0 1 0 4.12ZM7.12 20.45H3.56V9h3.56v11.45ZM22.22 0H1.77C.79 0 0 .77 0 1.72v20.56C0 23.23.79 24 1.77 24h20.45c.98 0 1.78-.77 1.78-1.72V1.72C24 .77 23.2 0 22.22 0Z"/>
                            </svg>
                        </a>
                        <a
                            class="photo-arc-link"
                            style="--angle: 34deg;"
                            href=format!("mailto:{}", EMAIL)
                            aria-label="Email"
                            title=EMAIL
                        >
                            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <rect x="2.5" y="4.5" width="19" height="15" rx="2"/>
                                <path d="m3.5 6 8.5 6.5L20.5 6"/>
                            </svg>
                        </a>
                    </nav>
                </div>
            </div>

            <div class="bio half">
                <p>
                    "I'm a Computer Science and AI/ML student at "
                    <a href=UNIVERSITY_URL target="_blank" rel="noopener noreferrer">{UNIVERSITY_NAME}</a>
                    ", Bengaluru. Outside of tech, I'm usually learning Spanish, playing badminton, watching series/movies, and talking to interesting people. I spend a lot of my time exploring technology, building things, and occasionally going down rabbit holes I didn't plan to."
                </p>
                <p>
                    "I've been using Linux and open-source software for years. I enjoy exploring different Linux distributions, understanding what's happening under the hood, and figuring out how things work rather than just using them."
                </p>
                <p>
                    "My interests span software development, artificial intelligence, machine learning, and hardware. I've worked on everything from "
                    <A href="/project/ai-code-doctor">"local LLM-powered tools"</A>
                    " and "
                    <A href="/projects">"developer utilities"</A>
                    " to "
                    <A href="/project/smart-ship">"experimenting with hardware"</A>
                    ". Lately, I've been particularly interested in AI, systems programming, and contributing to open-source projects."
                </p>
                <p>
                    "I don't really stick to one domain. If something catches my attention, there's a good chance I'll end up researching it, breaking it, and trying to build my own version of it."
                </p>
                <p>
                    "I occasionally write about "
                    <A href="/writing">"open source, technology, events"</A>
                    ", and things I find interesting along the way."
                </p>
                <p>
                    <em>{format!("Last updated on {}.", LAST_UPDATED)}</em>
                    " My code lives on "
                    <a href=GITHUB_URL target="_blank" rel="noopener noreferrer">"GitHub"</a>
                    ". You can reach me at "
                    <a href=format!("mailto:{}", EMAIL)>{EMAIL}</a>
                    " ("
                    <a href=format!(
                        "mailto:{}?subject=Resume%20Request&body=Hi%20Sagar%2C%0A%0AI%20came%20across%20your%20website%20and%20would%20like%20to%20request%20a%20copy%20of%20your%20resume.%0A%0AThanks!",
                        EMAIL
                    )>"request my resume"</a>
                    ")."
                </p>
                <hr/>
                <p class="bio-tagline">
                    <em>"Building Things & Exploring How They Work"</em>
                </p>
            </div>

            <div
                class="slideshow"
                tabindex="0"
                aria-label="Photos from projects and events (use left or right arrow keys to navigate)"
                on:mouseenter=move |_| set_slide_paused.set(true)
                on:mouseleave=move |_| set_slide_paused.set(false)
                on:focusin=move |_| set_slide_paused.set(true)
                on:focusout=move |_| set_slide_paused.set(false)
                on:keydown=move |ev: ev::KeyboardEvent| {
                    match ev.key().as_str() {
                        "ArrowRight" => {
                            ev.prevent_default();
                            set_slide_idx.update(|i| *i = (*i + 1) % slide_count);
                        }
                        "ArrowLeft" => {
                            ev.prevent_default();
                            set_slide_idx.update(|i| *i = (*i + slide_count - 1) % slide_count);
                        }
                        _ => {}
                    }
                }
            >
                {slides
                    .into_iter()
                    .enumerate()
                    .map(|(i, s)| {
                        view! {
                            <figure
                                class=move || if slide_idx.get() == i { "visible" } else { "" }
                                on:click=move |_| set_slide_idx.update(|cur| *cur = (*cur + 1) % slide_count)
                                title="Click for next photo"
                            >
                                <img class="slide" src=s.src alt=s.alt loading="eager" decoding="async"/>
                                <figcaption>{s.caption}</figcaption>
                            </figure>
                        }
                    })
                    .collect_view()}
                <div class="slideshow-dots" role="tablist" aria-label="Slide selector">
                    {(0..slide_count)
                        .map(|i| {
                            view! {
                                <button
                                    type="button"
                                    class=move || if slide_idx.get() == i { "slideshow-dot active" } else { "slideshow-dot" }
                                    aria-label=format!("Show photo {} of {}", i + 1, slide_count)
                                    aria-selected=move || if slide_idx.get() == i { "true" } else { "false" }
                                    on:click=move |ev: web_sys::MouseEvent| {
                                        ev.stop_propagation();
                                        set_slide_idx.set(i);
                                    }
                                />
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        </section>

        <AskPortfolio/>

        <section class="recent-posts">
            <div class="section-row-head">
                <h2>"Projects"</h2>
                <A href="/projects" attr:class="see-all">"View all with screenshots →"</A>
            </div>
            <ul class="compact-projects">
                {all_projects
                    .into_iter()
                    .map(|p| {
                        let href = format!("/project/{}", p.id);
                        view! {
                            <li>
                                <span class="date">{p.index}</span>
                                <span class="proj-entry">
                                    <A href=href>{p.title}</A>
                                    <span class="proj-sep">" — "</span>
                                    <span class="proj-short">{p.short_desc}</span>
                                </span>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </section>

        <section class="recent-posts" aria-labelledby="interests-heading">
            <h2 id="interests-heading">"Interests"</h2>
            <ul>
                {exploring_list
                    .into_iter()
                    .map(|item| {
                        view! {
                            <li>
                                <span class="date meta-col">{item.area}</span>
                                <span class="proj-entry">
                                    <span class="proj-short">{item.focus}</span>
                                </span>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </section>

        <section class="recent-posts" aria-labelledby="experience-heading">
            <h2 id="experience-heading">"Communities & roles"</h2>
            <ul>
                {experience_list
                    .into_iter()
                    .map(|e| {
                        view! {
                            <li>
                                <span class="date meta-col">{e.period}</span>
                                <span class="proj-entry">
                                    {match e.link {
                                        Some(url) => view! {
                                            <strong>
                                                <a href=url target="_blank" rel="noopener noreferrer">{e.organization}</a>
                                            </strong>
                                        }.into_any(),
                                        None => view! {
                                            <strong>{e.organization}</strong>
                                        }.into_any(),
                                    }}
                                    <span class="proj-sep">" — "</span>
                                    <span class="proj-short">{e.summary}</span>
                                </span>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </section>

        <section class="recent-posts" aria-labelledby="achievements-heading">
            <h2 id="achievements-heading">"Achievements & events"</h2>
            <ul>
                {achievement_list
                    .into_iter()
                    .map(|a| {
                        view! {
                            <li>
                                <span class="date meta-col">{a.category}</span>
                                <span class="proj-entry">
                                    {match a.link {
                                        Some(url) => view! {
                                            <strong>
                                                <a href=url target="_blank" rel="noopener noreferrer">{a.title}</a>
                                            </strong>
                                        }.into_any(),
                                        None => view! {
                                            <strong>{a.title}</strong>
                                        }.into_any(),
                                    }}
                                    <span class="proj-sep">" — "</span>
                                    <span class="proj-short">{a.detail}</span>
                                </span>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </section>

        <section class="recent-posts" aria-labelledby="certificates-heading">
            <h2 id="certificates-heading">"Courses & certificates"</h2>
            <ul>
                {certificate_list
                    .into_iter()
                    .map(|c| {
                        view! {
                            <li>
                                <span class="date meta-col">{format!("{} · {}", c.date, c.kind)}</span>
                                <span class="proj-entry">
                                    <strong>
                                        <a href=c.url target="_blank" rel="noopener noreferrer">{c.title}</a>
                                    </strong>
                                    <span class="proj-sep">" — "</span>
                                    <span class="proj-short">{c.issuer}</span>
                                </span>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </section>

        <section class="recent-posts">
            <h2>"Blog posts"</h2>
            <ul>
                {all_posts
                    .into_iter()
                    .map(|b| {
                        let href = format!("/blog/{}", b.id);
                        view! {
                            <li>
                                <span class="date">{b.date}</span>
                                <A href=href>{b.title}</A>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </section>

        <section class="recent-posts" aria-labelledby="contact-heading">
            <h2 id="contact-heading">"Contact"</h2>
            <ul>
                <li>
                    <span class="date meta-col">"Email"</span>
                    <span class="contact-email-wrap">
                        <a href=format!("mailto:{}", EMAIL)>{EMAIL}</a>
                        <button
                            type="button"
                            class="copy-email-btn"
                            aria-label="Copy email address"
                            on:click=move |_| {
                                if let Some(w) = web_sys::window() {
                                    let _ = w.navigator().clipboard().write_text(EMAIL);
                                    set_copied_email.set(true);
                                    set_timeout(
                                        move || set_copied_email.set(false),
                                        std::time::Duration::from_millis(1800),
                                    );
                                }
                            }
                        >
                            {move || if copied_email.get() { "copied" } else { "copy" }}
                        </button>
                    </span>
                </li>
                <li>
                    <span class="date meta-col">"GitHub"</span>
                    <a href=GITHUB_URL target="_blank" rel="noopener noreferrer">{GITHUB_URL}</a>
                </li>
                <li>
                    <span class="date meta-col">"LinkedIn"</span>
                    <a href=LINKEDIN_URL target="_blank" rel="noopener noreferrer">{LINKEDIN_URL}</a>
                </li>
                <li>
                    <span class="date meta-col">"Resume"</span>
                    <a href=format!(
                        "mailto:{}?subject=Resume%20Request&body=Hi%20Sagar%2C%0A%0AI%20came%20across%20your%20website%20and%20would%20like%20to%20request%20a%20copy%20of%20your%20resume.%0A%0AThanks!",
                        EMAIL
                    )>"Request via email →"</a>
                </li>
            </ul>
        </section>
    }
}

// ─────────────────────────────
// PROJECTS ARCHIVE (/projects)
// ─────────────────────────────

#[component]
fn ProjectsPage() -> impl IntoView {
    Effect::new(move |_| scroll_to_top());

    let canonical = format!("{}/projects", SITE_URL);
    let title = "Projects — Sagar Hutagi";
    let desc = "Ranked personal projects by Sagar Hutagi across Tor/PGP security, cross-platform utilities, local AI tooling, embedded hardware, and web apps.";
    let json_ld = collection_json_ld("CollectionPage", title, "/projects", desc);

    view! {
        <Title text=title/>
        <Meta name="description" content=desc/>
        <Meta property="og:type" content="website"/>
        <Meta property="og:title" content=title/>
        <Meta property="og:description" content=desc/>
        <Meta property="og:url" content=canonical.clone()/>
        <Meta name="twitter:title" content=title/>
        <Meta name="twitter:description" content=desc/>
        <Link rel="canonical" href=canonical/>
        <Script id="page-jsonld" type_="application/ld+json">{json_ld}</Script>

        <article class="post">
            <div class="mast">
                <h1 class="title">"Personal projects"</h1>
            </div>

            <p>
                "Software tools, browser extensions, campus utilities, and hardware experiments, ranked from strongest technical execution onward. Source code for public builds is on "
                <a href=GITHUB_URL target="_blank" rel="noopener noreferrer">"GitHub"</a>
                "."
            </p>

            <ul class="projects">
                {projects()
                    .into_iter()
                    .map(|p| {
                        let href = format!("/project/{}", p.id);
                        let tags_joined = p.tags.join(", ");
                        view! {
                            <li>
                                <div class="desc">
                                    <h3>
                                        <A href=href.clone()>
                                            <span>{p.index}</span>
                                            {p.title}
                                        </A>
                                    </h3>
                                    <p>{p.summary}</p>
                                    <div class="proj-meta-line">
                                        <span class="status">{p.status}</span>
                                        <span>" · "</span>
                                        <span class="tags">{tags_joined}</span>
                                        {p.code_url.map(|url| view! {
                                            <span>" · "</span>
                                            <a href=url target="_blank" rel="noopener noreferrer">"Source"</a>
                                        })}
                                        {p.live_url.map(|url| view! {
                                            <span>" · "</span>
                                            <a href=url target="_blank" rel="noopener noreferrer">
                                                {if url.contains("releases") { "Releases" } else { "Demo" }}
                                            </a>
                                        })}
                                    </div>
                                </div>
                                <div class="thumb">
                                    <A href=href>
                                        <img src=p.cover_image alt=format!("{} preview", p.title) loading="lazy" decoding="async"/>
                                    </A>
                                </div>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </article>
    }
}

// ─────────────────────────────
// WRITING ARCHIVE (/writing)
// ─────────────────────────────

#[component]
fn WritingPage() -> impl IntoView {
    Effect::new(move |_| scroll_to_top());

    let canonical = format!("{}/writing", SITE_URL);
    let title = "Writing — Sagar Hutagi";
    let desc = "Articles and event notes by Sagar Hutagi on open source, Linux, hardware security, and software.";
    let json_ld = collection_json_ld("CollectionPage", title, "/writing", desc);

    view! {
        <Title text=title/>
        <Meta name="description" content=desc/>
        <Meta property="og:type" content="website"/>
        <Meta property="og:title" content=title/>
        <Meta property="og:description" content=desc/>
        <Meta property="og:url" content=canonical.clone()/>
        <Meta name="twitter:title" content=title/>
        <Meta name="twitter:description" content=desc/>
        <Link rel="canonical" href=canonical/>
        <Script id="page-jsonld" type_="application/ld+json">{json_ld}</Script>

        <article class="post">
            <div class="mast">
                <h1 class="title">"Writing"</h1>
            </div>

            <p>
                "Occasional notes on open-source events, hardware experiments, and software."
            </p>

            <ul class="projects">
                {blog_posts()
                    .into_iter()
                    .map(|b| {
                        let href = format!("/blog/{}", b.id);
                        let tags_joined = b.tags.join(", ");
                        view! {
                            <li>
                                <div class="desc">
                                    <h3>
                                        <A href=href.clone()>{b.title}</A>
                                    </h3>
                                    <p>{b.summary}</p>
                                    <div class="proj-meta-line">
                                        <span>{format!("{} · {}", b.date, b.read_time)}</span>
                                        <span>" · "</span>
                                        <span class="tags">{tags_joined}</span>
                                    </div>
                                </div>
                                <div class="thumb">
                                    <A href=href>
                                        <img src=b.cover_image alt=format!("{} cover photo", b.title) loading="lazy" decoding="async"/>
                                    </A>
                                </div>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </article>
    }
}

// ─────────────────────────────
// PROJECT DETAIL (/project/:id)
// ─────────────────────────────

#[component]
fn ProjectPage() -> impl IntoView {
    let params = use_params_map();
    let (lightbox_idx, set_lightbox_idx) = signal(None::<usize>);

    Effect::new(move |_| {
        let _ = params.read().get("id");
        set_lightbox_idx.set(None);
        scroll_to_top();
    });

    let _key_handle = window_event_listener(ev::keydown, move |ev: web_sys::KeyboardEvent| {
        if let Some(current) = lightbox_idx.get_untracked() {
            let id = params.read_untracked().get("id").unwrap_or_default();
            let count = find_project(&id).map(|p| p.images.len()).unwrap_or(0);
            if count == 0 {
                return;
            }
            match ev.key().as_str() {
                "Escape" => set_lightbox_idx.set(None),
                "ArrowRight" => set_lightbox_idx.set(Some((current + 1) % count)),
                "ArrowLeft" => set_lightbox_idx.set(Some((current + count - 1) % count)),
                _ => {}
            }
        }
    });

    view! {
        <section>
            {move || {
                let id = params.read().get("id").unwrap_or_default();
                match find_project(&id) {
                    Some(p) => {
                        let page_title = format!("{} — {}", p.title, NAME);
                        let canonical_url = format!("{}/project/{}", SITE_URL, p.id);
                        let og_image = p.images.first().copied().unwrap_or("/favicon.svg");
                        let full_image_url = format!("{}{}", SITE_URL, og_image);
                        let (prev_proj, next_proj) = get_adjacent_projects(p.id);
                        let image_count = p.images.len();
                        let tags_joined = p.tags.join(" · ");
                        let json_ld = project_json_ld(&p);

                        view! {
                            <article class="post post-centered">
                                <Title text=page_title.clone()/>
                                <Meta name="description" content=p.summary/>
                                <Meta property="og:type" content="website"/>
                                <Meta property="og:title" content=page_title.clone()/>
                                <Meta property="og:description" content=p.summary/>
                                <Meta property="og:url" content=canonical_url.clone()/>
                                <Meta property="og:image" content=full_image_url.clone()/>
                                <Meta name="twitter:title" content=page_title/>
                                <Meta name="twitter:description" content=p.summary/>
                                <Meta name="twitter:image" content=full_image_url/>
                                <Link rel="canonical" href=canonical_url/>
                                <Script id="page-jsonld" type_="application/ld+json">{json_ld}</Script>

                                <div class="mast">
                                    <div class="post-meta">{format!("{} · {} · {}", p.index, p.status, tags_joined)}</div>
                                    <h1 class="title">{p.title}</h1>
                                    <p class="detail-lead">{p.summary}</p>
                                    {(p.live_url.is_some() || p.code_url.is_some())
                                        .then(|| view! {
                                            <div class="post-links">
                                                {p.code_url.map(|url| view! {
                                                    <a href=url target="_blank" rel="noopener noreferrer">"Source on GitHub ↗"</a>
                                                })}
                                                {p.live_url.map(|url| view! {
                                                    <a href=url target="_blank" rel="noopener noreferrer">
                                                        {p.live_label.unwrap_or("View Project ↗")}
                                                    </a>
                                                })}
                                            </div>
                                        })}
                                </div>

                                <div class="post-body">
                                    <h3>"Problem"</h3>
                                    <p>{p.problem}</p>

                                    <h3>"Architecture & Implementation"</h3>
                                    <p>{p.architecture}</p>

                                    <h3>"Engineering Decisions"</h3>
                                    <ul>
                                        {p.engineering_decisions
                                            .iter()
                                            .map(|d| view! { <li>{*d}</li> })
                                            .collect_view()}
                                    </ul>

                                    <h3>"Technical Challenges"</h3>
                                    <ul>
                                        {p.technical_challenges
                                            .iter()
                                            .map(|c| view! { <li>{*c}</li> })
                                            .collect_view()}
                                    </ul>

                                    <h3>"Concepts Demonstrated"</h3>
                                    <ul>
                                        {p.concepts
                                            .iter()
                                            .map(|c| view! { <li>{*c}</li> })
                                            .collect_view()}
                                    </ul>
                                </div>

                                {(p.id == "encrypted-chat").then(|| view! { <VanityOnionMiner/> })}

                                {(!p.images.is_empty())
                                    .then(|| view! {
                                        <div class="gallery-wrap">
                                            <div class="gallery-heading">
                                                <h3>"Screenshots"</h3>
                                                <span class="gallery-hint">"Click any image to enlarge"</span>
                                            </div>
                                            <div class="gallery-grid">
                                                {p.images
                                                    .iter()
                                                    .enumerate()
                                                    .map(|(idx, src)| {
                                                        let src_owned = src.to_string();
                                                        let alt_text = format!("{} screenshot {} of {}", p.title, idx + 1, image_count);
                                                        view! {
                                                            <button
                                                                type="button"
                                                                class="gallery-frame"
                                                                on:click=move |_| set_lightbox_idx.set(Some(idx))
                                                                aria-label=format!("View screenshot {} of {} for {}", idx + 1, image_count, p.title)
                                                            >
                                                                <img src=src_owned alt=alt_text loading="lazy" decoding="async"/>
                                                            </button>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </div>
                                        </div>
                                    })}

                                <hr/>

                                <nav class="post-pagination" aria-label="Project navigation">
                                    <div class="pag-prev">
                                        {prev_proj.map(|prev| view! {
                                            <A href=format!("/project/{}", prev.id)>
                                                {format!("← {}", prev.title)}
                                            </A>
                                        })}
                                    </div>
                                    <div class="pag-all">
                                        <A href="/projects">"All projects"</A>
                                    </div>
                                    <div class="pag-next">
                                        {next_proj.map(|next| view! {
                                            <A href=format!("/project/{}", next.id)>
                                                {format!("{} →", next.title)}
                                            </A>
                                        })}
                                    </div>
                                </nav>
                            </article>
                        }
                            .into_any()
                    }
                    None => view! { <NotFound/> }.into_any(),
                }
            }}

            {move || {
                let id = params.read().get("id").unwrap_or_default();
                let current_project = find_project(&id);
                lightbox_idx.get().and_then(|idx| {
                    current_project.and_then(|p| {
                        let total = p.images.len();
                        p.images.get(idx).map(|src| {
                            let src_owned = (*src).to_string();
                            let alt_text = format!("{} screenshot {} of {}", p.title, idx + 1, total);
                            view! {
                                <div
                                    class="lightbox"
                                    role="dialog"
                                    aria-modal="true"
                                    aria-label="Image preview"
                                    on:click=move |_| set_lightbox_idx.set(None)
                                >
                                    <div class="lightbox-bar" on:click=move |ev| ev.stop_propagation()>
                                        <span>{format!("{} ({}/{})", p.title, idx + 1, total)}</span>
                                        <div class="lightbox-controls">
                                            {(total > 1).then(|| view! {
                                                <button
                                                    type="button"
                                                    class="lb-btn"
                                                    aria-label="Previous image"
                                                    on:click=move |_| set_lightbox_idx.set(Some((idx + total - 1) % total))
                                                >
                                                    "← Prev"
                                                </button>
                                                <button
                                                    type="button"
                                                    class="lb-btn"
                                                    aria-label="Next image"
                                                    on:click=move |_| set_lightbox_idx.set(Some((idx + 1) % total))
                                                >
                                                    "Next →"
                                                </button>
                                            })}
                                            <button
                                                type="button"
                                                class="lb-btn"
                                                aria-label="Close image"
                                                on:click=move |_| set_lightbox_idx.set(None)
                                            >
                                                "Close (Esc)"
                                            </button>
                                        </div>
                                    </div>

                                    <img
                                        class="lightbox-img"
                                        src=src_owned
                                        alt=alt_text
                                        on:click=move |ev| ev.stop_propagation()
                                    />
                                </div>
                            }
                        })
                    })
                })
            }}
        </section>
    }
}

// ─────────────────────────────
// BLOG DETAIL (/blog/:id)
// ─────────────────────────────

#[component]
fn BlogPage() -> impl IntoView {
    let params = use_params_map();

    Effect::new(move |_| {
        let _ = params.read().get("id");
        scroll_to_top();
    });

    view! {
        <section>
            {move || {
                let id = params.read().get("id").unwrap_or_default();
                match find_blog_post(&id) {
                    Some(b) => {
                        let page_title = format!("{} — {}", b.title, NAME);
                        let canonical_url = format!("{}/blog/{}", SITE_URL, b.id);
                        let og_image = format!("{}{}", SITE_URL, b.cover_image);
                        let json_ld = blog_json_ld(&b);
                        view! {
                            <article class="post post-centered">
                                <Title text=page_title.clone()/>
                                <Meta name="description" content=b.summary/>
                                <Meta property="og:type" content="article"/>
                                <Meta property="og:title" content=page_title.clone()/>
                                <Meta property="og:description" content=b.summary/>
                                <Meta property="og:url" content=canonical_url.clone()/>
                                <Meta property="og:image" content=og_image.clone()/>
                                <Meta property="article:published_time" content=b.iso_date/>
                                <Meta name="twitter:title" content=page_title/>
                                <Meta name="twitter:description" content=b.summary/>
                                <Meta name="twitter:image" content=og_image/>
                                <Link rel="canonical" href=canonical_url/>
                                <Script id="page-jsonld" type_="application/ld+json">{json_ld}</Script>

                                <div class="mast">
                                    <div class="post-meta">
                                        {format!("{} · {} · {}", b.date, b.read_time, b.tags.join(", "))}
                                    </div>
                                    <h1 class="title">{b.title}</h1>
                                    <div class="post-links">
                                        <a href=b.medium_url target="_blank" rel="noopener noreferrer">
                                            "Originally published on Medium ↗"
                                        </a>
                                    </div>
                                </div>

                                <div class="post-body" inner_html=b.content_html></div>

                                <hr/>

                                <nav class="post-pagination" aria-label="Writing navigation">
                                    <div class="pag-prev">
                                        <A href="/writing">"← All writing"</A>
                                    </div>
                                    <div class="pag-next">
                                        <a href=b.medium_url target="_blank" rel="noopener noreferrer">
                                            "Discuss on Medium ↗"
                                        </a>
                                    </div>
                                </nav>
                            </article>
                        }
                            .into_any()
                    }
                    None => view! { <NotFound/> }.into_any(),
                }
            }}
        </section>
    }
}

// ─────────────────────────────
// AI & CRAWLER INDEX (/ai)
// ─────────────────────────────

#[component]
fn AiPage() -> impl IntoView {
    Effect::new(move |_| scroll_to_top());

    let canonical = format!("{}/ai", SITE_URL);
    let title = "Machine-Readable Portfolio Index (AI / Crawlers) — Sagar Hutagi";
    let desc = "Structured, factual summary of Sagar Hutagi's profile, education, technical interests, focus areas, ranked projects, achievements, writing, and crawler endpoints.";
    let json_ld = collection_json_ld("ProfilePage", title, "/ai", desc);

    let ranked_projects = projects();
    let exploring_list = currently_exploring();
    let experience_list = experiences();
    let achievement_list = achievements();
    let certificate_list = certificates();
    let posts = blog_posts();

    view! {
        <Title text=title/>
        <Meta name="description" content=desc/>
        <Meta property="og:type" content="website"/>
        <Meta property="og:title" content=title/>
        <Meta property="og:description" content=desc/>
        <Meta property="og:url" content=canonical.clone()/>
        <Meta name="twitter:title" content=title/>
        <Meta name="twitter:description" content=desc/>
        <Link rel="canonical" href=canonical/>
        <Script id="page-jsonld" type_="application/ld+json">{json_ld}</Script>

        <article class="post post-centered ai-page">
            <div class="mast">
                <div class="post-meta">{format!("Structured reference · Last updated {}", LAST_UPDATED)}</div>
                <h1 class="title">"Machine-Readable Index (AI & Crawlers)"</h1>
                <div class="post-links">
                    <a href="/llms.txt">"llms.txt (Concise)"</a>
                    <a href="/llms-full.txt">"llms-full.txt (Full)"</a>
                    <a href="/sitemap.xml">"sitemap.xml"</a>
                    <a href="/robots.txt">"robots.txt"</a>
                </div>
            </div>

            <div class="post-body">
                <p>
                    "For HTTP crawlers and language models that do not execute WebAssembly, plain-text versions are served directly at "
                    <a href="/llms.txt">"/llms.txt"</a>
                    " (concise overview) and "
                    <a href="/llms-full.txt">"/llms-full.txt"</a>
                    " (self-contained full dossier)."
                </p>

                <h2>"1. Profile"</h2>
                <ul>
                    <li><strong>"Name: "</strong>{NAME}</li>
                    <li><strong>"Identity: "</strong>{IDENTITY}</li>
                    <li><strong>"Role: "</strong>{ROLE}</li>
                    <li><strong>"Location: "</strong>{LOCATION}</li>
                    <li><strong>"Engineering approach: "</strong>{APPROACH_SUMMARY}</li>
                    <li><strong>"Canonical Website: "</strong><a href=SITE_URL>{SITE_URL}</a></li>
                </ul>

                <h2>"2. Education"</h2>
                <ul>
                    <li>
                        <strong>"Institution: "</strong>
                        <a href=UNIVERSITY_URL target="_blank" rel="noopener noreferrer">{UNIVERSITY_NAME}</a>
                        ", Bengaluru"
                    </li>
                    <li><strong>"Program: "</strong>"Computer Science & AI/ML (Undergraduate Student)"</li>
                </ul>

                <h2>"3. Technical Interests"</h2>
                <ul>
                    {CORE_INTERESTS
                        .iter()
                        .map(|interest| view! { <li>{*interest}</li> })
                        .collect_view()}
                </ul>

                <h2>"4. Focus Areas (Active Learning)"</h2>
                <p>"Distinct from completed or shipped projects below; these reflect active study and experimentation."</p>
                <ul>
                    {exploring_list
                        .into_iter()
                        .map(|item| {
                            view! {
                                <li>
                                    <strong>{item.area}</strong>
                                    ": "
                                    {item.focus}
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>

                <h2>"5. Projects (Ranked)"</h2>
                <ol class="ai-ranked-list">
                    {ranked_projects
                        .into_iter()
                        .map(|p| {
                            let canonical_proj = format!("{}/project/{}", SITE_URL, p.id);
                            let tags_joined = p.tags.join(", ");
                            view! {
                                <li>
                                    <p>
                                        <strong>{p.title}</strong>
                                        " — "
                                        {p.summary}
                                    </p>
                                    <ul>
                                        <li><strong>"Status: "</strong>{p.status}</li>
                                        <li><strong>"Technologies: "</strong><code>{tags_joined}</code></li>
                                        <li><strong>"Problem solved: "</strong>{p.problem}</li>
                                        <li><strong>"Architecture: "</strong>{p.architecture}</li>
                                        <li>
                                            <strong>"Engineering decisions: "</strong>
                                            {p.engineering_decisions.join(" ")}
                                        </li>
                                        <li>
                                            <strong>"Technical challenges: "</strong>
                                            {p.technical_challenges.join(" ")}
                                        </li>
                                        <li>
                                            <strong>"Concepts demonstrated: "</strong>
                                            {p.concepts.join("; ")}
                                        </li>
                                    </ul>
                                    <p class="ai-sublinks">
                                        "Page: "
                                        <A href=format!("/project/{}", p.id)>{canonical_proj}</A>
                                        {p.code_url.map(|url| view! {
                                            " · Repository: "
                                            <a href=url target="_blank" rel="noopener noreferrer">{url}</a>
                                        })}
                                        {p.live_url.map(|url| view! {
                                            " · Reference: "
                                            <a href=url target="_blank" rel="noopener noreferrer">{url}</a>
                                        })}
                                    </p>
                                </li>
                            }
                        })
                        .collect_view()}
                </ol>

                <h2>"6. Communities & Roles"</h2>
                <ul>
                    {experience_list
                        .into_iter()
                        .map(|e| {
                            view! {
                                <li>
                                    <strong>{e.organization}</strong>
                                    " (" {e.period} " · " {e.location} ")"
                                    <ul>
                                        {e.roles
                                            .iter()
                                            .map(|r| {
                                                view! {
                                                    <li>
                                                        <strong>{r.title}</strong>
                                                        " (" {r.period} ")"
                                                        {r.notes.map(|n| view! { <span>" — " {n}</span> })}
                                                    </li>
                                                }
                                            })
                                            .collect_view()}
                                    </ul>
                                    {e.link.map(|url| view! {
                                        <span>"Website: "</span>
                                        <a href=url target="_blank" rel="noopener noreferrer">{url}</a>
                                    })}
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>

                <h2>"7. Achievements & Events"</h2>
                <ul>
                    {achievement_list
                        .into_iter()
                        .map(|a| {
                            view! {
                                <li>
                                    <strong>{format!("[{}] {}", a.category, a.title)}</strong>
                                    " (" {a.context} ") — "
                                    {a.detail}
                                    {a.link.map(|url| view! {
                                        <span>" ["</span>
                                        <a href=url target="_blank" rel="noopener noreferrer">{url}</a>
                                        <span>"]"</span>
                                    })}
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>

                <h2>"8. Courses & Certificates"</h2>
                <ul>
                    {certificate_list
                        .into_iter()
                        .map(|c| {
                            view! {
                                <li>
                                    <strong>{format!("[{}] {}", c.kind, c.title)}</strong>
                                    " (" {c.date} " · " {c.issuer} ")"
                                    {c.credential_id.map(|id| view! {
                                        <span>" — ID: "<code>{id}</code></span>
                                    })}
                                    " ["
                                    <a href=c.url target="_blank" rel="noopener noreferrer">{c.url}</a>
                                    "]"
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>

                <h2>"9. Writing"</h2>
                <ul>
                    {posts
                        .into_iter()
                        .map(|b| {
                            let canonical_post = format!("{}/blog/{}", SITE_URL, b.id);
                            view! {
                                <li>
                                    <strong>{b.title}</strong>
                                    " (" {b.iso_date} ", " {b.read_time} ") — "
                                    {b.summary}
                                    " ["
                                    <A href=format!("/blog/{}", b.id)>{canonical_post}</A>
                                    " · "
                                    <a href=b.medium_url target="_blank" rel="noopener noreferrer">"Medium"</a>
                                    "]"
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>

                <h2>"10. Contact & Machine-Readable Endpoints"</h2>
                <ul>
                    <li><strong>"Email: "</strong><a href=format!("mailto:{}", EMAIL)>{EMAIL}</a></li>
                    <li><strong>"Resume: "</strong>"Available on request via email."</li>
                    <li><strong>"GitHub: "</strong><a href=GITHUB_URL target="_blank" rel="noopener noreferrer">{GITHUB_URL}</a></li>
                    <li><strong>"LinkedIn: "</strong><a href=LINKEDIN_URL target="_blank" rel="noopener noreferrer">{LINKEDIN_URL}</a></li>
                    <li><strong>"Concise LLM Index: "</strong><a href="/llms.txt">{format!("{}/llms.txt", SITE_URL)}</a></li>
                    <li><strong>"Full LLM Context: "</strong><a href="/llms-full.txt">{format!("{}/llms-full.txt", SITE_URL)}</a></li>
                    <li><strong>"XML Sitemap: "</strong><a href="/sitemap.xml">{format!("{}/sitemap.xml", SITE_URL)}</a></li>
                    <li><strong>"Robots Directives: "</strong><a href="/robots.txt">{format!("{}/robots.txt", SITE_URL)}</a></li>
                </ul>
            </div>
        </article>
    }
}

#[component]
fn NotFound() -> impl IntoView {
    view! {
        <Title text=format!("404 — {}", NAME)/>
        <Meta name="robots" content="noindex, follow"/>
        <article class="post post-centered">
            <div class="mast">
                <h1 class="title">"Page not found"</h1>
            </div>
            <p>"The page you are looking for does not exist or has moved."</p>
            <p><A href="/">"Return home"</A></p>
        </article>
    }
}
