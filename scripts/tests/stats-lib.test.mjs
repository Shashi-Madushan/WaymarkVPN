import test from 'node:test';
import assert from 'node:assert/strict';
import { changeSince, kindOf, summarize } from '../stats-lib.mjs';

const release = (tag, assets, extra = {}) => ({ tag_name: tag, assets: assets.map(([name, download_count]) => ({ name, download_count })), ...extra });

test('files are told apart by name', () => {
	assert.equal(kindOf('latest.json'), 'updateChecks');
	assert.equal(kindOf('waymark-vpn_0.5.0_universal.dmg'), 'macInstaller');
	assert.equal(kindOf('waymark-vpn_0.5.0_universal.app.tar.gz'), 'macUpdate');
	assert.equal(kindOf('waymark-vpn_0.5.0_windows-x64-unsigned.setup.exe'), 'windowsInstaller');
	assert.equal(kindOf('notes.txt'), 'other');
});

test('installs count installers only, and totals add across releases', () => {
	const s = summarize([
		release('v0.5.0', [['latest.json', 2], ['a.app.tar.gz', 2], ['a.dmg', 1], ['a.exe', 1]]),
		release('v0.4.0', [['latest.json', 14], ['b.app.tar.gz', 3], ['b.dmg', 3]])
	]);
	assert.equal(s.total.installs, 5);
	assert.equal(s.total.updateChecks, 16);
	assert.equal(s.total.macUpdate, 5);
	assert.equal(s.rows[0].installs, 2);
});

test('drafts are ignored and a release without files counts zero', () => {
	const s = summarize([release('v1', [['a.dmg', 9]], { draft: true }), { tag_name: 'v2' }]);
	assert.equal(s.rows.length, 1);
	assert.equal(s.total.installs, 0);
});

test('change since a snapshot', () => {
	assert.equal(changeSince(null, { installs: 1, updateChecks: 1, macUpdate: 1 }), null);
	assert.deepEqual(changeSince({ installs: 5, updateChecks: 16, macUpdate: 5 }, { installs: 8, updateChecks: 30, macUpdate: 6 }), { installs: 3, updateChecks: 14, macUpdate: 1 });
});
