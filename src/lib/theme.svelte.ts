import { getCurrentWindow } from '@tauri-apps/api/window';

export type ThemeMode = 'system' | 'light' | 'dark';

const KEY = 'waymark-vpn.theme';

function read(): ThemeMode {
	try {
		const saved = localStorage.getItem(KEY);
		return saved === 'light' || saved === 'dark' ? saved : 'system';
	} catch {
		return 'system';
	}
}

class ThemeStore {
	mode = $state<ThemeMode>('system');

	init() {
		this.mode = read();
		this.apply();
		window.addEventListener('storage', (event) => {
			if (event.key !== KEY) return;
			this.mode = read();
			this.apply();
		});
	}

	set(mode: ThemeMode) {
		this.mode = mode;
		try {
			localStorage.setItem(KEY, mode);
		} catch {
		}
		this.apply();
	}

	private apply() {
		const root = document.documentElement;
		if (this.mode === 'system') root.removeAttribute('data-theme');
		else root.setAttribute('data-theme', this.mode);
		try {
			getCurrentWindow()
				.setTheme(this.mode === 'system' ? null : this.mode)
				.catch(() => {});
		} catch {
		}
	}
}

export const theme = new ThemeStore();
