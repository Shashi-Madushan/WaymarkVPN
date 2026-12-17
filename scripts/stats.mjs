#!/usr/bin/env node
// Download numbers for the app's GitHub releases. Reads public release data only; the app reports nothing.
//
//   npm run stats                       print the table
//   npm run stats -- --save             also keep a snapshot so the next run shows what changed
//   npm run stats -- --json             machine-readable output
//
// "Installs" are first-time installer downloads. "Update checks" is how often installed apps fetched
// latest.json, a rough stand-in for active users: one install checks many times, and a manual check counts too.
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { changeSince, formatTable, summarize } from './stats-lib.mjs';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const args = process.argv.slice(2);
const flag = (name) => args.includes(name);
const repoArg = args.indexOf('--github');
const repo = repoArg >= 0 ? args[repoArg + 1] : 'Shashi-Madushan/WaymarkVPN';
const history = join(root, 'release', 'stats-history.json');

function fetchReleases() {
	try {
		const out = execFileSync('gh', ['api', '--paginate', `repos/${repo}/releases?per_page=100`], { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
		// --paginate prints one JSON array per page.
		return out.split(/\n(?=\[)/).flatMap((page) => JSON.parse(page));
	} catch {
		console.error('stats: could not read releases with the GitHub CLI. Run `gh auth status`, or pass --github owner/repo.');
		process.exit(1);
	}
}

const summary = summarize(fetchReleases());
const snapshots = existsSync(history) ? JSON.parse(readFileSync(history, 'utf8')) : [];
const previous = snapshots.at(-1);
const change = changeSince(previous?.total, summary.total);

if (flag('--json')) {
	console.log(JSON.stringify({ ...summary, change, since: previous?.at ?? null }, null, 2));
} else {
	console.log(formatTable(summary));
	console.log(`\nInstalls (first-time downloads): ${summary.total.installs}`);
	console.log(`Update checks (rough active-user signal): ${summary.total.updateChecks}`);
	if (change) console.log(`Since ${previous.at}: ${change.installs >= 0 ? '+' : ''}${change.installs} installs, ${change.updateChecks >= 0 ? '+' : ''}${change.updateChecks} update checks`);
}

if (flag('--save')) {
	mkdirSync(dirname(history), { recursive: true });
	writeFileSync(history, JSON.stringify([...snapshots, { at: new Date().toISOString(), total: summary.total }], null, 2));
	console.error('stats: snapshot saved');
}
