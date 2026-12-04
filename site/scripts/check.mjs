// Checks the documentation site without the network:
//
// - In the built site, _site/, every link, image, script, and style sheet of
//   every page, including the API reference, resolves to a file under
//   /scidtopgn/, and every fragment to an element of its page. So do the
//   URLs of the search indexes, and the url()s of style sheets.
// - Every link to a file of this repository on GitHub's `main`, including
//   each page's edit link, names a file in this checkout.
// - Every page has an explicit permalink, every code block names its
//   language, and every page with a Rust example is run as a doctest by
//   crates/scidtopgn/src/lib.rs.
// - Every link to the published site from the repository's Markdown and
//   Rust sources names a page, and a section, of the built site.
//
// Run `npm run build` first. External sites aren't checked.

import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, posix, relative, sep } from "node:path";
import { fileURLToPath } from "node:url";

const site = dirname(dirname(fileURLToPath(import.meta.url)));
const repository = dirname(site);
const output = join(site, "_site");
const prefix = "/scidtopgn/";
const github = "https://github.com/intermezzo-chess/scidtopgn/";

const errors = [];
const error = (where, message) => errors.push(`${where}: ${message}`);

function walk(dir, skip = () => false) {
    const files = [];
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = join(dir, entry.name);
        if (skip(path, entry)) continue;
        if (entry.isDirectory()) files.push(...walk(path, skip));
        else files.push(path);
    }
    return files;
}

// The URL path of a file in _site, such as /scidtopgn/cli/index.html.
const urlOf = (file) => prefix + relative(output, file).split(sep).join("/");

// The file a URL path names, or null if there is none.
function fileOf(path) {
    if (!path.startsWith(prefix)) return null;
    let file = join(output, ...decodeURIComponent(path.slice(prefix.length)).split("/"));
    if (existsSync(file) && statSync(file).isDirectory()) file = join(file, "index.html");
    return existsSync(file) ? file : null;
}

const ids = new Map();
function idsOf(file) {
    if (!ids.has(file)) {
        const html = readFileSync(file, "utf8");
        const found = new Set();
        for (const m of html.matchAll(/\s(?:id|name)=(?:"([^"]*)"|'([^']*)'|([^\s>]+))/g)) {
            found.add(m[1] ?? m[2] ?? m[3]);
        }
        ids.set(file, found);
    }
    return ids.get(file);
}

const external = /^(?:[a-z][a-z0-9+.-]*:|\/\/)/i;

// Checks `reference`, found in `from`, whose URL path is `base`.
function checkReference(from, base, reference) {
    if (reference === "" || reference.startsWith("#!")) return;
    if (external.test(reference)) {
        if (reference.startsWith(github)) checkGitHub(from, reference);
        return;
    }
    const url = new URL(reference, "http://site" + base);
    const file = fileOf(url.pathname);
    if (file === null) {
        error(relative(output, from), `${reference} doesn't resolve to a file under ${prefix}`);
        return;
    }
    // A browser tries the fragment as written, then decoded: Rustdoc's IDs
    // keep their escapes, such as impl-From%3CT%3E-for-T.
    const raw = url.hash.slice(1);
    const fragment = decodeURIComponent(raw);
    // Rustdoc links lines of source as #12 and #12-20.
    if (fragment === "" || /^\d+(-\d+)?$/.test(fragment) || !file.endsWith(".html")) return;
    if (!idsOf(file).has(raw) && !idsOf(file).has(fragment)) {
        error(relative(output, from), `${reference}: ${relative(output, file)} has no #${fragment}`);
    }
}

// A link to this repository on GitHub must name a file that exists here.
function checkGitHub(from, url) {
    const m = url.match(/^https:\/\/github\.com\/intermezzo-chess\/scidtopgn\/(?:blob|tree|edit)\/main\/([^#?]+)/);
    if (m && !existsSync(join(repository, ...decodeURIComponent(m[1]).split("/")))) {
        error(from, `${url} names a file that isn't in the repository`);
    }
}

function checkCss(from, base, css) {
    for (const m of css.matchAll(/url\(\s*(?:"([^"]*)"|'([^']*)'|([^)\s]*))\s*\)/g)) {
        const reference = m[1] ?? m[2] ?? m[3];
        if (!reference.startsWith("data:")) checkReference(from, base, reference);
    }
}

if (!existsSync(output)) {
    console.error("_site doesn't exist. Run `npm run build` first.");
    process.exit(1);
}
if (!existsSync(join(output, "api", "scidtopgn", "index.html"))) {
    error("_site", "has no API reference. Run `npm run build` without --no-api.");
}

for (const file of walk(output)) {
    const base = urlOf(file);
    if (file.endsWith(".html")) {
        // Scripts hold templates, not links.
        const html = readFileSync(file, "utf8")
            .replace(/<script\b[\s\S]*?<\/script>/gi, "")
            .replace(/<!--[\s\S]*?-->/g, "");
        for (const m of html.matchAll(/\s(?:href|src)=(?:"([^"]*)"|'([^']*)'|([^\s>]+))/g)) {
            checkReference(file, base, (m[1] ?? m[2] ?? m[3]).replaceAll("&amp;", "&"));
        }
        for (const m of html.matchAll(/\ssrcset="([^"]*)"/g)) {
            for (const candidate of m[1].split(",")) checkReference(file, base, candidate.trim().split(/\s+/)[0]);
        }
        for (const m of html.matchAll(/<style\b[^>]*>([\s\S]*?)<\/style>/gi)) checkCss(file, base, m[1]);
    } else if (file.endsWith(".css")) {
        checkCss(file, base, readFileSync(file, "utf8"));
    }
}

for (const index of ["search_index.json", "fuzzy_index.json"]) {
    const file = join(output, "core", "assets", "js", index);
    for (const item of JSON.parse(readFileSync(file, "utf8"))) {
        checkReference(file, urlOf(file), item.url.split("?")[0]);
    }
}

// The Markdown sources.
const pages = walk(site, (path, entry) =>
    entry.isDirectory() && ["node_modules", "_site", "core", "_includes", "_data", "scripts", "assets"].includes(entry.name),
).filter((file) => file.endsWith(".md") && relative(site, file) !== "README.md");

const doctests = readFileSync(join(repository, "crates", "scidtopgn", "src", "lib.rs"), "utf8");
const tested = new Set([...doctests.matchAll(/include_str!\("\.\.\/\.\.\/\.\.\/site\/([^"]+)"\)/g)].map((m) => m[1]));

for (const file of pages) {
    const name = relative(site, file).split(sep).join("/");
    const text = readFileSync(file, "utf8");
    if (!/^---\n[\s\S]*?^permalink: \S/m.test(text)) error(name, "has no permalink");
    let fence = null;
    let rust = false;
    for (const [i, line] of text.split("\n").entries()) {
        const m = line.match(/^(`{3,})(.*)$/);
        if (!m) continue;
        if (fence === null) {
            fence = m[1];
            const language = m[2].trim().split(/[\s,]/)[0];
            if (language === "") error(name, `line ${i + 1}: a code block without a language`);
            if (language === "rust") rust = true;
        } else if (m[1] === fence && m[2].trim() === "") {
            fence = null;
        }
    }
    for (const m of text.matchAll(/https:\/\/github\.com\/intermezzo-chess\/scidtopgn\/[^\s)>"]+/g)) checkGitHub(name, m[0]);
    if (rust && !tested.has(name)) error(name, "has a Rust example, but crates/scidtopgn/src/lib.rs doesn't run it as a doctest");
    if (!rust && tested.has(name)) error(name, "has no Rust example, but crates/scidtopgn/src/lib.rs runs it as a doctest");
}
for (const name of tested) {
    if (!existsSync(join(site, ...name.split("/")))) error("crates/scidtopgn/src/lib.rs", `runs site/${name}, which doesn't exist`);
}

// Links to the published site from the repository, such as the link pages
// that replaced the documents moved here, must name a page and section of
// this build.
const published = "https://intermezzo-chess.github.io/scidtopgn/";
const linking = [
    ...readdirSync(repository).filter((name) => name.endsWith(".md")).map((name) => join(repository, name)),
    ...walk(join(repository, "docs")).filter((file) => file.endsWith(".md")),
    ...walk(join(repository, "crates")).filter((file) => file.endsWith(".rs")),
];
for (const file of linking) {
    for (const m of readFileSync(file, "utf8").matchAll(/https:\/\/intermezzo-chess\.github\.io\/scidtopgn\/[^\s)>"'`\]]*/g)) {
        checkReference(file, prefix, prefix + m[0].slice(published.length));
    }
}

if (errors.length > 0) {
    for (const line of errors) console.error(line);
    console.error(`${errors.length} problems`);
    process.exit(1);
}
console.log(`Checked ${pages.length} pages and the built site in ${relative(repository, output)}.`);
