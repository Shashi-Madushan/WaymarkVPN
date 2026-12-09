import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
	artifactName,
	assertVersion,
	buildManifest,
	githubBase,
	githubFeed,
	keysMatch,
	missingTargets,
	platformKey,
	readCargoVersion,
	readRustOption,
	setCargoVersion,
	setJsonVersion,
	UNIVERSAL_PLATFORMS,
	WINDOWS_PLATFORM,
	windowsInstallerName
} from '../release-lib.mjs';

test('versions must be semver', () => {
	assert.equal(assertVersion('1.2.3'), '1.2.3');
	assert.equal(assertVersion('1.2.3-beta.1'), '1.2.3-beta.1');
	for (const bad of ['1.2', 'v1.2.3', '1.2.x', '']) assert.throws(() => assertVersion(bad), bad);
});

test('reads set and unset options from app_config.rs', () => {
	const src = 'pub const APP_UPDATE_FEED: Option<&str> = None;\npub const APP_UPDATE_PUBKEY: Option<&str> = Some("abc123==");\n';
	assert.equal(readRustOption(src, 'APP_UPDATE_FEED'), null);
	assert.equal(readRustOption(src, 'APP_UPDATE_PUBKEY'), 'abc123==');
	assert.throws(() => readRustOption(src, 'NOPE'));
});

test('the package version is read and replaced without touching dependencies', () => {
	const toml = '[package]\nname = "x"\nversion = "0.1.0"\n\n[dependencies]\nserde = { version = "1" }\n';
	assert.equal(readCargoVersion(toml), '0.1.0');
	const next = setCargoVersion(toml, '0.2.0');
	assert.equal(readCargoVersion(next), '0.2.0');
	assert.ok(next.includes('serde = { version = "1" }'));
});

test('json files keep their indentation when the version changes', () => {
	assert.equal(setJsonVersion('{\n\t"version": "0.1.0"\n}\n', '0.2.0'), '{\n\t"version": "0.2.0"\n}\n');
	assert.equal(setJsonVersion('{\n  "version": "0.1.0"\n}\n', '0.2.0'), '{\n  "version": "0.2.0"\n}\n');
});

test('platform keys and artifact names match what the updater looks up', () => {
	assert.equal(platformKey('arm64'), 'darwin-aarch64');
	assert.equal(platformKey('x64'), 'darwin-x86_64');
	assert.throws(() => platformKey('ia32'));
	assert.equal(artifactName('waymark-vpn', '1.0.0', 'darwin-aarch64', 'app.tar.gz'), 'waymark-vpn_1.0.0_aarch64.app.tar.gz');
});

test('the manifest carries the signature and url for this platform', () => {
	const m = buildManifest({
		version: '1.0.0',
		notes: 'Hi',
		platform: 'darwin-aarch64',
		signature: 'SIG\n',
		url: 'https://h/x.tar.gz',
		now: new Date('2030-01-02T03:04:05Z')
	});
	assert.deepEqual(m, {
		version: '1.0.0',
		notes: 'Hi',
		pub_date: '2030-01-02T03:04:05.000Z',
		platforms: { 'darwin-aarch64': { signature: 'SIG', url: 'https://h/x.tar.gz' } }
	});
});

test('a second CPU is added to the same version, but an older version is replaced', () => {
	const first = buildManifest({ version: '1.0.0', notes: '', platform: 'darwin-aarch64', signature: 'a', url: 'u1' });
	const both = buildManifest({ version: '1.0.0', notes: '', platform: 'darwin-x86_64', signature: 'b', url: 'u2', previous: first });
	assert.deepEqual(Object.keys(both.platforms).sort(), ['darwin-aarch64', 'darwin-x86_64']);
	const next = buildManifest({ version: '1.1.0', notes: '', platform: 'darwin-x86_64', signature: 'c', url: 'u3', previous: both });
	assert.deepEqual(Object.keys(next.platforms), ['darwin-x86_64']);
});

test('github locations', () => {
	assert.equal(githubBase('me/app', '1.2.3'), 'https://github.com/me/app/releases/download/v1.2.3');
	assert.equal(githubFeed('me/app'), 'https://github.com/me/app/releases/latest/download/latest.json');
	assert.throws(() => githubBase('not a repo', '1.0.0'));
});

test('a mismatched or missing public key is caught before shipping', () => {
	assert.ok(keysMatch('KEY==', 'KEY==\n'));
	assert.ok(!keysMatch('OTHER==', 'KEY=='));
	assert.ok(!keysMatch(null, 'KEY=='));
});

test('a universal build names the Rust targets it is missing', () => {
	assert.deepEqual(missingTargets('aarch64-apple-darwin\nx86_64-apple-darwin\n'), []);
	assert.deepEqual(missingTargets('aarch64-apple-darwin\nx86_64-pc-windows-msvc\n'), ['x86_64-apple-darwin']);
	assert.deepEqual(missingTargets(''), ['aarch64-apple-darwin', 'x86_64-apple-darwin']);
});

test('universal artifacts are named for both CPUs at once', () => {
	assert.equal(artifactName('waymark-vpn', '1.0.0', 'universal', 'app.tar.gz'), 'waymark-vpn_1.0.0_universal.app.tar.gz');
	assert.equal(artifactName('waymark-vpn', '1.0.0', 'universal', 'dmg'), 'waymark-vpn_1.0.0_universal.dmg');
});

test('a universal manifest points both updater keys at the same file', () => {
	const m = buildManifest({ version: '1.0.0', notes: '', platforms: UNIVERSAL_PLATFORMS, signature: 'SIG\n', url: 'https://h/u.tar.gz' });
	assert.deepEqual(Object.keys(m.platforms).sort(), ['darwin-aarch64', 'darwin-x86_64']);
	assert.deepEqual(m.platforms['darwin-aarch64'], { signature: 'SIG', url: 'https://h/u.tar.gz' });
	assert.deepEqual(m.platforms['darwin-x86_64'], m.platforms['darwin-aarch64']);
	const previous = { version: '1.0.0', platforms: { 'windows-x86_64': { signature: 'W', url: 'w' } } };
	const kept = buildManifest({ version: '1.0.0', notes: '', platforms: UNIVERSAL_PLATFORMS, signature: 'S', url: 'u', previous });
	assert.deepEqual(Object.keys(kept.platforms).sort(), ['darwin-aarch64', 'darwin-x86_64', 'windows-x86_64']);
});

test('the Windows installer and its feed entry are named for x64', () => {
	assert.equal(windowsInstallerName('Waymark', '1.0.0'), 'Waymark_1.0.0_x64-setup.exe');
	assert.equal(artifactName('waymark-vpn', '1.0.0', WINDOWS_PLATFORM, 'setup.exe'), 'waymark-vpn_1.0.0_windows-x86_64.setup.exe');
	const mac = buildManifest({ version: '1.0.0', notes: '', platforms: UNIVERSAL_PLATFORMS, signature: 'M', url: 'm' });
	const both = buildManifest({ version: '1.0.0', notes: '', platform: WINDOWS_PLATFORM, signature: 'W', url: 'w', previous: mac });
	assert.deepEqual(Object.keys(both.platforms).sort(), ['darwin-aarch64', 'darwin-x86_64', WINDOWS_PLATFORM]);
});
