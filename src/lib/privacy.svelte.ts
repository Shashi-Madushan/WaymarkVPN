const KEY = 'waymark-vpn.revealed-addresses';

/** Keys for the things that can be hidden, so each one has its own switch. */
export const privacyKey = {
	exitIp: 'exit-ip',
	server: (profileId: string) => `server:${profileId}`
};

function read(): Record<string, true> {
	try {
		const list = JSON.parse(localStorage.getItem(KEY) ?? '[]');
		return Array.isArray(list) ? Object.fromEntries(list.map((key) => [String(key), true as const])) : {};
	} catch {
		return {};
	}
}

class PrivacyStore {
	private revealed = $state<Record<string, true>>({});

	init() {
		this.revealed = read();
		window.addEventListener('storage', (event) => {
			if (event.key === KEY) this.revealed = read();
		});
	}

	isHidden(key: string): boolean {
		return !this.revealed[key];
	}

	toggle(key: string) {
		const next = { ...this.revealed };
		if (next[key]) delete next[key];
		else next[key] = true;
		this.revealed = next;
		try {
			localStorage.setItem(KEY, JSON.stringify(Object.keys(next)));
		} catch {
		}
	}
}

export const privacy = new PrivacyStore();
