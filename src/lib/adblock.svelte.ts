import { app } from './app.svelte';
import { featuresApi, type AdblockSettings, type AdblockStats, type AdblockSuggestion, type AdblockView } from './features';

class AdblockStore {
	view = $state<AdblockView | null>(null);
	stats = $state<AdblockStats | null>(null);
	busy = $state(false);
	suggestions = $state<AdblockSuggestion[] | null>(null);
	finding = $state(false);

	async load() {
		try {
			[this.view, this.stats] = await Promise.all([featuresApi.adblockGet(), featuresApi.adblockStats()]);
		} catch (e) {
			app.notify(String(e));
		}
	}

	async refreshStats() {
		try {
			this.stats = await featuresApi.adblockStats();
		} catch {
			/* the next refresh tries again */
		}
	}

	/** Saves a change to the settings; resolves to false (and tells the user) if it was refused. */
	async save(change: Partial<AdblockSettings>): Promise<boolean> {
		if (!this.view) return false;
		try {
			this.view = await featuresApi.adblockSet({ ...$state.snapshot(this.view.settings), ...change });
			return true;
		} catch (e) {
			app.notify(String(e));
			return false;
		}
	}

	async updateLists() {
		this.busy = true;
		try {
			this.view = await featuresApi.adblockUpdateLists();
			app.notify('Block lists are up to date.', 'info');
		} catch (e) {
			app.notify(String(e));
		} finally {
			this.busy = false;
		}
	}

	/** Reads the page of recommended lists named in the settings. */
	async findLists() {
		this.finding = true;
		try {
			this.suggestions = await featuresApi.adblockSuggestions();
		} catch (e) {
			app.notify(String(e));
		} finally {
			this.finding = false;
		}
	}

	async clearStats() {
		await featuresApi.adblockClearStats();
		await this.refreshStats();
	}
}

export const adblock = new AdblockStore();
