<script lang="ts">
	import WindowControls from '$lib/components/WindowControls.svelte';
	import { platform } from '$lib/platform.svelte';
	import { onMount } from 'svelte';
	import { listen } from '@tauri-apps/api/event';
	import { app } from '$lib/app.svelte';
	import { importMessage } from '$lib/format';
	import { header } from '$lib/header.svelte';
	import { core } from '$lib/core.svelte';
	import { appUpdate } from '$lib/appUpdate.svelte';
	import { downloads } from '$lib/downloads.svelte';
	import { clipboardWatch } from '$lib/clipboard.svelte';
	import { onboarding } from '$lib/onboarding.svelte';
	import ConnectionsPage from '$lib/components/ConnectionsPage.svelte';
	import CorePage from '$lib/components/CorePage.svelte';
	import DiagnosticsPage from '$lib/components/DiagnosticsPage.svelte';
	import HomePage from '$lib/components/HomePage.svelte';
	import DownloadsMenu from '$lib/components/DownloadsMenu.svelte';
	import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
	import CrashLogDialog from '$lib/components/CrashLogDialog.svelte';
	import FeedbackDialog from '$lib/components/FeedbackDialog.svelte';
	import EngineInstallDialog from '$lib/components/EngineInstallDialog.svelte';
	import OnboardingDialog from '$lib/components/OnboardingDialog.svelte';
	import LogView from '$lib/components/LogView.svelte';
	import ProfilesPage from '$lib/components/ProfilesPage.svelte';
	import RoutingPage from '$lib/components/RoutingPage.svelte';
	import SettingsView from '$lib/components/SettingsView.svelte';
	import Sidebar from '$lib/components/Sidebar.svelte';
	import AdblockPage from '$lib/components/adblock/AdblockPage.svelte';
	import NetworkPage from '$lib/components/network/NetworkPage.svelte';
	import AppsPage from '$lib/components/AppsPage.svelte';
	import { pageForKey, type Page } from '$lib/pages';
	import WhatsNewPage from '$lib/components/WhatsNewPage.svelte';
	import { whatsNew } from '$lib/whatsNew.svelte';
	import UsagePage from '$lib/components/UsagePage.svelte';

	const titles: Record<Page, string> = {
		home: 'Home',
		profiles: 'Servers',
		usage: 'Data usage',
		routing: 'Routing',
		apps: 'App controls',
		connections: 'Connections',
		diagnostics: 'Diagnostics',
		core: 'Engine',
		logs: 'Logs',
		settings: 'Settings',
		whatsnew: "What's new",
		adblock: 'Ad blocker',
		network: 'Network'
	};

	const subtitles: Record<Page, string> = {
		home: '',
		profiles: 'Choose, import and test your servers',
		usage: '',
		routing: 'Decide which traffic goes through the VPN',
		apps: 'Choose how each app uses the VPN, and set data limits',
		connections: 'Live connections passing through the tunnel',
		diagnostics: 'Speed, leak and connectivity checks',
		core: 'The sing-box engine that powers the tunnel',
		logs: 'Technical output for troubleshooting',
		settings: 'Startup, reliability, data limit and shortcuts',
		whatsnew: 'Recent changes and new features',
		adblock: 'Block ads and trackers, and see what was stopped',
		network: 'WARP, phone gateway and multiple network links'
	};

	let page = $state<Page>('home');

	function onkeydown(e: KeyboardEvent) {
		if (!(platform.isMac ? e.metaKey || e.ctrlKey : e.ctrlKey) || e.altKey || e.shiftKey) return;
		const next = e.key === ',' ? 'settings' : pageForKey(e.key);
		if (next) {
			e.preventDefault();
			page = next;
		}
	}

	onMount(() => {
		app.init().then(() => appUpdate.init());
		downloads.init();
		core.init();
		clipboardWatch.start();
		// Chosen from the menu bar: Settings, or a page in View.
		const menu = listen<Page>('navigate', (event) => (page = event.payload));
		return () => {
			clipboardWatch.stop();
			menu.then((stop) => stop());
		};
	});

	$effect(() => {
		if (app.pendingImport) page = 'profiles';
	});

	$effect(() => {
		if (!app.loaded || onboarding.seen) return;
		if (app.profiles.length === 0) onboarding.show();
		else onboarding.markSeen();
	});

	async function importOffer() {
		const text = clipboardWatch.offer;
		if (!text) return;
		clipboardWatch.dismiss();
		const { summary, error } = await app.importText(text);
		if (summary) app.notify(importMessage(summary), 'info');
		else if (error) app.notify(error);
	}

	const badges = $derived<Partial<Record<Page, string>>>((core.updateAvailable ? { core: '1' } : {}));

	$effect(() => {
		if (page === 'whatsnew') whatsNew.markSeen();
	});
</script>

<svelte:window {onkeydown} />

<div class="app" class:windows={platform.isWindows}>
	<div class="titlebar" data-tauri-drag-region>{#if platform.isWindows}<span class="app-name">{app.info.name}</span>{/if}</div>
	{#if platform.isWindows}<WindowControls />{/if}
	<aside data-tauri-drag-region>
		<Sidebar {page} {badges} onselect={(p) => (page = p)} />
	</aside>

	<section class="content">
		<header data-tauri-drag-region><div class="titles"><h1>{titles[page]}</h1>{#if subtitles[page]}<p>{subtitles[page]}</p>{/if}</div>
			<div class="actions">
				{#if header.actions}{@render header.actions()}{/if}
				<DownloadsMenu />
			</div>
		</header>
		{#if clipboardWatch.offer}
			<div class="banner offer" role="status">
				<span>A server link was copied.</span>
				<span class="banner-actions">
					<button class="btn" onclick={() => clipboardWatch.dismiss()}>Dismiss</button>
					<button class="btn primary" onclick={importOffer}>Import</button>
				</span>
			</div>
		{/if}
		<main class:fill={page === 'logs'}>
			{#if page === 'home'}
				<HomePage onnavigate={(p) => (page = p)} />
			{:else if page === 'profiles'}
				<ProfilesPage />
			{:else if page === 'usage'}
				<UsagePage onnavigate={(p) => (page = p)} />
			{:else if page === 'routing'}
				<RoutingPage onnavigate={(p) => (page = p)} />
			{:else if page === 'adblock'}
				<AdblockPage />
			{:else if page === 'network'}
				<NetworkPage />
			{:else if page === 'apps'}
				<AppsPage />
			{:else if page === 'connections'}
				<ConnectionsPage />
			{:else if page === 'diagnostics'}
				<DiagnosticsPage />
			{:else if page === 'core'}
				<CorePage />
			{:else if page === 'logs'}
				<LogView />
			{:else if page === 'whatsnew'}
				<WhatsNewPage onnavigate={(p) => (page = p)} />
			{:else}
				<SettingsView />
			{/if}
		</main>
	</section>
</div>

<OnboardingDialog onnavigate={(p) => (page = p)} />
<EngineInstallDialog open={core.promptInstall} />
<FeedbackDialog />
<CrashLogDialog />
<ConfirmDialog
	open={appUpdate.confirmRestart}
	title="Restart and disconnect?"
	message="The VPN will disconnect while the app restarts into the new version. It does not reconnect on its own unless auto-connect is on."
	confirmLabel="Restart"
	danger={false}
	onconfirm={() => appUpdate.restart(true)}
	onclose={() => (appUpdate.confirmRestart = false)}
/>

<style>
	.app {
		position: relative;
		height: 100vh;
		overflow: hidden;
		display: grid;
		grid-template-columns: calc(var(--sidebar-w) + 2 * var(--pane-gap)) minmax(0, 1fr);
		grid-template-rows: minmax(0, 1fr);
	}
	.titlebar {
		position: absolute;
		inset: 0 0 auto 0;
		height: var(--toolbar-h);
		z-index: 1;
	}
	.app-name {
		position: absolute;
		left: 14px;
		top: 0;
		line-height: 32px;
		font-size: var(--text-sm);
		color: var(--fg-muted);
		pointer-events: none;
	}

	/*
	 * The sidebar floats on the page. It is a hole in the page color, which its outermost shadow paints
	 * around it, so the window's own translucent material shows through.
	 */
	aside {
		margin: var(--pane-gap);
		padding-top: 46px;
		overflow-y: auto;
		overscroll-behavior: contain;
		scrollbar-width: none;
		border-radius: var(--r-pane);
		background: radial-gradient(var(--dots) 1px, transparent 1px) 0 0 / 12px 12px, var(--pane);
		box-shadow: 0 0 0 0.5px var(--edge), 0 2px 14px rgb(0 0 0 / 0.08), 0 0 0 100vmax var(--bg);
	}
	.content {
		position: relative;
		display: flex;
		flex-direction: column;
		min-width: 0;
		min-height: 0;
		overflow-y: auto;
		overscroll-behavior: contain;
		background: var(--bg);
	}

	/* The toolbar. Content fades out underneath it while scrolling. */
	header {
		position: sticky;
		top: 0;
		z-index: 3;
		flex: none;
		display: flex;
		align-items: center;
		justify-content: space-between;
		flex-wrap: wrap;
		gap: 6px 12px;
		width: 100%;
		max-width: calc(var(--content-max) + 2 * var(--page-pad));
		min-height: var(--toolbar-h);
		margin-inline: auto;
		padding: 9px var(--page-pad) 11px;
		background: linear-gradient(var(--bg) calc(100% - 11px), transparent);
	}
	.titles {
		pointer-events: none;
	}
	h1 {
		margin: 0;
		font-size: var(--text-lg);
		font-weight: 600;
		line-height: 1.25;
	}
	header p {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--fg-muted);
	}
	.actions {
		display: flex;
		align-items: center;
		flex-wrap: wrap;
		gap: 8px;
		-webkit-app-region: no-drag;
	}
	.offer {
		flex: none;
		width: calc(100% - 2 * var(--page-pad));
		max-width: var(--content-max);
		margin: 4px auto 8px;
	}
	main {
		flex: 1 0 auto;
		width: 100%;
		padding: 4px var(--page-pad) 24px;
	}
	main > :global(*) {
		max-width: var(--content-max);
		margin-inline: auto;
	}
	main.fill {
		display: flex;
		flex-direction: column;
		flex: 1 1 0;
		min-height: 0;
	}

	.windows .titlebar {
		height: 32px;
	}
	.windows aside {
		padding-top: 40px;
		box-shadow: none;
	}
	.windows .content {
		border-left: 1px solid var(--hairline);
	}
	.windows header {
		padding-top: 36px;
	}
	@media (max-width: 759px) {
		.app {
			grid-template-columns: calc(var(--rail-w) + 2 * var(--pane-gap)) minmax(0, 1fr);
		}
	}
</style>
