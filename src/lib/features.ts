import { invoke } from '@tauri-apps/api/core';

/** What the ad blocker stopped, split by the layer that stopped it. */
export interface BlockCounts {
	dns: number;
	connection: number;
}
export interface BlockDay extends BlockCounts {
	date: string;
}
export interface BlockedRecent {
	at: number;
	domain: string;
	layer: 'dns' | 'connection';
}
export interface AdblockStats {
	today: BlockCounts;
	week: BlockCounts;
	month: BlockCounts;
	total: BlockCounts;
	days: BlockDay[];
	top: { domain: string; count: number }[];
	recent: BlockedRecent[];
}
export interface AdblockSource {
	name: string;
	url: string;
	enabled: boolean;
}
export interface AdblockSettings {
	enabled: boolean;
	blockMode: 'null' | 'nxdomain';
	sources: AdblockSource[];
	suggestionsUrl: string;
	refreshDays: number;
	regex: string[];
	captureDns: boolean;
	blockBypass: boolean;
	dnsLayer: boolean;
	connectionLayer: boolean;
	customBlock: string[];
	allow: string[];
}
/** A list with what is known about it. */
export interface AdblockSourceInfo extends AdblockSource {
	names: number | null;
	updated: number | null;
	failed: boolean;
}
export interface AdblockBuilt {
	names: number;
	builtAt: number;
	perList: Record<string, number>;
	failed: string[];
}
export interface AdblockSuggestion {
	name: string;
	url: string;
}
export interface AdblockView {
	settings: AdblockSettings;
	sources: AdblockSourceInfo[];
	gravity: AdblockBuilt;
	active: boolean;
	captureSupported: boolean;
}

export interface WarpView {
	enabled: boolean;
	registered: boolean;
	address: string | null;
	active: boolean;
}

export interface LanAddress {
	label: string;
	interface: string;
	ip: string;
}
export interface GatewayView {
	enabled: boolean;
	port: number;
	username: string;
	password: string;
	addresses: LanAddress[];
	/** Phones on the Internet Sharing network use the tunnel with no proxy settings (macOS). */
	transparent: boolean;
	transparentSupported: boolean;
	/** The address of the Internet Sharing network, when it is on. */
	sharingNetwork: string | null;
	active: boolean;
}

export interface Adapter {
	interface: string;
	name: string;
	address: string | null;
	active: boolean;
}
export interface MultiWanSettings {
	enabled: boolean;
	links: { interface: string; enabled: boolean }[];
}
export interface MultiWanView {
	supported: boolean;
	settings: MultiWanSettings;
	adapters: Adapter[];
	active: boolean;
}

export const featuresApi = {
	adblockGet: () => invoke<AdblockView>('adblock_get'),
	adblockSet: (settings: AdblockSettings) => invoke<AdblockView>('adblock_set', { settings }),
	adblockUpdateLists: () => invoke<AdblockView>('adblock_update_lists'),
	adblockSuggestions: () => invoke<AdblockSuggestion[]>('adblock_suggestions'),
	adblockStats: () => invoke<AdblockStats>('adblock_stats'),
	adblockClearStats: () => invoke<void>('adblock_clear_stats'),
	warpGet: () => invoke<WarpView>('warp_get'),
	warpSetEnabled: (enabled: boolean) => invoke<WarpView>('warp_set_enabled', { enabled }),
	warpRegister: () => invoke<WarpView>('warp_register'),
	warpForget: () => invoke<WarpView>('warp_forget'),
	gatewayGet: () => invoke<GatewayView>('gateway_get'),
	gatewaySet: (enabled: boolean, port: number) => invoke<GatewayView>('gateway_set', { enabled, port }),
	gatewaySetTransparent: (enabled: boolean) => invoke<GatewayView>('gateway_set_transparent', { enabled }),
	gatewayNewPassword: () => invoke<GatewayView>('gateway_new_password'),
	multiwanGet: () => invoke<MultiWanView>('multiwan_get'),
	multiwanSet: (settings: MultiWanSettings) => invoke<MultiWanView>('multiwan_set', { settings })
};
