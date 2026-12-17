// Turns GitHub release data into download numbers. No network or file access here, so it can be tested.

/** What a release file is, from its name. */
export function kindOf(name) {
	const n = name.toLowerCase();
	if (n === 'latest.json') return 'updateChecks';
	if (n.endsWith('.dmg')) return 'macInstaller';
	if (n.endsWith('.app.tar.gz')) return 'macUpdate';
	if (n.endsWith('.exe') || n.endsWith('.msi')) return 'windowsInstaller';
	return 'other';
}

/**
 * Counts per release and in total. `updateChecks` is how many times installed apps fetched latest.json,
 * which is the closest thing to a user count that needs no tracking in the app.
 * `installs` are first-time downloads: installers only, since update archives are fetched by existing users.
 */
export function summarize(releases) {
	const empty = () => ({ macInstaller: 0, macUpdate: 0, windowsInstaller: 0, updateChecks: 0, other: 0 });
	const total = empty();
	const rows = releases
		.filter((r) => !r.draft)
		.map((r) => {
			const counts = empty();
			for (const a of r.assets ?? []) counts[kindOf(a.name)] += a.download_count ?? 0;
			for (const k of Object.keys(total)) total[k] += counts[k];
			return { tag: r.tag_name, prerelease: !!r.prerelease, ...counts, installs: counts.macInstaller + counts.windowsInstaller };
		});
	return { rows, total: { ...total, installs: total.macInstaller + total.windowsInstaller } };
}

/** The change since an earlier snapshot of the same total, or null when there is none. */
export function changeSince(previous, total) {
	if (!previous) return null;
	return {
		installs: total.installs - previous.installs,
		updateChecks: total.updateChecks - previous.updateChecks,
		macUpdate: total.macUpdate - previous.macUpdate
	};
}

export function formatTable(summary) {
	const head = ['Release', 'Mac installer', 'Windows installer', 'Mac update', 'Update checks'];
	const line = (r) => [r.tag, r.macInstaller, r.windowsInstaller, r.macUpdate, r.updateChecks].map(String);
	const lines = [head, ...summary.rows.map(line), ['Total', ...line({ tag: '', ...summary.total }).slice(1)]];
	const widths = head.map((_, i) => Math.max(...lines.map((l) => l[i].length)));
	return lines.map((l) => l.map((c, i) => (i ? c.padStart(widths[i]) : c.padEnd(widths[i]))).join('  ')).join('\n');
}
