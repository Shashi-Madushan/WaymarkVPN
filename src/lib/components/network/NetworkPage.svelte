<script lang="ts">
	import GatewayCard from './GatewayCard.svelte';
	import MultiWanCard from './MultiWanCard.svelte';
	import WarpCard from './WarpCard.svelte';
</script>

<div class="page">
	<WarpCard />
	<GatewayCard />
	<MultiWanCard />
</div>

<style>
	.page {
		display: grid;
		gap: 12px;
	}
</style>
