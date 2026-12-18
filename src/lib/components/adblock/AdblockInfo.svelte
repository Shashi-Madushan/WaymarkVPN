<span class="caption">How it works</span>
<div class="card info">
	<p><strong>Two layers.</strong> First, when an app asks for the address of a known ad or tracking server, the answer is empty, so the ad never starts to load. Second, if an app reaches for a blocked name another way, the connection is cut as it starts.</p>
	<p><strong>Where the lists come from.</strong> Like Pi-hole, the app downloads plain-text lists that other people maintain, merges them, removes duplicates and compiles them into one list for the engine. It reads hosts files, name lists and the plain <code>||name^</code> rules found in uBlock Origin and AdGuard lists. You choose the lists, can add your own, and decide how often they refresh.</p>
	<p><strong>Why not all of uBlock Origin's lists?</strong> uBlock Origin works inside the browser, where it can see a page's full address and hide page elements. Over a VPN only the name is visible for secure sites. Many of its rules say "only when third-party" or "only this page", which would block the whole name here, so those are left out.</p>
	<p><strong>What the numbers mean.</strong> "Lookups" count blocked name requests. "Connections" count blocked connection attempts. An app that retries counts each try, so the number can be bigger than the ads you would see.</p>
	<p><strong>Private by design.</strong> Counts stay on this computer. The list of blocked names is kept only in memory, and the busiest names are saved with the counts. Clear counts removes all of it.</p>
	<p><strong>Limits.</strong> This blocks ads that come from separate ad servers. Ads served from the same address as the content, such as many video ads, cannot be told apart and still show.</p>
</div>

<style>
	.info {
		display: grid;
		gap: 8px;
		padding: 12px 14px;
		color: var(--fg-muted);
		font-size: var(--text-sm);
		line-height: 1.5;
	}
	p {
		margin: 0;
	}
	strong {
		color: var(--fg);
	}
	code {
		font-size: var(--text-xs);
	}
</style>
