#![allow(dead_code)]

use std::fs;
use std::path::Path;

#[path = "../data.rs"]
mod data;

use data::{blog_posts, projects, NAME, SITE_URL};

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn replace_title(html: &str, new_title: &str) -> String {
    if let Some(start) = html.find("<title>") {
        if let Some(rel_end) = html[start..].find("</title>") {
            let end = start + rel_end + "</title>".len();
            let mut out = String::with_capacity(html.len());
            out.push_str(&html[..start]);
            out.push_str(&format!("<title>{}</title>", new_title));
            out.push_str(&html[end..]);
            return out;
        }
    }
    html.to_string()
}

fn find_attr_pos(html: &str, attr_key: &str, attr_val: &str) -> Option<usize> {
    let quoted = format!("{}=\"{}\"", attr_key, attr_val);
    if let Some(pos) = html.find(&quoted) {
        return Some(pos);
    }
    let unquoted_space = format!("{}={} ", attr_key, attr_val);
    if let Some(pos) = html.find(&unquoted_space) {
        return Some(pos);
    }
    let unquoted_end = format!("{}={}>", attr_key, attr_val);
    html.find(&unquoted_end)
}

fn replace_single_tag(html: &str, attr_key: &str, attr_val: &str, new_tag: &str) -> String {
    if let Some(pos) = find_attr_pos(html, attr_key, attr_val) {
        if let (Some(tag_start), Some(rel_end)) = (html[..pos].rfind('<'), html[pos..].find('>')) {
            let tag_end = pos + rel_end + 1;
            let mut out = String::with_capacity(html.len());
            out.push_str(&html[..tag_start]);
            out.push_str(new_tag);
            out.push_str(&html[tag_end..]);
            return out;
        }
    }
    html.to_string()
}

fn replace_noscript(html: &str, inner_html: &str) -> String {
    if let (Some(start), Some(end)) = (html.find("<noscript>"), html.find("</noscript>")) {
        let mut out = String::with_capacity(html.len());
        out.push_str(&html[..start]);
        out.push_str("<noscript>\n");
        out.push_str(inner_html);
        out.push_str("\n    </noscript>");
        out.push_str(&html[end + "</noscript>".len()..]);
        out
    } else {
        html.to_string()
    }
}

struct RouteMeta {
    rel_dir: String,
    title: String,
    desc: String,
    canonical: String,
    og_type: &'static str,
    image: String,
    noscript: String,
}

fn render_route_html(base_html: &str, meta: &RouteMeta) -> String {
    let t = html_escape(&meta.title);
    let d = html_escape(&meta.desc);
    let u = html_escape(&meta.canonical);
    let img = html_escape(&meta.image);

    let mut html = base_html.to_string();
    html = replace_title(&html, &t);
    html = replace_single_tag(
        &html,
        "name",
        "description",
        &format!("<meta name=\"description\" content=\"{}\">", d),
    );
    html = replace_single_tag(
        &html,
        "rel",
        "canonical",
        &format!("<link rel=\"canonical\" href=\"{}\">", u),
    );
    html = replace_single_tag(
        &html,
        "property",
        "og:type",
        &format!("<meta property=\"og:type\" content=\"{}\">", meta.og_type),
    );
    html = replace_single_tag(
        &html,
        "property",
        "og:url",
        &format!("<meta property=\"og:url\" content=\"{}\">", u),
    );
    html = replace_single_tag(
        &html,
        "property",
        "og:title",
        &format!("<meta property=\"og:title\" content=\"{}\">", t),
    );
    html = replace_single_tag(
        &html,
        "property",
        "og:description",
        &format!("<meta property=\"og:description\" content=\"{}\">", d),
    );
    html = replace_single_tag(
        &html,
        "property",
        "og:image",
        &format!("<meta property=\"og:image\" content=\"{}\">", img),
    );
    html = replace_single_tag(
        &html,
        "property",
        "og:image:secure_url",
        &format!("<meta property=\"og:image:secure_url\" content=\"{}\">", img),
    );
    html = replace_single_tag(
        &html,
        "name",
        "twitter:url",
        &format!("<meta name=\"twitter:url\" content=\"{}\">", u),
    );
    html = replace_single_tag(
        &html,
        "name",
        "twitter:title",
        &format!("<meta name=\"twitter:title\" content=\"{}\">", t),
    );
    html = replace_single_tag(
        &html,
        "name",
        "twitter:description",
        &format!("<meta name=\"twitter:description\" content=\"{}\">", d),
    );
    html = replace_single_tag(
        &html,
        "name",
        "twitter:image",
        &format!("<meta name=\"twitter:image\" content=\"{}\">", img),
    );
    html = replace_noscript(&html, &meta.noscript);
    html
}

fn main() {
    let dist_dir = Path::new("dist");
    let base_html = fs::read_to_string(dist_dir.join("index.html"))
        .expect("dist/index.html must exist before running prerender");

    let default_img = format!("{}/og-image.jpg", SITE_URL);
    let mut routes = vec![
        RouteMeta {
            rel_dir: "projects".to_string(),
            title: format!("Projects — {}", NAME),
            desc: "Ranked software, AI, cryptography, and hardware projects by Sagar Hutagi.".to_string(),
            canonical: format!("{}/projects", SITE_URL),
            og_type: "website",
            image: default_img.clone(),
            noscript: format!(
                "        <main style=\"max-width:720px;margin:40px auto;padding:0 20px;font-family:Georgia,serif;line-height:1.6;\"><h1>Projects — {}</h1><p>Ranked software, AI, cryptography, and hardware projects by Sagar Hutagi.</p><p><a href=\"{}\">Home</a> · <a href=\"{}/ai\">AI Index</a> · <a href=\"{}/llms-full.txt\">llms-full.txt</a></p></main>",
                html_escape(NAME), SITE_URL, SITE_URL, SITE_URL
            ),
        },
        RouteMeta {
            rel_dir: "writing".to_string(),
            title: format!("Writing — {}", NAME),
            desc: "Articles on open source, technology, events, and side projects by Sagar Hutagi.".to_string(),
            canonical: format!("{}/writing", SITE_URL),
            og_type: "website",
            image: default_img.clone(),
            noscript: format!(
                "        <main style=\"max-width:720px;margin:40px auto;padding:0 20px;font-family:Georgia,serif;line-height:1.6;\"><h1>Writing — {}</h1><p>Articles on open source, technology, events, and side projects by Sagar Hutagi.</p><p><a href=\"{}\">Home</a> · <a href=\"{}/ai\">AI Index</a> · <a href=\"{}/llms-full.txt\">llms-full.txt</a></p></main>",
                html_escape(NAME), SITE_URL, SITE_URL, SITE_URL
            ),
        },
        RouteMeta {
            rel_dir: "ai".to_string(),
            title: format!("AI & Crawler Index — {}", NAME),
            desc: "Structured portfolio index for AI assistants, search engines, and web crawlers.".to_string(),
            canonical: format!("{}/ai", SITE_URL),
            og_type: "website",
            image: default_img.clone(),
            noscript: format!(
                "        <main style=\"max-width:720px;margin:40px auto;padding:0 20px;font-family:Georgia,serif;line-height:1.6;\"><h1>AI &amp; Crawler Index — {}</h1><p>Structured portfolio index for AI assistants, search engines, and web crawlers.</p><p><a href=\"{}/llms.txt\">/llms.txt</a> · <a href=\"{}/llms-full.txt\">/llms-full.txt</a> · <a href=\"{}/sitemap.xml\">/sitemap.xml</a></p></main>",
                html_escape(NAME), SITE_URL, SITE_URL, SITE_URL
            ),
        },
    ];

    for p in projects() {
        let img = p
            .images
            .first()
            .map(|i| format!("{}{}", SITE_URL, i))
            .unwrap_or_else(|| default_img.clone());
        routes.push(RouteMeta {
            rel_dir: format!("project/{}", p.id),
            title: format!("{} — {}", p.title, NAME),
            desc: p.short_desc.to_string(),
            canonical: format!("{}/project/{}", SITE_URL, p.id),
            og_type: "website",
            image: img,
            noscript: format!(
                "        <main style=\"max-width:720px;margin:40px auto;padding:0 20px;font-family:Georgia,serif;line-height:1.6;\"><h1>{}</h1><p>{}</p><p><strong>Status:</strong> {} · <strong>Stack:</strong> {}</p><p><a href=\"{}/projects\">All Projects</a> · <a href=\"{}/llms-full.txt\">llms-full.txt</a></p></main>",
                html_escape(p.title),
                html_escape(p.problem),
                html_escape(p.status),
                html_escape(&p.tags.join(", ")),
                SITE_URL,
                SITE_URL
            ),
        });
    }

    for b in blog_posts() {
        let img = format!("{}{}", SITE_URL, b.cover_image);
        routes.push(RouteMeta {
            rel_dir: format!("blog/{}", b.id),
            title: format!("{} — {}", b.title, NAME),
            desc: b.summary.to_string(),
            canonical: format!("{}/blog/{}", SITE_URL, b.id),
            og_type: "article",
            image: img,
            noscript: format!(
                "        <main style=\"max-width:720px;margin:40px auto;padding:0 20px;font-family:Georgia,serif;line-height:1.6;\"><h1>{}</h1><p><em>{}</em></p><p>{}</p><p><a href=\"{}/writing\">All Writing</a> · <a href=\"{}\">Read on Medium</a></p></main>",
                html_escape(b.title),
                html_escape(b.date),
                html_escape(b.summary),
                SITE_URL,
                html_escape(b.medium_url)
            ),
        });
    }

    let count = routes.len();
    for meta in routes {
        let out_dir = dist_dir.join(&meta.rel_dir);
        fs::create_dir_all(&out_dir).expect("create route dir");
        let rendered = render_route_html(&base_html, &meta);
        fs::write(out_dir.join("index.html"), rendered).expect("write route index.html");
    }

    let today = std::process::Command::new("date")
        .args(["-u", "+%Y-%m-%d"])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "2026-12-19".to_string());

    let mut sitemap = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");
    let static_entries = [
        ("", "1.0"),
        ("/projects", "0.9"),
        ("/writing", "0.8"),
        ("/ai", "0.8"),
        ("/llms.txt", "0.8"),
        ("/llms-full.txt", "0.8"),
    ];
    for (path, prio) in static_entries {
        sitemap.push_str(&format!(
            "  <url>\n    <loc>{}{}</loc>\n    <lastmod>{}</lastmod>\n    <changefreq>monthly</changefreq>\n    <priority>{}</priority>\n  </url>\n",
            SITE_URL, path, today, prio
        ));
    }
    for p in projects() {
        sitemap.push_str(&format!(
            "  <url>\n    <loc>{}/project/{}</loc>\n    <lastmod>{}</lastmod>\n    <changefreq>monthly</changefreq>\n    <priority>0.8</priority>\n  </url>\n",
            SITE_URL, p.id, today
        ));
    }
    for b in blog_posts() {
        sitemap.push_str(&format!(
            "  <url>\n    <loc>{}/blog/{}</loc>\n    <lastmod>{}</lastmod>\n    <changefreq>monthly</changefreq>\n    <priority>0.8</priority>\n  </url>\n",
            SITE_URL, b.id, today
        ));
    }
    sitemap.push_str("</urlset>\n");
    fs::write(dist_dir.join("sitemap.xml"), sitemap).expect("write dist/sitemap.xml");

    println!("Prerendered {} route HTML files and sitemap.xml into dist/", count);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prerender_preserves_minified_head_and_jsonld_script() {
        let sample = "<!doctype html><html lang=en><meta charset=utf-8><title>Old</title><meta content=\"Old desc\" name=description><link href=https://sagarhutagi.tech/ rel=canonical><meta content=website property=og:type><meta content=https://sagarhutagi.tech/ property=og:url><meta content=\"Old\" property=og:title><meta content=\"Old desc\" property=og:description><meta content=https://sagarhutagi.tech/og.jpg property=og:image><meta content=https://sagarhutagi.tech/og.jpg property=og:image:secure_url><meta content=https://sagarhutagi.tech/ name=twitter:url><meta content=\"Old\" name=twitter:title><meta content=\"Old desc\" name=twitter:description><meta content=https://sagarhutagi.tech/og.jpg name=twitter:image><script id=site-jsonld type=application/ld+json>\n{\"@context\":\"https://schema.org\"}\n</script></head><body><noscript>old</noscript></body></html>";
        let meta = RouteMeta {
            rel_dir: "projects".to_string(),
            title: "Projects — Sagar Hutagi".to_string(),
            desc: "New desc".to_string(),
            canonical: "https://sagarhutagi.tech/projects".to_string(),
            og_type: "website",
            image: "https://sagarhutagi.tech/og-image.jpg".to_string(),
            noscript: "<main>Projects</main>".to_string(),
        };
        let out = render_route_html(sample, &meta);
        assert!(out.starts_with("<!doctype html><html lang=en>"));
        assert!(out.contains("<title>Projects — Sagar Hutagi</title>"));
        assert!(out.contains("<link rel=\"canonical\" href=\"https://sagarhutagi.tech/projects\">"));
        assert!(out.contains("<script id=site-jsonld type=application/ld+json>"));
        assert!(out.contains("<main>Projects</main>"));
    }
}
