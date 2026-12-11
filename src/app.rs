use leptos::ev;
use leptos::prelude::*;
use leptos_meta::{provide_meta_context, Link, Meta, Title};
use leptos_router::{
    components::{Route, Router, Routes, A},
    hooks::{use_location, use_params_map},
    ParamSegment, StaticSegment,
};

// ─────────────────────────────
// CONTACT LINKS
// ─────────────────────────────

const GITHUB_URL: &str = "https://github.com/sagarhutagi";
const LINKEDIN_URL: &str = "https://linkedin.com/in/sagarhutagi";
const PESU_URL: &str = "https://pes.edu";
const EMAIL: &str = "sagarmh6364@gmail.com";

#[derive(Clone, Copy)]
struct ThemeState(RwSignal<bool>);

fn scroll_to_top() {
    if let Some(window) = web_sys::window() {
        window.scroll_to_with_x_and_y(0.0, 0.0);
    }
}

// ─────────────────────────────
// BLOG POSTS
// ─────────────────────────────

#[derive(Clone)]
pub struct BlogPost {
    pub id: &'static str,
    pub title: &'static str,
    pub date: &'static str,
    pub read_time: &'static str,
    pub summary: &'static str,
    pub medium_url: &'static str,
    pub cover_image: &'static str,
    pub tags: &'static [&'static str],
    pub content_html: &'static str,
}

pub fn blog_posts() -> Vec<BlogPost> {
    vec![BlogPost {
        id: "my-first-foss-event-indiafoss-26",
        title: "My First FOSS Event: IndiaFOSS ‘26",
        date: "02 Oct 2026",
        read_time: "3 min read",
        summary: "Two days at NIMHANS Convention Centre—side-channel AES extraction with ChipWhisperer, hardware stalls, and meeting Kailash Nadh.",
        medium_url: "https://medium.com/@sagarmh6364/my-first-foss-event-indiafoss-26-1271809c0335",
        cover_image: "/images/blogs/indiafoss-26/team_kailash.webp",
        tags: &["FOSS", "Linux", "Hardware Security", "Community"],
        content_html: r#"
<p>I’ve been using Linux and Open Source Software for years now and I love ‘Distro Hopping’. Since I’m a student I can’t always afford proprietary software from the pocket money I get. I always try to find the free alternative to paid software. That’s why loved the concept of FOSS from the start.</p>

<p>I am also in a college community called OSIRIS at PES University which has really cool people who also love Open Source. And they had planned to attend this event together and were discussing it on the official WhatsApp group. That’s how I got to know about the event and purchased a ticket.</p>

<p>Since it was my first Tech/FOSS event I barely knew anything. My plan was simple — attend the talks in the domains that I’m interested in and talk to as many people as possible. <em>(Spoiler: Everything went as planned)</em></p>

<figure class="blog-figure">
    <img src="/images/blogs/indiafoss-26/inauguration.webp" alt="India FOSS ’26 Inauguration" loading="lazy" decoding="async" />
    <figcaption>India FOSS ’26 Inauguration</figcaption>
</figure>

<p>The event was 2 days long (Sept 26th and 27th) from 9am to 5pm. It featured talks from prominent people and there were many hardware and software stalls in the venue.</p>

<div class="blog-gallery-grid">
    <figure class="blog-figure">
        <img src="/images/blogs/indiafoss-26/scanner.webp" alt="Document scanner" loading="lazy" decoding="async" />
        <figcaption>Document scanner</figcaption>
    </figure>
    <figure class="blog-figure">
        <img src="/images/blogs/indiafoss-26/streamdeck.webp" alt="A custom built stream deck" loading="lazy" decoding="async" />
        <figcaption>A custom built stream deck</figcaption>
    </figure>
    <figure class="blog-figure">
        <img src="/images/blogs/indiafoss-26/flipper.webp" alt="Flipper Zero" loading="lazy" decoding="async" />
        <figcaption>Flipper Zero</figcaption>
    </figure>
</div>

<h3>Extracting AES Keys from Embedded Devices</h3>
<p>One of the talks that caught my attention was <strong>‘Extracting AES Keys from Embedded Devices Using Open Source Hardware’</strong>. I got to learn how a processor’s power consumption changes depending on the operations it performs and how we can capture that information using a device called <strong>ChipWhisperer</strong> and extract the exact <strong>256-bit AES Key</strong> which can be used to decrypt the encrypted data. The demonstration was really fun.</p>

<h3>Meeting Industry Leaders &amp; Open Source Devs</h3>
<p>I also got to meet <strong>Kailash Nadh, the CTO of Zerodha</strong>, and had a chance to talk to him in person which was really cool. I talked to people who never went to college and bagged good positions in their career, the developer of <strong>EndeavourOS</strong>, and people who worked at quant companies, Cloudflare, KDE, and many more.</p>

<figure class="blog-figure">
    <img src="/images/blogs/indiafoss-26/team_kailash.webp" alt="Picture of our team with Kailash Nadh" loading="lazy" decoding="async" />
    <figcaption>Picture of our team with Kailash Nadh (CTO, Zerodha)</figcaption>
</figure>

<h3>Key Takeaways</h3>
<p>Overall, the event was very interesting and informative. I learnt about a lot of stuff, connected with many, and some of them also guided me on how to get better at what I’m doing. The people there were very approachable. It was the BEST.</p>
"#,
    }]
}

pub fn find_blog_post(id: &str) -> Option<BlogPost> {
    blog_posts().into_iter().find(|b| b.id == id)
}

// ─────────────────────────────
// PROJECT DATA
// ─────────────────────────────

#[derive(Clone)]
pub struct Project {
    pub id: &'static str,
    pub index: &'static str,
    pub title: &'static str,
    pub short_desc: &'static str,
    pub summary: &'static str,
    pub description: &'static str,
    pub live_url: Option<&'static str>,
    pub code_url: Option<&'static str>,
    pub cover_image: &'static str,
    pub tags: &'static [&'static str],
    pub images: &'static [&'static str],
}

fn projects() -> Vec<Project> {
    vec![
        Project {
            id: "gimmewifi",
            index: "01",
            title: "gimmewifi",
            short_desc: "Automatic campus Wi-Fi captive portal sign-in for Android, Windows, and Linux.",
            summary: "A minimal Android, Windows, and Linux utility that automatically signs into PES University's Wi-Fi captive portal (rr.pes.edu:8090) with multi-account failover and local AES-256-GCM encryption.",
            description: r#"
<p><strong>gimmewifi</strong> is a universal Android, Windows, and Linux app built to eliminate the friction of repeatedly signing into PES University's Wi-Fi captive portal (<code>rr.pes.edu:8090</code>) across campus and hostel networks.</p>

<h3>How It Works</h3>
<p>It detects when a connected Wi-Fi network requires captive portal authentication and submits credentials automatically—without requiring Android Location permissions. A single circular <strong>CONNECT / DISCONNECT</strong> button lets you toggle or inspect connection state at a glance.</p>

<h3>Features</h3>
<ul>
    <li><strong>Multi-account failover:</strong> Store multiple accounts in the Accounts tab; if one account fails or hits a login limit, it automatically rotates to the next enabled account.</li>
    <li><strong>Local AES-256-GCM encryption:</strong> Credentials are encrypted on-device (Android Keystore on mobile; local <code>0600</code> key on desktop) and never leave your machine except to authenticate with the portal.</li>
    <li><strong>Cross-platform &amp; autostart:</strong> Kotlin app for Android 10+ alongside a .NET 10 / Avalonia desktop client and static Linux binaries (<code>CGO_ENABLED=0</code>) with XDG autostart and an activity log of the last 100 events.</li>
    <li><strong>Optional biometric lock:</strong> Protect saved credentials on Android with fingerprint, face, or device PIN.</li>
</ul>
            "#,
            live_url: Some("https://github.com/sagarhutagi/gimmewifi/releases"),
            code_url: Some("https://github.com/sagarhutagi/gimmewifi"),
            cover_image: "/images/GimmeWiFi/home.jpeg",
            tags: &["Kotlin", "Android", ".NET / Avalonia", "AES-256-GCM", "Linux"],
            images: &[
                "/images/GimmeWiFi/home.jpeg",
                "/images/GimmeWiFi/accounts.jpeg",
                "/images/GimmeWiFi/settings.jpeg",
            ],
        },
        Project {
            id: "encrypted-chat",
            index: "02",
            title: "PGP Encrypted Chat App",
            short_desc: "Client-side OpenPGP messaging hosted as a vanity v3 Tor hidden service.",
            summary: "End-to-end encrypted messaging operating over a custom vanity v3 .onion domain with browser-side OpenPGP.js encryption so the backend only ever stores ciphertext.",
            description: r#"
<p>A messaging application built to explore client-side cryptography and onion routing. The application runs as a Tor hidden service so both user traffic and server location remain anonymous.</p>

<h3>Tor Hidden Service</h3>
<p>Hosted locally through Tor. Used <code>mkp224o</code> on a 4-core CPU to brute-force a custom vanity v3 .onion address starting with <code>sagarh</code>, which took about 5 minutes.</p>

<h3>Client-Side PGP</h3>
<p>Explored after watching an IAmLucid video on PGP. Messages are encrypted on the client using OpenPGP.js before transmission. The backend only ever receives and stores ciphertext.</p>

<h3>Features</h3>
<ul>
    <li>Accessible over the Tor network using the custom .onion domain.</li>
    <li>Key generation happens directly in the browser; private keys stay in local storage and are never sent to the server.</li>
    <li>Supabase backend handles message routing and public key lookups with Row Level Security.</li>
    <li>Zero message metadata or plaintext retention on the server.</li>
</ul>
            "#,
            live_url: None,
            code_url: Some("https://github.com/sagarhutagi/tor-chat-web"),
            cover_image: "/images/PGP%20Encrypted%20Chat%20App/1777299785934.webp",
            tags: &["Tor", "OpenPGP.js", "Supabase", "JavaScript"],
            images: &[
                "/images/PGP%20Encrypted%20Chat%20App/1777299785934.webp",
                "/images/PGP%20Encrypted%20Chat%20App/1777299785426.webp",
                "/images/PGP%20Encrypted%20Chat%20App/1777299784909.webp",
                "/images/PGP%20Encrypted%20Chat%20App/1777299784982.webp",
                "/images/PGP%20Encrypted%20Chat%20App/1777299785849.webp",
                "/images/PGP%20Encrypted%20Chat%20App/1777299787105.webp",
            ],
        },
        Project {
            id: "smart-ship",
            index: "03",
            title: "Smart Ship",
            short_desc: "Solar-charged electric boat prototype with ultrasonic cutoff and a bilge pump.",
            summary: "Electric watercraft prototype built with solar battery charging, ultrasonic obstacle detection that cuts propulsion, and moisture-triggered hull pumping.",
            description: r#"
<p>A prototype vessel designed to improve safety and eliminate fossil fuel use in small watercraft through automated sensor systems and electric propulsion.</p>

<h3>Power System</h3>
<p>Runs fully on electric motors powered by onboard batteries, charged by a high-efficiency solar panel capable of replenishing the battery bank within an hour.</p>

<h3>Automated Sensors</h3>
<ul>
    <li>Ultrasonic obstacle detection: Continuously scans ahead and cuts motor power immediately when an object is detected to prevent collisions.</li>
    <li>Moisture-activated bilge pump: Senses water leakage inside the hull and automatically activates a pump motor to remove water.</li>
    <li>Day/night lighting: LDR sensor detects ambient light levels to turn navigation lights on at dusk and off at dawn.</li>
    <li>Functional rudder steering system coupled to helm control.</li>
</ul>
            "#,
            live_url: Some("https://drive.google.com/file/d/1BZz6glL9o3w-IC6s5pwm-dUTCaBAwCi-/view"),
            code_url: None,
            cover_image: "/images/Smart%20Ship/1771736775304-9oyg31.webp",
            tags: &["IoT", "Embedded", "Sensors", "Solar"],
            images: &[
                "/images/Smart%20Ship/1771736775304-9oyg31.webp",
                "/images/Smart%20Ship/1771736790169-42hiwb.webp",
                "/images/Smart%20Ship/1771736804546-qwd0v1.webp",
                "/images/Smart%20Ship/1771736835523-ndovxf.webp",
                "/images/Smart%20Ship/1771736858742-dmwcut.webp",
            ],
        },
        Project {
            id: "9-lives",
            index: "04",
            title: "9 Lives",
            short_desc: "48h game jam puzzle-platformer where each death unlocks a new ability (1st in Art).",
            summary: "Built in 48 hours for the Delta Time game jam at PESU EC Campus: sacrificing lives grants gravity or vision modifiers needed to solve levels. Placed 1st in Art and 3rd overall.",
            description: r#"
<p>A 2D puzzle platformer built in 48 hours for the Delta Time game jam at PES University EC Campus, centered around the theme "Death is not the end."</p>

<h3>Mechanics</h3>
<p>You play as a cat navigating hazards. Instead of ending the run, each death grants a specific modifier or ability (such as altered gravity or vision changes) necessary to bypass environmental obstacles.</p>

<h3>Outcome</h3>
<p>Programmed gameplay mechanics, level layouts, and physics under the 48-hour deadline. The project placed 1st in Art and 3rd place overall in the competition.</p>
            "#,
            live_url: None,
            code_url: None,
            cover_image: "/images/9%20Lives/1776928935761.webp",
            tags: &["Game Dev", "Level Design", "48h Jam", "1st in Art"],
            images: &[
                "/images/9%20Lives/1776928935761.webp",
                "/images/9%20Lives/1776928935687.webp",
                "/images/9%20Lives/1776928936063.webp",
                "/images/9%20Lives/1776928936329.webp",
                "/images/9%20Lives/1776928936677.webp",
            ],
        },
        Project {
            id: "ai-code-doctor",
            index: "05",
            title: "AI Code Doctor",
            short_desc: "Offline code review and debugging tool powered by local Ollama models.",
            summary: "Local-first code analysis utility pairing a FastAPI backend with Ollama so source code can be reviewed and debugged completely offline.",
            description: r#"
<p>A developer utility for analyzing, reviewing, and debugging code snippets locally without sending source code to third-party cloud providers.</p>

<h3>Local Inference</h3>
<p>Uses Ollama to run open-weights LLMs entirely on the local machine, keeping sensitive code private and functional without an internet connection.</p>

<h3>Tech Stack</h3>
<ul>
    <li>FastAPI backend handling model communication, prompt formatting, and diagnostic responses.</li>
    <li>Web frontend for submitting code snippets and reviewing suggestions.</li>
    <li>Configurable model selection based on local hardware capabilities.</li>
</ul>
            "#,
            live_url: None,
            code_url: Some("https://github.com/sagarhutagi/ai-code-doctor"),
            cover_image: "/images/AI%20Code%20Doctor/1773744847680-im0a0v.webp",
            tags: &["Python", "Ollama", "FastAPI", "Local AI"],
            images: &[
                "/images/AI%20Code%20Doctor/1773744847680-im0a0v.webp",
                "/images/AI%20Code%20Doctor/1773744850597-0slx8t.webp",
                "/images/AI%20Code%20Doctor/1773744845082-n0wcoq.webp",
                "/images/AI%20Code%20Doctor/1773744842814-doykvj.webp",
                "/images/AI%20Code%20Doctor/1773744840366-kmcus1.webp",
            ],
        },
        Project {
            id: "black-hole",
            index: "06",
            title: "Black Hole",
            short_desc: "Anonymous real-time campus discussion board with midnight purges.",
            summary: "Anonymous campus social feed with randomized per-session handles, hashtag channels, and automated midnight IST thread wipes.",
            description: r#"
<p>An anonymous discussion platform designed for college campuses. Students can share thoughts, confessions, and discussions without creating accounts tied to their real identities.</p>

<h3>Anonymity</h3>
<p>Users receive randomized handles on each session so discussions focus entirely on content rather than profiles.</p>

<h3>Architecture</h3>
<ul>
    <li>Real-time message feed, presence tracking, and reactions powered by Supabase Realtime and PostgreSQL.</li>
    <li>Topic-based channels organized around hashtag groups.</li>
    <li>Automated midnight wipe (IST) that purges inactive threads and posts to keep discussions ephemeral.</li>
    <li>Responsive frontend built with React, TypeScript, and Tailwind CSS.</li>
</ul>
            "#,
            live_url: None,
            code_url: Some("https://github.com/sagarhutagi/blackhole"),
            cover_image: "/images/Black%20Hole/1771654373806-n1cotm.webp",
            tags: &["React", "TypeScript", "Supabase", "Tailwind CSS"],
            images: &[
                "/images/Black%20Hole/1771654373806-n1cotm.webp",
                "/images/Black%20Hole/1771654385387-yarprl.webp",
                "/images/Black%20Hole/1771654391907-u6cu9h.webp",
                "/images/Black%20Hole/1771654399070-ioz2fj.webp",
                "/images/Black%20Hole/1771654409129-zwpnbv.webp",
                "/images/Black%20Hole/1771654436350-0wejnw.webp",
                "/images/Black%20Hole/1771654474900-papx30.webp",
            ],
        },
        Project {
            id: "pesu-helper",
            index: "07",
            title: "PESU Helper",
            short_desc: "Browser extension fixing nested portal PDF frames and tracking study time.",
            summary: "Browser extension for PESU Academy that injects direct PDF tab/download buttons, names files by unit title, and tracks daily reading time.",
            description: r#"
<p>A browser extension created to streamline downloading and viewing course materials on the PESU Academy student portal.</p>

<h3>Problem</h3>
<p>The default portal opens PDFs inside nested frames and names downloaded files with generic IDs, requiring students to manually rename and sort every file.</p>

<h3>Features</h3>
<ul>
    <li>Injected PDF controls: Adds direct open-in-tab and download buttons inside the portal PDF viewer.</li>
    <li>Automatic file naming: Names downloaded PDFs based on course topic and unit titles.</li>
    <li>Study dashboard: Tracks active reading time on lecture materials and resets daily.</li>
    <li>Course sync: Automatically pulls enrolled subjects from the portal to filter progress across ISA and ESA exam syllabi.</li>
</ul>
<p>Built with vanilla JavaScript, browser extension APIs, and direct DOM injection.</p>
            "#,
            live_url: None,
            code_url: Some("https://github.com/sagarhutagi/pesu-helper-extension"),
            cover_image: "/images/PESU%20Helper/1771655203019-6ua7yw.webp",
            tags: &["JavaScript", "WebExtensions", "DOM Injection"],
            images: &[
                "/images/PESU%20Helper/1771655203019-6ua7yw.webp",
                "/images/PESU%20Helper/1771655197396-wvw2zz.webp",
                "/images/PESU%20Helper/1771655199298-as38p7.webp",
                "/images/PESU%20Helper/1771655201098-n5mej3.webp",
                "/images/PESU%20Helper/1771655248448-flx81o.webp",
            ],
        },
        Project {
            id: "notes-app",
            index: "08",
            title: "Notes App",
            short_desc: "Subject-indexed study archive for Obsidian-authored PDF notes.",
            summary: "Study platform for publishing Obsidian-authored notes as subject-categorized PDFs with in-browser reading and comment threads.",
            description: r#"
<p>A web platform built to organize and publish study notes. Notes were authored locally in Obsidian, exported and uploaded as PDFs, organized by subjects, and included interactive discussion threads.</p>

<h3>Obsidian Workflow</h3>
<p>Notes were written and maintained in Obsidian with Markdown and formatting, then uploaded to the platform as readable PDFs for students to access across devices.</p>

<h3>Features</h3>
<ul>
    <li>Subject Categorization: Notes organized cleanly by academic subjects for streamlined access.</li>
    <li>Embedded PDF Viewing: View notes directly in-browser without having to download files first.</li>
    <li>Comment Sections: Integrated discussion area beneath each note for asking questions, sharing feedback, and collaborating with peers.</li>
</ul>
            "#,
            live_url: None,
            code_url: None,
            cover_image: "/images/Notes%20App/1771657347988-vspt6p.webp",
            tags: &["Obsidian", "PDF", "Web App"],
            images: &[
                "/images/Notes%20App/1771657347988-vspt6p.webp",
                "/images/Notes%20App/1771657361227-ji23fq.webp",
                "/images/Notes%20App/1771657364352-zslxpp.webp",
                "/images/Notes%20App/1771657366485-zazp5m.webp",
            ],
        },
    ]
}

fn find_project(id: &str) -> Option<Project> {
    projects().into_iter().find(|p| p.id == id)
}

fn get_adjacent_projects(id: &str) -> (Option<Project>, Option<Project>) {
    let list = projects();
    if let Some(pos) = list.iter().position(|p| p.id == id) {
        let prev = if pos > 0 {
            Some(list[pos - 1].clone())
        } else {
            None
        };
        let next = if pos + 1 < list.len() {
            Some(list[pos + 1].clone())
        } else {
            None
        };
        (prev, next)
    } else {
        (None, None)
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
                    <span class="logo-name">"Sagar Hutagi"</span>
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
                    on:click=move |_| is_dark.update(|d| *d = !*d)
                >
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
pub fn App() -> impl IntoView {
    provide_meta_context();

    let is_dark = RwSignal::new(false);
    provide_context(ThemeState(is_dark));

    view! {
        <Title text="Sagar Hutagi — Student / Developer / Perpetual Tinkerer"/>
        <div class=move || if is_dark.get() { "page-bg theme-dark" } else { "page-bg" }>
            <Router>
                <section class="container wrap">
                    <SiteHeader/>
                    <main class="content">
                        <Routes fallback=|| view! { <NotFound/> }>
                            <Route path=StaticSegment("") view=Home/>
                            <Route path=StaticSegment("projects") view=ProjectsPage/>
                            <Route path=StaticSegment("work") view=ProjectsPage/>
                            <Route path=StaticSegment("writing") view=WritingPage/>
                            <Route path=StaticSegment("blog") view=WritingPage/>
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
            </Router>
        </div>
    }
}

// ─────────────────────────────
// HOME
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

    if let Ok(handle) = set_interval_with_handle(
        move || {
            set_slide_idx.update(|i| *i = (*i + 1) % slide_count);
        },
        std::time::Duration::from_millis(7000),
    ) {
        on_cleanup(move || handle.clear());
    }

    let all_projects = projects();
    let all_posts = blog_posts();

    view! {
        <section class="home">
            <h2 class="slogan">"Student / Developer / Perpetual Tinkerer"</h2>

            <div class="photo">
                <img src="/images/sagar.jpeg" alt="Photo of Sagar Hutagi"/>
            </div>

            <div class="bio half">
                <p>
                    "I'm a Computer Science and AI/ML student at "
                    <a href=PESU_URL target="_blank" rel="noopener noreferrer">"PES University"</a>
                    ", Bengaluru. I spend a lot of my time exploring technology, building things, and occasionally going down rabbit holes I didn't plan to."
                </p>
                <p>
                    "I've been using Linux and open-source software for years. I enjoy experimenting with different distributions, understanding what's happening under the hood, and figuring out how things work rather than just using them."
                </p>
                <p>
                    "My interests span software development, artificial intelligence, machine learning, and hardware. I've worked on everything from "
                    <A href="/project/ai-code-doctor">"local LLM-powered tools"</A>
                    " and "
                    <A href="/projects">"developer utilities"</A>
                    " to "
                    <A href="/project/smart-ship">"small hardware experiments"</A>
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
                    "My code lives on "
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

            <div class="slideshow" aria-label="Photos from projects and events">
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
            </div>
        </section>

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
    }
}

// ─────────────────────────────
// PROJECTS ARCHIVE (/projects)
// ─────────────────────────────

#[component]
fn ProjectsPage() -> impl IntoView {
    Effect::new(move |_| scroll_to_top());

    view! {
        <Title text="Projects — Sagar Hutagi"/>
        <article class="post">
            <div class="mast">
                <h1 class="title">"Personal projects"</h1>
            </div>

            <p>
                "This page lists software tools, browser extensions, campus utilities, and hardware experiments I have built. Source code for public builds is on "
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
                                        <img src=p.cover_image alt=p.title loading="lazy" decoding="async"/>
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

    view! {
        <Title text="Writing — Sagar Hutagi"/>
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
                                        <img src=b.cover_image alt=b.title loading="lazy" decoding="async"/>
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
                        let page_title = format!("{} — Sagar Hutagi", p.title);
                        let canonical_url = format!("https://sagarhutagi.tech/project/{}", p.id);
                        let og_image = p.images.first().copied().unwrap_or("/favicon.svg");
                        let full_image_url = format!("https://sagarhutagi.tech{}", og_image);
                        let (prev_proj, next_proj) = get_adjacent_projects(p.id);
                        let image_count = p.images.len();
                        let tags_joined = p.tags.join(" · ");

                        view! {
                            <article class="post post-centered">
                                <Title text=page_title.clone()/>
                                <Meta name="description" content=p.summary/>
                                <Meta property="og:title" content=page_title.clone()/>
                                <Meta property="og:description" content=p.summary/>
                                <Meta property="og:url" content=canonical_url.clone()/>
                                <Meta property="og:image" content=full_image_url.clone()/>
                                <Meta name="twitter:title" content=page_title/>
                                <Meta name="twitter:description" content=p.summary/>
                                <Meta name="twitter:image" content=full_image_url/>
                                <Link rel="canonical" href=canonical_url/>

                                <div class="mast">
                                    <div class="post-meta">{format!("{} — {}", p.index, tags_joined)}</div>
                                    <h1 class="title">{p.title}</h1>
                                    {(p.live_url.is_some() || p.code_url.is_some())
                                        .then(|| view! {
                                            <div class="post-links">
                                                {p.code_url.map(|url| view! {
                                                    <a href=url target="_blank" rel="noopener noreferrer">"Source on GitHub ↗"</a>
                                                })}
                                                {p.live_url.map(|url| view! {
                                                    <a href=url target="_blank" rel="noopener noreferrer">
                                                        {if url.contains("releases") {
                                                            "Download Releases ↗"
                                                        } else if url.contains("drive.google.com") {
                                                            "Watch Demo ↗"
                                                        } else {
                                                            "View Project ↗"
                                                        }}
                                                    </a>
                                                })}
                                            </div>
                                        })}
                                </div>

                                <div class="post-body" inner_html={p.description}></div>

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
                                                        let alt_text = format!("{} screenshot {}", p.title, idx + 1);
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
                        let page_title = format!("{} — Sagar Hutagi", b.title);
                        let canonical_url = format!("https://sagarhutagi.tech/blog/{}", b.id);
                        let og_image = format!("https://sagarhutagi.tech{}", b.cover_image);
                        view! {
                            <article class="post post-centered">
                                <Title text=page_title.clone()/>
                                <Meta name="description" content=b.summary/>
                                <Meta property="og:title" content=page_title.clone()/>
                                <Meta property="og:description" content=b.summary/>
                                <Meta property="og:url" content=canonical_url.clone()/>
                                <Meta property="og:image" content=og_image.clone()/>
                                <Meta property="og:type" content="article"/>
                                <Meta name="twitter:title" content=page_title/>
                                <Meta name="twitter:description" content=b.summary/>
                                <Meta name="twitter:image" content=og_image/>
                                <Link rel="canonical" href=canonical_url/>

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

                                <nav class="post-pagination">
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

#[component]
fn NotFound() -> impl IntoView {
    view! {
        <Title text="404 — Sagar Hutagi"/>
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
