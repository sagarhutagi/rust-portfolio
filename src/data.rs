// Single source of truth for Sagar Hutagi's profile, technical interests,
// currently exploring topics, achievements, projects, writing, and Schema.org JSON-LD.

pub const SITE_URL: &str = "https://sagarhutagi.tech";
pub const NAME: &str = "Sagar Hutagi";
pub const ROLE: &str = "Computer Science & AI/ML Student at PES University, Bengaluru";
pub const IDENTITY: &str = "Student / Developer / Perpetual Tinkerer";
pub const APPROACH_SUMMARY: &str = "Centered around understanding how software and hardware work beneath the surface and building practical tools across different layers of the stack.";

pub const UNIVERSITY_NAME: &str = "PES University";
pub const UNIVERSITY_URL: &str = "https://pes.edu";
pub const LOCATION: &str = "Bengaluru, India";

pub const GITHUB_URL: &str = "https://github.com/sagarhutagi";
pub const LINKEDIN_URL: &str = "https://linkedin.com/in/sagarhutagi";
pub const EMAIL: &str = "sagarmh6364@gmail.com";
pub const LAST_UPDATED: &str = "11th December 2026";

pub const CORE_INTERESTS: &[&str] = &[
    "Systems programming and Linux",
    "Artificial intelligence and machine learning",
    "Local LLMs and AI agents",
    "Open-source software",
    "Privacy engineering and cryptography",
    "Networking and distributed systems",
    "Web and application development",
    "Embedded systems and hardware experimentation",
];

#[derive(Clone, Copy)]
pub struct ExploringItem {
    pub area: &'static str,
    pub focus: &'static str,
}

pub fn currently_exploring() -> Vec<ExploringItem> {
    vec![
        ExploringItem {
            area: "Systems programming",
            focus: "Linux internals, operating systems, networking, and low-level software.",
        },
        ExploringItem {
            area: "AI",
            focus: "Local LLMs, AI agents, NLP, and practical machine learning.",
        },
        ExploringItem {
            area: "Open source",
            focus: "Contributing to established software projects and understanding large codebases.",
        },
        ExploringItem {
            area: "Privacy and security",
            focus: "Cryptography, Tor, secure communication, and privacy-preserving applications.",
        },
        ExploringItem {
            area: "Embedded systems",
            focus: "ESP32, microcontrollers, and hardware-software integration.",
        },
    ]
}

#[derive(Clone, Copy)]
pub struct RoleEntry {
    pub title: &'static str,
    pub period: &'static str,
    pub notes: Option<&'static str>,
}

#[derive(Clone, Copy)]
pub struct Experience {
    pub organization: &'static str,
    pub period: &'static str,
    pub location: &'static str,
    pub summary: &'static str,
    pub link: Option<&'static str>,
    pub roles: &'static [RoleEntry],
}

pub fn experiences() -> Vec<Experience> {
    vec![
        Experience {
            organization: "PES OS",
            period: "May 2026 – Present",
            location: "Bengaluru, Karnataka, India · Hybrid",
            summary: "Technical Core · FOPS Member",
            link: Some("https://pes-opensource.vercel.app/showcase/projects/"),
            roles: &[
                RoleEntry {
                    title: "Technical Core",
                    period: "Sep 2026 – Present",
                    notes: None,
                },
                RoleEntry {
                    title: "FOPS Member",
                    period: "May 2026 – Present",
                    notes: None,
                },
                RoleEntry {
                    title: "Internal Community Member",
                    period: "May 2026 – Sep 2026",
                    notes: None,
                },
            ],
        },
        Experience {
            organization: "The Embrione",
            period: "Sep 2025 – Present",
            location: "Bengaluru, India · On-site",
            summary: "Tech Head · Event Manager · Web Developer",
            link: Some("https://www.embrionepes.in/"),
            roles: &[
                RoleEntry {
                    title: "Tech Head",
                    period: "Apr 2026 – Present",
                    notes: None,
                },
                RoleEntry {
                    title: "Event Manager",
                    period: "Nov 2025 – Present",
                    notes: Some("Event Management, Communication"),
                },
                RoleEntry {
                    title: "Web Developer",
                    period: "Sep 2025 – Apr 2026",
                    notes: Some("Web Development, MERN Stack"),
                },
            ],
        },
        Experience {
            organization: "G Cube",
            period: "Feb 2026 – Present",
            location: "Bengaluru, Karnataka, India · Hybrid",
            summary: "Game Programmer · Event Manager · Web Developer",
            link: Some("https://g-cube.vercel.app/"),
            roles: &[
                RoleEntry {
                    title: "Game Programmer",
                    period: "Feb 2026 – Present",
                    notes: None,
                },
                RoleEntry {
                    title: "Event Manager",
                    period: "Mar 2026 – Present",
                    notes: Some("On-site"),
                },
                RoleEntry {
                    title: "Web Developer",
                    period: "Feb 2026 – Present",
                    notes: Some("Hybrid"),
                },
            ],
        },
        Experience {
            organization: "GirlScript Summer of Code",
            period: "May 2026 – Nov 2026",
            location: "Remote",
            summary: "Contributor",
            link: Some("https://gssoc.girlscript.org/"),
            roles: &[RoleEntry {
                title: "Contributor",
                period: "May 2026 – Nov 2026",
                notes: Some("Remote"),
            }],
        },
        Experience {
            organization: "Google Developer Student Clubs",
            period: "Feb 2026 – Oct 2026",
            location: "Bengaluru, Karnataka, India",
            summary: "Technical Member",
            link: None,
            roles: &[RoleEntry {
                title: "Technical Member",
                period: "Feb 2026 – Oct 2026",
                notes: None,
            }],
        },
        Experience {
            organization: "Aatmatrisha 2026",
            period: "Feb 2026 – Apr 2026",
            location: "Bengaluru, Karnataka, India · Hybrid",
            summary: "Tech Volunteer — Databases & Web Hosting",
            link: Some("https://aatmatrisha.com"),
            roles: &[RoleEntry {
                title: "Tech Volunteer",
                period: "Feb 2026 – Apr 2026",
                notes: Some("Helped develop aatmatrisha.com (Databases and Web Hosting)"),
            }],
        },
    ]
}

#[derive(Clone, Copy)]
pub struct Achievement {
    pub title: &'static str,
    pub category: &'static str,
    pub context: &'static str,
    pub detail: &'static str,
    pub link: Option<&'static str>,
}

pub fn achievements() -> Vec<Achievement> {
    vec![
        Achievement {
            title: "GirlScript Summer of Code 2026",
            category: "Selection",
            context: "May 2026 – Nov 2026 · Remote",
            detail: "Selected as a Contributor for GirlScript Summer of Code 2026.",
            link: Some("https://gssoc.girlscript.org/"),
        },
        Achievement {
            title: "Kodikon 6.0",
            category: "Leadership",
            context: "with The Embrione team",
            detail: "Hosted Kodikon 6.0 with The Embrione team and led the tech team as Tech Head.",
            link: Some("https://www.embrionepes.in/kodikon-6"),
        },
        Achievement {
            title: "Delta Time Game Jam (9 Lives)",
            category: "Award",
            context: "PES University EC Campus · 48-hour hackathon",
            detail: "Placed 1st in Art and 3rd overall for the 2D puzzle-platformer 9 Lives.",
            link: None,
        },
    ]
}

#[derive(Clone, Copy)]
pub struct Certificate {
    pub title: &'static str,
    pub issuer: &'static str,
    pub date: &'static str,
    pub kind: &'static str,
    pub credential_id: Option<&'static str>,
    pub url: &'static str,
}

pub fn certificates() -> Vec<Certificate> {
    vec![
        Certificate {
            title: "Sigma 8.0 — Complete Development, DSA & Aptitude",
            issuer: "Apna College",
            date: "Completed",
            kind: "Course",
            credential_id: None,
            url: "https://www.apnacollege.in/course/sigma-8",
        },
        Certificate {
            title: "Machine Learning Specialization",
            issuer: "DeepLearning.AI & Stanford Online (Coursera)",
            date: "Apr 2026",
            kind: "Specialization",
            credential_id: Some("Y9MLT5AA442V"),
            url: "https://www.coursera.org/account/accomplishments/specialization/Y9MLT5AA442V",
        },
        Certificate {
            title: "Unsupervised Learning, Recommenders, Reinforcement Learning",
            issuer: "DeepLearning.AI & Stanford Online (Coursera)",
            date: "Apr 2026",
            kind: "Course",
            credential_id: Some("KKNMN1JWUDOI"),
            url: "https://www.coursera.org/account/accomplishments/verify/KKNMN1JWUDOI",
        },
        Certificate {
            title: "Advanced Learning Algorithms",
            issuer: "DeepLearning.AI & Stanford Online (Coursera)",
            date: "Feb 2026",
            kind: "Course",
            credential_id: Some("BTEP7204DADM"),
            url: "https://www.coursera.org/account/accomplishments/verify/BTEP7204DADM",
        },
        Certificate {
            title: "Supervised Machine Learning: Regression and Classification",
            issuer: "DeepLearning.AI & Stanford Online (Coursera)",
            date: "Dec 2025",
            kind: "Course",
            credential_id: Some("XCUSU6LN4PHQ"),
            url: "https://www.coursera.org/account/accomplishments/verify/XCUSU6LN4PHQ",
        },
    ]
}

#[derive(Clone)]
pub struct BlogPost {
    pub id: &'static str,
    pub title: &'static str,
    pub date: &'static str,
    pub iso_date: &'static str,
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
        iso_date: "2026-10-02",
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

#[derive(Clone)]
pub struct Project {
    pub id: &'static str,
    pub index: &'static str,
    pub title: &'static str,
    pub short_desc: &'static str,
    pub summary: &'static str,
    pub status: &'static str,
    pub schema_type: &'static str,
    pub application_category: &'static str,
    pub operating_system: Option<&'static str>,
    pub problem: &'static str,
    pub architecture: &'static str,
    pub engineering_decisions: &'static [&'static str],
    pub technical_challenges: &'static [&'static str],
    pub concepts: &'static [&'static str],
    pub live_url: Option<&'static str>,
    pub live_label: Option<&'static str>,
    pub code_url: Option<&'static str>,
    pub cover_image: &'static str,
    pub tags: &'static [&'static str],
    pub images: &'static [&'static str],
}

pub fn projects() -> Vec<Project> {
    vec![
        Project {
            id: "encrypted-chat",
            index: "01",
            title: "PGP Encrypted Chat App",
            short_desc: "Client-side OpenPGP messaging hosted as a vanity v3 Tor hidden service.",
            summary: "End-to-end encrypted messaging operating over a custom vanity v3 .onion domain with browser-side OpenPGP.js encryption so the backend only ever stores ciphertext.",
            status: "Completed / Open Source",
            schema_type: "SoftwareApplication",
            application_category: "SecurityApplication",
            operating_system: Some("Tor Browser, Web"),
            problem: "Standard messaging apps often expose server locations, retain plaintext or metadata on central servers, and require trusting backend key handling.",
            architecture: "A browser client handles PGP key-pair generation and message encryption via OpenPGP.js, served locally through Tor on a vanity v3 .onion hidden service. Supabase with Row-Level Security routes ciphertext and public key lookups.",
            engineering_decisions: &[
                "Encrypted messages client-side with OpenPGP.js before network transmission so the server only ever handles ciphertext.",
                "Kept generated private keys inside browser localStorage rather than transmitting them to the backend.",
                "Hosted as a Tor v3 hidden service with a custom vanity address prefix (`sagarh`) generated using mkp224o across 4 CPU cores.",
                "Used polling-based updates with Supabase Row-Level Security to avoid plaintext metadata retention.",
            ],
            technical_challenges: &[
                "Generating a recognizable vanity v3 .onion address on a 4-core laptop CPU using mkp224o (~5 minutes of CPU-bound search).",
                "Managing client-side PGP key identity and encryption/decryption flows entirely in browser storage without exposing private keys.",
            ],
            concepts: &[
                "Client-side asymmetric cryptography (OpenPGP)",
                "Tor v3 onion routing and hidden services",
                "Vanity Ed25519 onion key brute-forcing (mkp224o)",
                "Zero-plaintext backend routing with Row-Level Security",
            ],
            live_url: None,
            live_label: None,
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
            id: "gimmewifi",
            index: "02",
            title: "gimmewifi",
            short_desc: "Automatic campus Wi-Fi captive portal sign-in for Android, Windows, and Linux.",
            summary: "A minimal Android, Windows, and Linux utility that automatically signs into PES University's Wi-Fi captive portal (rr.pes.edu:8090) with multi-account failover and local AES-256-GCM encryption.",
            status: "Active / Released (v1.0.0)",
            schema_type: "SoftwareApplication",
            application_category: "UtilitiesApplication",
            operating_system: Some("Android 10+, Windows, Linux"),
            problem: "Campus and hostel Wi-Fi networks repeatedly require manual login through the rr.pes.edu:8090 captive portal and fail over poorly when an account hits session limits.",
            architecture: "Native Kotlin Android client alongside a .NET 10 / Avalonia desktop app and static Linux binaries (CGO_ENABLED=0). Detects captive portal states, submits login requests automatically, logs the latest 100 events, and stores credentials locally.",
            engineering_decisions: &[
                "Encrypted saved credentials locally with AES-256-GCM (Android Keystore on mobile; 0600-permission key on desktop) rather than storing plaintext.",
                "Built captive portal detection without requesting Android Location permissions.",
                "Added multi-account failover so another enabled account is tried automatically if one fails or hits a login limit.",
                "Shipped static Linux binaries (CGO_ENABLED=0) and XDG autostart support so it runs consistently across Arch, Fedora, Ubuntu, and Debian.",
            ],
            technical_challenges: &[
                "Handling captive portal detection reliably in the background across MIUI, HyperOS, ColorOS, and Linux desktop environments without Location permission.",
                "Coordinating credential storage, autostart, and identical core behavior across Android (Kotlin) and desktop (Windows / Linux) targets.",
            ],
            concepts: &[
                "Captive portal detection and HTTP session automation",
                "Local authenticated encryption (AES-256-GCM, Android Keystore)",
                "Multi-account failover state handling",
                "Cross-platform packaging (Android APK, Windows, static Linux binaries)",
            ],
            live_url: Some("https://github.com/sagarhutagi/gimmewifi/releases"),
            live_label: Some("Download Releases ↗"),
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
            id: "ai-code-doctor",
            index: "03",
            title: "AI Code Doctor",
            short_desc: "Offline code review and debugging tool powered by local Ollama models.",
            summary: "Local-first code analysis utility pairing a FastAPI backend with Ollama so source code can be reviewed and debugged completely offline.",
            status: "Completed / Open Source",
            schema_type: "SoftwareApplication",
            application_category: "DeveloperApplication",
            operating_system: Some("Linux, Windows, macOS"),
            problem: "Cloud-hosted coding assistants require uploading source code to third-party APIs and stop working without an internet connection.",
            architecture: "A Python FastAPI backend (served via uvicorn) communicates with a local Ollama runtime on the user's machine to execute prompt pipelines for explaining, bug-finding, refactoring, documenting, and security review, paired with a web UI.",
            engineering_decisions: &[
                "Routed all inference to local Ollama endpoints so no source code leaves the user's machine.",
                "Separated prompt formatting and model communication into a FastAPI service while keeping the frontend lightweight.",
                "Exposed model switching (such as tinyllama:latest) to match available local hardware memory and CPU.",
            ],
            technical_challenges: &[
                "Running responsive local LLM inference and prompt diagnostics on modest laptop hardware (such as a 4 GB RAM i3-1005G1 system).",
            ],
            concepts: &[
                "Local LLM inference with Ollama",
                "REST API orchestration with FastAPI",
                "Privacy-preserving offline developer tooling",
            ],
            live_url: None,
            live_label: None,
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
            id: "pesu-helper",
            index: "04",
            title: "PESU Helper",
            short_desc: "Browser extension fixing nested portal PDF frames and tracking study time.",
            summary: "Browser extension for PESU Academy that injects direct PDF tab/download buttons, names files by unit title, and tracks daily reading time.",
            status: "Completed / Open Source",
            schema_type: "SoftwareApplication",
            application_category: "BrowserApplication",
            operating_system: Some("Chromium Browsers (Chrome, Brave, Edge)"),
            problem: "The PESU Academy portal embeds PDFs inside nested frames and names downloaded files with generic IDs, forcing students to manually rename and organize materials.",
            architecture: "A Manifest-based Chromium browser extension built with vanilla JavaScript, Chrome Extension storage APIs, and DOM injection into portal pages alongside an extension study dashboard.",
            engineering_decisions: &[
                "Used direct DOM injection on portal PDF frames to surface one-click Open in New Tab and Download controls.",
                "Derived downloaded filenames automatically from course unit and topic titles.",
                "Synced enrolled courses from the My Courses page into chrome.storage.local to support per-unit tracking (Theory, Numericals, Revision 1, Revision 2) filtered by ISA 1, ISA 2, and ESA exams.",
                "Kept the extension dependency-free in vanilla JavaScript for straightforward unpacked installation.",
            ],
            technical_challenges: &[
                "Inspecting and injecting UI controls reliably into nested portal iframes and extracting accurate topic metadata from DOM state.",
                "Maintaining a live daily active-reading timer with automatic daily resets and persistent history in extension storage.",
            ],
            concepts: &[
                "Browser extension architecture and DOM injection",
                "Local state persistence via WebExtension Storage APIs",
                "Workflow automation for legacy web portals",
            ],
            live_url: None,
            live_label: None,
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
            id: "smart-ship",
            index: "05",
            title: "Smart Ship",
            short_desc: "Solar-charged electric boat prototype with ultrasonic cutoff and a bilge pump.",
            summary: "Electric watercraft prototype built with solar battery charging, ultrasonic obstacle detection that cuts propulsion, and moisture-triggered hull pumping.",
            status: "Completed Prototype",
            schema_type: "CreativeWork",
            application_category: "Hardware / Embedded Prototype",
            operating_system: None,
            problem: "Small watercraft often rely on fossil fuels and lack basic automated collision prevention, hull leak mitigation, and ambient navigation lighting.",
            architecture: "A physical wooden hull prototype combining electric motor propulsion, onboard batteries with solar panel charging, an ultrasonic forward obstacle sensor, an internal moisture-triggered bilge pump, an LDR dusk/dawn light controller, and rudder steering.",
            engineering_decisions: &[
                "Paired electric propulsion with solar battery charging to eliminate fuel usage on the prototype vessel.",
                "Wired ultrasonic distance sensing directly to motor cutoff logic to halt forward propulsion before impact.",
                "Added an automated moisture-sensing bilge pump and LDR-driven navigation lights for autonomous safety behaviors.",
            ],
            technical_challenges: &[
                "Waterproofing and testing sensor thresholds, bilge pumping, and propulsion control directly on water.",
            ],
            concepts: &[
                "Embedded sensor-actuator loops",
                "Ultrasonic obstacle avoidance",
                "Solar-charged DC power systems",
                "Hardware-software integration",
            ],
            live_url: Some("https://drive.google.com/file/d/1BZz6glL9o3w-IC6s5pwm-dUTCaBAwCi-/view"),
            live_label: Some("Watch Demo ↗"),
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
            id: "rust-portfolio",
            index: "06",
            title: "sagarhutagi.tech (Rust Portfolio)",
            short_desc: "Personal portfolio compiled to WebAssembly with Rust + Leptos and crawler endpoints.",
            summary: "Minimalist personal website compiled to WebAssembly (~495 KB) with Rust and Leptos, featuring client-side routing, Schema.org JSON-LD, /ai, /llms.txt, and /llms-full.txt.",
            status: "Active / Open Source",
            schema_type: "SoftwareApplication",
            application_category: "WebApplication",
            operating_system: Some("Web (WebAssembly)"),
            problem: "Client-side Rust/WASM SPAs are often difficult for search engines and non-JavaScript AI crawlers to parse accurately without losing clean editorial UX.",
            architecture: "Leptos 0.8 CSR WebAssembly application backed by a single-source-of-truth Rust data module, deployed via Trunk on Cloudflare Workers Static Assets with SPA fallback.",
            engineering_decisions: &[
                "Centralized profile, project, writing, and role metadata in a single Rust module driving UI routes and per-page Schema.org JSON-LD.",
                "Paired the WASM SPA with static /llms.txt, /llms-full.txt, /sitemap.xml, and /ai endpoints so non-JS HTTP crawlers can read full context directly.",
                "Configured release symbol stripping (strip = \"symbols\") in Cargo.toml to keep the compiled WebAssembly binary compact (~495 KB).",
            ],
            technical_challenges: &[
                "Keeping client-side route metadata, JSON-LD entities, and static crawler text synchronized with zero server-side rendering.",
            ],
            concepts: &[
                "Rust to WebAssembly (WASM) frontend compilation with Leptos",
                "Technical SEO, Schema.org JSON-LD, and LLM crawler discoverability",
                "Cloudflare Workers Static Assets SPA routing",
            ],
            live_url: Some("https://sagarhutagi.tech"),
            live_label: Some("Visit Site ↗"),
            code_url: Some("https://github.com/sagarhutagi/rust-portfolio"),
            cover_image: "/og-image.jpg",
            tags: &["Rust", "Leptos", "WebAssembly", "Cloudflare Workers"],
            images: &["/og-image.jpg"],
        },
        Project {
            id: "black-hole",
            index: "07",
            title: "Black Hole",
            short_desc: "Anonymous real-time campus discussion board with midnight purges.",
            summary: "Anonymous campus social feed with randomized per-session handles, hashtag channels, and automated midnight IST thread wipes.",
            status: "Completed / Open Source",
            schema_type: "SoftwareApplication",
            application_category: "SocialNetworkingApplication",
            operating_system: Some("Web"),
            problem: "Traditional campus forums tie posts to persistent profiles, discouraging candid discussions and accumulating stale threads.",
            architecture: "React 19 + TypeScript + Tailwind CSS frontend (built with Vite) backed by Supabase PostgreSQL, Auth, and Realtime subscriptions for live feeds, presence tracking, hashtag channels, Hall of Fame reactions, and midnight IST purges.",
            engineering_decisions: &[
                "Assigned randomized handles per session rather than persistent user profiles to keep discussion content-focused.",
                "Used Supabase Realtime subscriptions for instant message delivery, online user counts, and reactions.",
                "Scheduled automated midnight IST purges to keep campus threads ephemeral.",
            ],
            technical_challenges: &[
                "Synchronizing real-time presence, hashtag group feeds, and reaction counts cleanly with ephemeral midnight purge behavior.",
            ],
            concepts: &[
                "Realtime publish-subscribe web architecture",
                "PostgreSQL and Supabase Realtime",
                "Ephemeral data lifecycle design",
            ],
            live_url: None,
            live_label: None,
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
            id: "9-lives",
            index: "08",
            title: "9 Lives",
            short_desc: "48h game jam puzzle-platformer where each death unlocks a new ability (1st in Art).",
            summary: "Built in 48 hours for the Delta Time game jam at PESU EC Campus: sacrificing lives grants gravity or vision modifiers needed to solve levels. Placed 1st in Art and 3rd overall.",
            status: "Completed (48h Game Jam · 1st in Art, 3rd Overall)",
            schema_type: "SoftwareApplication",
            application_category: "GameApplication",
            operating_system: Some("Desktop"),
            problem: "Designed around the Delta Time game jam prompt \"Death is not the end,\" turning failure into a core puzzle-solving tool.",
            architecture: "A 2D puzzle-platformer where a cat navigates multi-biome levels; each sacrificed life grants a gameplay modifier (such as altered gravity or vision changes) needed to unlock level progression.",
            engineering_decisions: &[
                "Tied level puzzles directly to sacrificing lives so death acts as a deliberate mechanic rather than a reset penalty.",
                "Scoped level layouts, physics, and modifiers to ship a playable multi-level build within the 48-hour jam deadline.",
            ],
            technical_challenges: &[
                "Designing puzzle levels that remain solvable and intuitive across sequential gravity and vision modifier states under a 48-hour time constraint.",
            ],
            concepts: &[
                "Gameplay mechanics and state-modifier programming",
                "Puzzle level design",
                "Rapid prototyping under jam constraints",
            ],
            live_url: Some("https://sagarhutagi.vercel.app/notes"),
            live_label: Some("View Live ↗"),
            code_url: Some("https://github.com/sagarhutagi/portfolio"),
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
            id: "notes-app",
            index: "09",
            title: "Notes App",
            short_desc: "Subject-indexed study archive for Obsidian-authored PDF notes.",
            summary: "Study platform for publishing Obsidian-authored notes as subject-categorized PDFs with in-browser reading and comment threads.",
            status: "Completed",
            schema_type: "SoftwareApplication",
            application_category: "EducationalApplication",
            operating_system: Some("Web"),
            problem: "Students sharing Markdown/Obsidian study notes needed a central, subject-organized place to read notes directly in the browser and discuss topics per document.",
            architecture: "Web archive pairing locally authored Obsidian notes exported as PDFs with subject categorization, an embedded in-browser PDF viewer, and per-note comment sections.",
            engineering_decisions: &[
                "Kept note authoring in Obsidian Markdown and standardized publishing via PDF for consistent formatting across devices.",
                "Embedded PDF viewing directly on the page next to per-note discussion threads so peers do not need to download files first.",
            ],
            technical_challenges: &[
                "Balancing clean in-browser PDF presentation with subject navigation and per-document discussion threads.",
            ],
            concepts: &[
                "Document publishing workflows (Obsidian to PDF)",
                "Embedded browser document viewing",
                "Subject taxonomy and threaded peer discussion",
            ],
            live_url: Some("https://sagarhutagi.vercel.app/notes"),
            live_label: Some("View Live ↗"),
            code_url: Some("https://github.com/sagarhutagi/portfolio"),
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

pub fn find_project(id: &str) -> Option<Project> {
    projects().into_iter().find(|p| p.id == id)
}

pub fn get_adjacent_projects(id: &str) -> (Option<Project>, Option<Project>) {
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
// SCHEMA.ORG JSON-LD BUILDERS
// ─────────────────────────────

pub fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                use std::fmt::Write;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

fn json_string_array(items: &[&str]) -> String {
    let quoted: Vec<String> = items
        .iter()
        .map(|item| format!("\"{}\"", json_escape(item)))
        .collect();
    format!("[{}]", quoted.join(", "))
}

pub fn project_json_ld(p: &Project) -> String {
    let canonical = format!("{}/project/{}", SITE_URL, p.id);
    let image = format!("{}{}", SITE_URL, p.cover_image);

    let mut fields = vec![
        "\"@context\": \"https://schema.org\"".to_string(),
        format!("\"@type\": \"{}\"", json_escape(p.schema_type)),
        format!("\"@id\": \"{}#work\"", json_escape(&canonical)),
        format!("\"name\": \"{}\"", json_escape(p.title)),
        format!("\"description\": \"{}\"", json_escape(p.summary)),
        format!("\"url\": \"{}\"", json_escape(&canonical)),
        format!("\"image\": \"{}\"", json_escape(&image)),
        format!(
            "\"author\": {{ \"@id\": \"{}/#person\" }}",
            SITE_URL
        ),
        format!(
            "\"isPartOf\": {{ \"@id\": \"{}/#website\" }}",
            SITE_URL
        ),
        format!("\"keywords\": {}", json_string_array(p.tags)),
    ];

    if p.schema_type == "SoftwareApplication" {
        fields.push(format!(
            "\"applicationCategory\": \"{}\"",
            json_escape(p.application_category)
        ));
        if let Some(os) = p.operating_system {
            fields.push(format!("\"operatingSystem\": \"{}\"", json_escape(os)));
        }
    }

    if let Some(code_url) = p.code_url {
        fields.push(format!("\"codeRepository\": \"{}\"", json_escape(code_url)));
    }
    if let Some(live_url) = p.live_url {
        fields.push(format!("\"sameAs\": \"{}\"", json_escape(live_url)));
    }

    format!("{{{}}}", fields.join(", "))
}

pub fn blog_json_ld(b: &BlogPost) -> String {
    let canonical = format!("{}/blog/{}", SITE_URL, b.id);
    let image = format!("{}{}", SITE_URL, b.cover_image);

    format!(
        "{{\
            \"@context\": \"https://schema.org\", \
            \"@type\": \"BlogPosting\", \
            \"@id\": \"{}#post\", \
            \"headline\": \"{}\", \
            \"description\": \"{}\", \
            \"url\": \"{}\", \
            \"mainEntityOfPage\": \"{}\", \
            \"datePublished\": \"{}\", \
            \"image\": \"{}\", \
            \"keywords\": {}, \
            \"author\": {{ \"@id\": \"{}/#person\" }}, \
            \"publisher\": {{ \"@id\": \"{}/#person\" }}, \
            \"isPartOf\": {{ \"@id\": \"{}/#website\" }}, \
            \"sameAs\": \"{}\"\
        }}",
        json_escape(&canonical),
        json_escape(b.title),
        json_escape(b.summary),
        json_escape(&canonical),
        json_escape(&canonical),
        json_escape(b.iso_date),
        json_escape(&image),
        json_string_array(b.tags),
        SITE_URL,
        SITE_URL,
        SITE_URL,
        json_escape(b.medium_url),
    )
}

pub fn collection_json_ld(page_type: &str, name: &str, path: &str, description: &str) -> String {
    let canonical = format!("{}{}", SITE_URL, path);
    format!(
        "{{\
            \"@context\": \"https://schema.org\", \
            \"@type\": \"{}\", \
            \"@id\": \"{}#page\", \
            \"name\": \"{}\", \
            \"description\": \"{}\", \
            \"url\": \"{}\", \
            \"about\": {{ \"@id\": \"{}/#person\" }}, \
            \"isPartOf\": {{ \"@id\": \"{}/#website\" }}\
        }}",
        json_escape(page_type),
        json_escape(&canonical),
        json_escape(name),
        json_escape(description),
        json_escape(&canonical),
        SITE_URL,
        SITE_URL,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn percent_decode_path(url: &str) -> String {
        url.replace("%20", " ")
    }

    #[test]
    fn projects_are_unique_and_ranked() {
        let list = projects();
        assert_eq!(list.len(), 9);
        assert_eq!(list[0].id, "encrypted-chat");
        assert_eq!(list[1].id, "gimmewifi");
        for (idx, p) in list.iter().enumerate() {
            assert_eq!(p.index, format!("{:02}", idx + 1));
            assert!(!p.problem.is_empty());
            assert!(!p.architecture.is_empty());
            assert!(!p.engineering_decisions.is_empty());
            assert!(!p.technical_challenges.is_empty());
            assert!(!p.concepts.is_empty());
        }
    }

    #[test]
    fn all_project_and_blog_images_exist_in_public() {
        for p in projects() {
            let cover = format!("public{}", percent_decode_path(p.cover_image));
            assert!(Path::new(&cover).exists(), "Missing cover image: {}", cover);
            for img in p.images {
                let path = format!("public{}", percent_decode_path(img));
                assert!(Path::new(&path).exists(), "Missing gallery image: {}", path);
            }
        }
        for b in blog_posts() {
            let cover = format!("public{}", percent_decode_path(b.cover_image));
            assert!(Path::new(&cover).exists(), "Missing blog image: {}", cover);
        }
    }

    #[test]
    fn json_ld_outputs_contain_no_localhost_and_escape_quotes() {
        for p in projects() {
            let json = project_json_ld(&p);
            assert!(json.contains("\"@context\": \"https://schema.org\""));
            assert!(!json.contains("localhost"));
            assert!(!json.contains("127.0.0.1"));
        }
        for b in blog_posts() {
            let json = blog_json_ld(&b);
            assert!(json.contains("\"@type\": \"BlogPosting\""));
            assert!(!json.contains("localhost"));
        }
    }

    #[test]
    fn crawler_files_stay_in_sync_with_projects_and_posts() {
        let llms = std::fs::read_to_string("public/llms.txt").expect("llms.txt missing");
        let llms_full =
            std::fs::read_to_string("public/llms-full.txt").expect("llms-full.txt missing");
        let sitemap = std::fs::read_to_string("public/sitemap.xml").expect("sitemap.xml missing");
        let robots = std::fs::read_to_string("public/robots.txt").expect("robots.txt missing");
        let index_html = std::fs::read_to_string("index.html").expect("index.html missing");

        for (label, content) in [
            ("llms.txt", &llms),
            ("llms-full.txt", &llms_full),
            ("sitemap.xml", &sitemap),
            ("robots.txt", &robots),
            ("index.html", &index_html),
        ] {
            assert!(!content.contains("localhost"), "{} contains localhost", label);
            assert!(!content.contains("127.0.0.1"), "{} contains 127.0.0.1", label);
        }

        for p in projects() {
            let url = format!("{}/project/{}", SITE_URL, p.id);
            assert!(sitemap.contains(&url), "sitemap missing {}", url);
            assert!(llms.contains(&url), "llms.txt missing {}", url);
            assert!(llms_full.contains(&url), "llms-full.txt missing {}", url);
            assert!(index_html.contains(&url), "index.html JSON-LD missing {}", url);
        }

        for b in blog_posts() {
            let url = format!("{}/blog/{}", SITE_URL, b.id);
            assert!(sitemap.contains(&url), "sitemap missing {}", url);
            assert!(llms.contains(&url), "llms.txt missing {}", url);
            assert!(llms_full.contains(&url), "llms-full.txt missing {}", url);
        }
    }
}
