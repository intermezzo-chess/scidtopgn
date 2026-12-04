// Builds the site as it is published: the Eleventy pages for /scidtopgn/,
// and the library's Rustdoc below /api/, from the same checkout. CI and the
// Pages deployment run this, so that what is checked is what is deployed.
//
//     npm run build                 the whole site, in _site/
//     npm run build -- --no-api     the pages only, without running Cargo
//
// Rustdoc is built with the `cargo` on the PATH, with warnings denied, in
// target/site-doc of the repository. Set RUSTUP_TOOLCHAIN to choose the
// toolchain, as CI does.

import { spawnSync } from "node:child_process";
import { cpSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const site = dirname(dirname(fileURLToPath(import.meta.url)));
const repository = dirname(site);
const output = join(site, "_site");
const withApi = !process.argv.includes("--no-api");

function run(command, args, options) {
    const result = spawnSync(command, args, { stdio: "inherit", ...options });
    if (result.error) throw result.error;
    if (result.status !== 0) {
        console.error(`${command} ${args.join(" ")} failed`);
        process.exit(result.status ?? 1);
    }
}

rmSync(output, { recursive: true, force: true });

const eleventy = join(site, "node_modules", "@11ty", "eleventy", "cmd.cjs");
run(process.execPath, [eleventy], {
    cwd: site,
    env: { ...process.env, NODE_ENV: "production" },
});

if (withApi) {
    const targetDir = join(repository, "target", "site-doc");
    run("cargo", ["doc", "-p", "scidtopgn", "--no-deps", "--locked", "--target-dir", targetDir], {
        cwd: repository,
        env: { ...process.env, RUSTDOCFLAGS: "-D warnings" },
    });
    const api = join(output, "api");
    mkdirSync(api, { recursive: true });
    cpSync(join(targetDir, "doc"), api, {
        recursive: true,
        filter: (source) => !source.endsWith(".lock"),
    });
    // Rustdoc has no page for /api/ itself.
    writeFileSync(
        join(api, "index.html"),
        `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<title>scidtopgn API reference</title>
<meta http-equiv="refresh" content="0; url=scidtopgn/index.html">
<link rel="canonical" href="scidtopgn/index.html">
</head>
<body>
<p>The API reference is at <a href="scidtopgn/index.html">scidtopgn</a>. The guides are at <a href="../library/">Rust library</a>.</p>
</body>
</html>
`,
    );
}

console.log(`Built ${withApi ? "the site and the API reference" : "the site"} in ${output}`);
