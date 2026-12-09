import { api, type SpeedProgress, type SpeedResult } from './api';

export interface SpeedPartial {
	ping: number | null;
	jitter: number | null;
	down: number | null;
	up: number | null;
}

const mean = (values: number[]) => (values.length ? values.reduce((a, b) => a + b, 0) / values.length : null);

/** Manages a tunnel speed test (ping, download, upload) and its live progress stream. */
export class SpeedTestController {
	result = $state<SpeedResult | null>(null);
	live = $state<SpeedProgress | null>(null);
	samples = $state<number[]>([]);
	partial = $state<SpeedPartial>({ ping: null, jitter: null, down: null, up: null });
	error = $state<string | null>(null);
	testing = $state(false);
	private unlisten: (() => void) | null = null;

	phase = $derived<'idle' | SpeedProgress['phase']>(this.live ? this.live.phase : this.result ? 'done' : 'idle');

	private onProgress = (event: SpeedProgress) => {
		if (this.live && this.live.phase !== event.phase) {
			if (this.live.phase === 'download') {
				this.partial.down = mean(this.samples.slice(Math.floor(this.samples.length * 0.2)));
			}
			this.samples = [];
		}
		if (event.phase === 'download' || event.phase === 'upload') {
			this.samples = [...this.samples, event.mbps];
		}
		if (event.pingMs !== null) {
			this.partial.ping = event.pingMs;
			this.partial.jitter = event.jitterMs;
		}
		this.live = event;
	};

	/** Runs the speed test through the active tunnel and streams live progress. */
	async start() {
		if (this.testing) return;
		this.testing = true;
		this.result = null;
		this.error = null;
		this.live = null;
		this.samples = [];
		this.partial = { ping: null, jitter: null, down: null, up: null };
		this.unlisten = await api.onSpeedProgress(this.onProgress);
		try {
			const res = await api.runSpeedTest();
			this.result = res;
			this.partial = { ping: res.pingMs, jitter: res.jitterMs, down: res.downMbps, up: res.upMbps };
		} catch (e) {
			const message = String(e);
			if (!message.includes('cancelled')) this.error = message;
		} finally {
			this.unlisten?.();
			this.unlisten = null;
			this.live = null;
			this.samples = [];
			this.testing = false;
		}
	}

	/** Cancels an active speed test. */
	cancel() {
		api.cancelSpeedTest();
	}

	/** Cleans up listeners and cancels any in-flight test when the host unmounts. */
	dispose() {
		if (this.testing) api.cancelSpeedTest();
		this.unlisten?.();
		this.unlisten = null;
	}
}
