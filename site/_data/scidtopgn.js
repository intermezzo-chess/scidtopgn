// scidtopgn: the repository and the commit the site is built from, for the
// banner of `_includes/scidtopgn_page.liquid`. Not part of LibDoc.
import { execFileSync } from "node:child_process";

function commit() {
    if (process.env.GITHUB_SHA) return process.env.GITHUB_SHA;
    try {
        return execFileSync("git", ["rev-parse", "HEAD"], { encoding: "utf8" }).trim();
    } catch {
        return "";
    }
}

export default {
    repository: "https://github.com/intermezzo-chess/scidtopgn",
    commit: commit(),
};
