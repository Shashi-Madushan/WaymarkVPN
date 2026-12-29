<script lang="ts">
	import { app } from '$lib/app.svelte';
</script>

{#if app.hint?.kind === 'keyMismatch'}
	{@const key = app.hint.key}
	<div class="banner warn" role="status">
		<span>The server presented a different certificate key than this profile trusts.</span>
		<button class="btn" onclick={() => app.trustHintedKey(key)}>Trust &amp; reconnect</button>
	</div>
{:else if app.hint?.kind === 'unresolved'}
	<div class="banner warn" role="status">The server hostname does not resolve. Check the link with its owner.</div>
{/if}
