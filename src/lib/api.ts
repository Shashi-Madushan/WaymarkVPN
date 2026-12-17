import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

export type Mode = 'tun' | 'proxy';
export type ConnState = 'disconnected' | 'connecting' | 'connected';
export type Level = 'debug' | 'info' | 'warn' | 'error';

/** A registered protocol id; the list comes from the backend (`protocols`). */
export type Protocol = 'vless' | 'vmess' | 'trojan' | 'shadowsocks' | 'hysteria2' | 'hysteria' | 'tuic' | 'ssh' | 'wireguard';

export interface Profile {
	id: string;
	protocol: Protocol;
	name: string;
	server: string;
	port: number;
	settings: Record<string, unknown>;
	group: string | null;
	favorite: boolean;
	subscriptionId: string | null;
	/** Short description for lists, such as "Reality · grpc". Added by the backend; ignored on save. */
	summary?: string;
}

export interface Status {
	state: ConnState;
	mode: Mode;
	since: number | null;
	error: string | null;
	/** Whether the tunnel carries traffic; only meaningful while connected. */
	health: Health;
	reason: { cause: 'noNetwork' | 'serverUnreachable' | 'handshake' | 'noTraffic'; message: string } | null;
	latencyMs: number | null;
	/** Why the last attempt to connect failed. */
	failure: ErrorInfo | null;
	/** The local proxy's port while connected; it is not always 2080 when that port was busy. */
	proxyPort: number | null;
	/** The kill switch is blocking traffic outside the tunnel right now. */
	blocked: boolean;
	disconnecting: boolean;
	systemProxy?: SystemProxyState;
}

export interface ErrorInfo {
	code: string;
	title: string;
	detail: string;
	action: 'retry' | 'installEngine' | 'diagnostics' | null;
}

export type Health = 'idle' | 'verifying' | 'healthy' | 'down';

export type Hint = { kind: 'keyMismatch'; key: string } | { kind: 'unresolved' };

export interface LogLine {
	level: Level;
	text: string;
	hint: Hint | null;
}

export interface Sample {
	up: number;
	down: number;
}

export interface Traffic {
	up: number;
	down: number;
	totalUp: number;
	totalDown: number;
}

export type LogLevel = 'errors' | 'normal' | 'detailed';

export interface Settings {
	showSpeed: boolean;
	autoConnect: boolean;
	/** How much the VPN engine writes to its log. Takes effect on the next connection. */
	logLevel: LogLevel;
	/** Empty the engine's log files whenever the VPN is turned off. */
	clearLogs: boolean;
}

export interface AutoSettings {
	enabled: boolean;
	group: string | null;
}

export interface UserInfo {
	upload: number;
	download: number;
	total: number;
	expire: number;
}

export interface Subscription {
	id: string;
	name: string;
	url: string;
	intervalHours: number;
	lastUpdated: number;
	lastError: string | null;
	userInfo: UserInfo | null;
	/** Client name sent instead of the app's own; `null` uses the default. */
	userAgent: string | null;
	/** Send this Mac's device ID, for providers that limit devices. */
	sendDeviceId: boolean;
}

/** How a subscription asks for its list. */
export interface SubscriptionOptions {
	userAgent: string | null;
	sendDeviceId: boolean;
}

export interface InstalledApp {
	name: string;
	/** The bundle, such as `/Applications/Slack.app`; app rules store this. */
	path: string;
	bundleId: string | null;
}

export interface RestoreSummary {
	servers: number;
	subscriptions: number;
}

export type RouteMode = 'global' | 'rule' | 'direct';
export type RouteAction = 'proxy' | 'direct' | 'block';
export type RuleKind = 'domain' | 'domainSuffix' | 'domainKeyword' | 'ipCidr' | 'processName' | 'app';
export type RuleSetKind = 'geoip' | 'geosite';
export type DnsProvider = 'cloudflare' | 'google' | 'quad9' | 'custom' | 'system';

/** `cap` marks a block put in place by a per-app data cap. */
export type RuleOrigin = 'manual' | 'cap';

export interface Rule {
	id: string;
	enabled: boolean;
	kind: RuleKind;
	value: string;
	action: RouteAction;
	origin?: RuleOrigin;
}

export interface RuleSetRef {
	id: string;
	enabled: boolean;
	kind: RuleSetKind;
	country: string;
	action: RouteAction;
}

export interface RuleProvider {
	id: string;
	name: string;
	geoip: string;
	geosite: string;
	note: string;
}

export interface ListStatus {
	tag: string;
	kind: RuleSetKind;
	name: string;
	present: boolean;
	bytes: number;
	modified: number | null;
}

export interface RuleSetsStatus {
	downloadedFrom: string | null;
	lists: ListStatus[];
	throughTunnel: boolean;
}

export interface ListResult {
	tag: string;
	error: string | null;
}

export interface RoutingSettings {
	mode: RouteMode;
	bypassLan: boolean;
	ipv6: boolean;
	finalAction: RouteAction;
	rules: Rule[];
	ruleSets: RuleSetRef[];
	/** The id of the list source in use: a built-in one or one of `customProviders`. */
	ruleProvider: string;
	customProviders: RuleProvider[];
	dns: { provider: DnsProvider; custom: string; fakeIp: boolean };
}

export type NetworkAction = 'connect' | 'disconnect' | 'ignore';

export interface KnownNetwork {
	id: string;
	name: string;
	action: NetworkAction;
	lastSeen: number;
}

export interface NetworkSettings {
	enabled: boolean;
	networks: KnownNetwork[];
}

export interface CurrentNetwork {
	id: string;
	name: string;
}

export interface ReliabilitySettings {
	autoReconnect: boolean;
	watchdog: boolean;
	killSwitch: boolean;
	hotkey: boolean;
	proxyAuth: boolean;
	proxyPassword: string;
	/** Set the macOS system proxy while connected in Proxy Only mode. */
	systemProxy: boolean;
	/** Extra hosts and address ranges that skip the system proxy. */
	bypass: string[];
}

/** What Waymark did to the macOS proxy settings. */
export type SystemProxyState =
	| { state: 'off' }
	| { state: 'set'; port: number; services: string[] }
	| { state: 'failed'; action: 'set' | 'restore'; reason: string };

export type CapPeriod = 'day' | 'week' | 'month';
export type AtLimit = 'notify' | 'offerBlock';
export type CapState = 'ok' | 'warn80' | 'over' | 'blocked' | 'dismissed' | 'notCounting';

/** A data cap for one installed app, by its bundle path. */
export interface AppCap {
	path: string;
	limitBytes: number;
	period: CapPeriod;
	atLimit: AtLimit;
}

export interface CapStatus {
	path: string;
	name: string;
	installed: boolean;
	limitBytes: number;
	period: CapPeriod;
	atLimit: AtLimit;
	used: number;
	up: number;
	down: number;
	percent: number;
	level: number;
	state: CapState;
	offer: 'none' | 'pending' | 'taken' | 'dismissed';
	periodStart: number;
	periodEnd: number;
}

export interface UsageSettings {
	paused: boolean;
	recordApps: boolean;
	recordDomains: boolean;
	detailRetentionDays: number;
	quotaBytes: number | null;
	cycleDay: number;
	quotaAction: 'notify' | 'disconnect';
	alertCycle: number;
	alertLevel: number;
	appCaps: AppCap[];
}

export type Bucket = 'hour' | 'day' | 'week' | 'month';

export interface Filters {
	profileId?: string | null;
	mode?: string | null;
	app?: string | null;
	domain?: string | null;
}

export interface Point {
	start: number;
	up: number;
	down: number;
}

export interface UsageReport {
	series: Point[];
	total: { up: number; down: number };
	previous: { up: number; down: number } | null;
	peak: Point | null;
	connectedSecs: number;
}

export interface TopRow {
	key: string;
	up: number;
	down: number;
}

export interface QuotaStatus {
	limit: number | null;
	used: number;
	up: number;
	down: number;
	cycleStart: number;
	cycleEnd: number;
	percent: number;
}

export interface ImportSummary {
	added: number;
	duplicates: number;
	failed: string[];
	/** Servers imported with something filled in, such as default speeds: "Name: what". */
	notes: string[];
}

export interface PreviewServer {
	name: string;
	protocol: string;
	server: string;
	port: number;
	/** False for UDP protocols, where a TCP check says nothing. */
	checkable: boolean;
}

export interface ImportPreview {
	servers: PreviewServer[];
	/** Why each unreadable link was skipped. */
	errors: string[];
}

export interface RefreshSummary {
	added: number;
	removed: number;
	total: number;
	skipped: number;
	/** Why the first skipped link was skipped. */
	skippedReason: string | null;
}

export interface NodeLatency {
	id: string;
	ms: number | null;
}

export interface LiveConnection {
	id: string;
	host: string;
	destinationIp: string;
	destinationPort: string;
	process: string;
	/** The app bundle the process belongs to, when it is inside one. */
	appPath: string | null;
	network: string;
	up: number;
	down: number;
	start: string;
	chain: string;
	rule: string;
}

export interface IpInfo {
	ip: string;
	country: string;
	city: string;
	org: string;
}

export interface Diagnostics {
	system: IpInfo | null;
	tunnel: IpInfo | null;
	dns: { ip: string; geo: string } | null;
}

export interface SpeedResult {
	downMbps: number;
	upMbps: number;
	pingMs: number;
	jitterMs: number;
}

export type SpeedPhase = 'ping' | 'download' | 'upload' | 'done';

/** A live reading streamed while the speed test runs. */
export interface SpeedProgress {
	phase: SpeedPhase;
	mbps: number;
	progress: number;
	pingMs: number | null;
	jitterMs: number | null;
}

export interface Snapshot {
	profiles: Profile[];
	activeId: string | null;
	mode: Mode;
	status: Status;
	logs: LogLine[];
	traffic: Traffic;
	history: Sample[];
	settings: Settings;
	launchAtLogin: boolean;
	auto: AutoSettings;
	subscriptions: Subscription[];
	routing: RoutingSettings;
	reliability: ReliabilitySettings;
	networks: NetworkSettings;
	hotkey: string;
}

export const api = {
	appInfo: () => invoke<AppInfo>('app_info'),
	platform: () => invoke<Platform>('platform'),
	snapshot: () => invoke<Snapshot>('snapshot'),
	/** `fileName`: a dropped file's name, which names a WireGuard server read from it. */
	importText: (text: string, fileName?: string) => invoke<ImportSummary>('import_text', { text, fileName: fileName ?? null }),
	newProfile: (protocol: string) => invoke<Profile>('new_profile', { protocol }),
	saveProfile: (profile: Profile) => invoke<Profile>('save_profile', { profile }),
	duplicateProfile: (id: string) => invoke<Profile>('duplicate_profile', { id }),
	setFavorite: (id: string, favorite: boolean) => invoke<void>('set_favorite', { id, favorite }),
	setGroup: (id: string, group: string | null) => invoke<void>('set_group', { id, group }),
	profileLink: (id: string) => invoke<string>('profile_link', { id }),
	profileQr: (id: string) => invoke<string>('profile_qr', { id }),
	setAuto: (settings: AutoSettings) => invoke<void>('set_auto', { settings }),
	testAll: () => invoke<NodeLatency[]>('test_all'),
	/** Resolves to the settings as stored, with the data-cap blocks the sent copy may lack. */
	setRouting: (settings: RoutingSettings) => invoke<RoutingSettings>('set_routing', { settings }),
	ruleProviders: () => invoke<RuleProvider[]>('rule_providers'),
	ruleSetsStatus: () => invoke<RuleSetsStatus>('rule_sets_status'),
	downloadRuleSets: (tag: string | null) => invoke<ListResult[]>('download_rule_sets', { tag }),
	deleteRuleSets: (tag: string | null) => invoke<void>('delete_rule_sets', { tag }),
	/** Resolves to true when a kill switch turned on now only takes effect at the next connect. */
	setReliability: (settings: ReliabilitySettings) => invoke<boolean>('set_reliability', { settings }),
	setNetworkSettings: (settings: NetworkSettings) => invoke<void>('set_network_settings', { settings }),
	currentNetwork: () => invoke<CurrentNetwork | null>('current_network'),
	restoreNetwork: () => invoke<void>('restore_network'),
	unblockInternet: () => invoke<void>('unblock_internet'),
	rootServiceInstalled: () => invoke<boolean>('root_service_installed'),
	repairSystemProxy: () => invoke<SystemProxyState>('repair_system_proxy'),
	repairService: () => invoke<string>('repair_service'),
	exportDiagnostics: () => invoke<{ path: string; summary: string }>('diagnostics_export'),
	installRootService: () => invoke<void>('install_root_service'),
	uninstallRootService: () => invoke<void>('uninstall_root_service'),
	addSubscription: (name: string, url: string, options: SubscriptionOptions) =>
		invoke<RefreshSummary>('add_subscription', { name, url, ...options }),
	editSubscription: (id: string, name: string, url: string, options: SubscriptionOptions) =>
		invoke<void>('edit_subscription', { id, name, url, ...options }),
	installedApps: () => invoke<InstalledApp[]>('installed_apps'),
	appIcon: (path: string) => invoke<string | null>('app_icon', { path }),
	deleteProfiles: (ids: string[]) => invoke<number>('delete_profiles', { ids }),
	exportBackup: () => invoke<string>('export_backup'),
	restoreBackup: (text: string) => invoke<RestoreSummary>('restore_backup', { text }),
	refreshSubscription: (id: string) => invoke<RefreshSummary>('refresh_subscription', { id }),
	removeSubscription: (id: string) => invoke<void>('remove_subscription', { id }),
	runDiagnostics: () => invoke<Diagnostics>('run_diagnostics'),
	runSpeedTest: () => invoke<SpeedResult>('run_speed_test'),
	cancelSpeedTest: () => invoke<void>('cancel_speed_test'),
	onSpeedProgress: (handler: (progress: SpeedProgress) => void): Promise<UnlistenFn> =>
		listen<SpeedProgress>('speed-progress', (event) => handler(event.payload)),
	connections: () => invoke<LiveConnection[]>('connections_list'),
	closeConnection: (id: string) => invoke<void>('close_connection', { id }),
	closeAllConnections: () => invoke<void>('close_all_connections'),
	latencyHistory: () => invoke<Record<string, (number | null)[]>>('latency_history'),
	deleteProfile: (id: string) => invoke<void>('delete_profile', { id }),
	selectProfile: (id: string) => invoke<void>('select_profile', { id }),
	setMode: (mode: Mode) => invoke<void>('set_mode', { mode }),
	trustKey: (id: string, key: string) => invoke<void>('trust_key', { id, key }),
	clearLogs: () => invoke<void>('clear_logs'),
	crashLog: () => invoke<string>('crash_log'),
	clearCrashLog: () => invoke<void>('clear_crash_log'),
	connect: () => invoke<void>('connect'),
	disconnect: () => invoke<void>('disconnect'),
	pingProfile: (id: string) => invoke<number>('ping_profile', { id }),
	previewImport: (text: string, fileName?: string) => invoke<ImportPreview>('preview_import', { text, fileName: fileName ?? null }),
	probeServer: (server: string, port: number) => invoke<number>('probe_server', { server, port }),
	testConnection: () => invoke<number>('test_connection'),
	exitIp: () => invoke<string>('exit_ip'),
	renameProfile: (id: string, name: string) => invoke<void>('rename_profile', { id, name }),
	updateSettings: (settings: Settings) => invoke<void>('update_settings', { settings }),
	setLaunchAtLogin: (enabled: boolean) => invoke<void>('set_launch_at_login', { enabled }),
	openMainWindow: () => invoke<void>('open_main_window'),
	hideTray: () => invoke<void>('hide_tray'),
	notifyOs: (title: string, body: string) => invoke<void>('notify_os', { title, body }),
	quitApp: () => invoke<void>('quit_app')
};

export type Channel = 'stable' | 'prerelease';
export type UpdatePolicy = 'ask' | 'auto' | 'off';

export interface CoreInfo {
	path: string;
	version: string;
	tags: string[];
	source: 'system' | 'managed';
	missingTags: string[];
	outdated: boolean;
}

export interface InstalledCore {
	version: string;
	path: string;
	installedAt: number | null;
}

export interface CoreSettings {
	managedVersion: string | null;
	channel: Channel;
	autoCheck: boolean;
	lastCheck: number;
	updatePolicy: UpdatePolicy;
	pendingVersion: string | null;
	goodVersion: string | null;
	previousVersion: string | null;
}

export interface CoreRef {
	id: string;
	name: string;
	/** False for cores the app can download but cannot run connections with yet. */
	runnable: boolean;
	minVersion: string;
	requiredFeatures: string[];
}

/** What this build can do on the OS it runs on (`platform.rs`). */
export interface Platform {
	os: 'macos' | 'windows' | 'other';
	tun: boolean;
	killSwitch: boolean;
	rootService: boolean;
	systemProxy: boolean;
	appNap: boolean;
	speedInTray: boolean;
}

export interface AppInfo {
	name: string;
	brand: string;
	version: string;
	updatesConfigured: boolean;
	feedbackConfigured: boolean;
	protocols: ProtocolInfo[];
}

export type FieldKind = 'text' | 'secret' | 'select' | 'segmented' | 'toggle' | 'list' | 'multiline';
export type FieldSection = 'connection' | 'security' | 'transport' | 'advanced';

export interface FieldChoice {
	value: string;
	label: string;
}

/** One editable setting of a protocol, described by the backend. */
export interface FormField {
	/** Where the value lives in the profile, such as `sni` or `transport.path`. */
	key: string;
	label: string;
	kind: FieldKind;
	section: FieldSection;
	choices: FieldChoice[];
	optional: boolean;
	mono: boolean;
	placeholder: string | null;
	/** Shown while a toggle is on, or while the field is empty when `warnWhenEmpty`. */
	warning: string | null;
	warnWhenEmpty: boolean;
	showWhen: { key: string; values: string[] } | null;
	pattern: { regex: string; message: string } | null;
}

export interface ProtocolInfo {
	id: Protocol;
	label: string;
	schemes: string[];
	fields: FormField[];
}

export interface CoreStatus {
	core: CoreRef;
	cores: CoreRef[];
	active: CoreInfo | null;
	error: string | null;
	system: CoreInfo | null;
	installed: InstalledCore[];
	settings: CoreSettings;
	busy: boolean;
}

export interface Release {
	version: string;
	prerelease: boolean;
	publishedAt: string | null;
	notes: string;
	size: number;
	url: string;
	sha256: string | null;
}

export type DownloadKind = 'app' | 'core';

export interface DownloadProgress {
	id: string;
	kind: DownloadKind;
	title: string;
	version: string;
	stage: 'download' | 'verify' | 'extract' | 'check' | 'install' | 'done';
	received: number;
	total: number;
}

export interface DownloadFinished {
	id: string;
	kind: DownloadKind;
	title: string;
	version: string | null;
	error: string | null;
}

export interface UpdateAvailable {
	id: string;
	kind: DownloadKind;
	name: string;
	version: string;
}

export const downloadsApi = {
	cancel: () => invoke<void>('download_cancel')
};

export const coreApi = {
	status: () => invoke<CoreStatus>('core_status'),
	check: () => invoke<Release[]>('core_check'),
	use: (version: string | null) => invoke<void>('core_use', { version }),
	remove: (version: string) => invoke<void>('core_remove', { version }),
	rollback: () => invoke<string>('core_rollback'),
	removeOld: () => invoke<string[]>('core_remove_old'),
	installBackground: (version: string | null, allowUnverified = false) =>
		invoke<void>('core_install_background', { version, allowUnverified }),
	setActive: (id: string) => invoke<void>('core_set_active', { id }),
	setChannel: (channel: Channel) => invoke<void>('set_core_channel', { channel }),
	setPolicy: (policy: UpdatePolicy) => invoke<void>('set_core_update_policy', { policy }),
	brewUpgrade: () => invoke<string>('core_brew_upgrade')
};

export const usageApi = {
	report: (args: { from: number; to: number; bucket: Bucket; filters: Filters; compare: boolean }) =>
		invoke<UsageReport>('usage_report', { args }),
	top: (args: { kind: 'app' | 'domain' | 'profile'; from: number; to: number; limit: number; filters: Filters }) =>
		invoke<TopRow[]>('usage_top', { args }),
	exportCsv: (args: { from: number; to: number; bucket: Bucket; filters: Filters; compare: boolean }) =>
		invoke<string>('usage_export', { args }),
	settings: () => invoke<UsageSettings>('usage_get_settings'),
	setSettings: (settings: UsageSettings) => invoke<void>('usage_set_settings', { settings }),
	quota: () => invoke<QuotaStatus>('usage_quota'),
	reset: () => invoke<void>('usage_reset'),
	clearDetails: () => invoke<void>('usage_clear_details')
};

export type FeedbackKind = 'bug' | 'idea' | 'question';

export interface FeedbackInput {
	kind: FeedbackKind;
	message: string;
	contact: string | null;
	includeDiagnostics: boolean;
}

export interface FeedbackResult {
	/** Reference number the backend returned, if any. */
	id: string | null;
}

export const feedbackApi = {
	/** The exact JSON that would be sent, after redaction. */
	preview: (input: FeedbackInput) => invoke<string>('feedback_preview', { input }),
	send: (input: FeedbackInput) => invoke<FeedbackResult>('feedback_send', { input })
};

export interface AppUpdateInfo {
	version: string;
	notes: string | null;
}

export interface AppUpdateSettings {
	policy: UpdatePolicy;
	lastCheck: number;
}

export const appUpdateApi = {
	check: () => invoke<AppUpdateInfo | null>('app_update_check'),
	install: () => invoke<void>('app_update_install'),
	settings: () => invoke<AppUpdateSettings>('app_update_settings'),
	setPolicy: (policy: UpdatePolicy) => invoke<void>('set_app_update_policy', { policy }),
	restart: (force: boolean) => invoke<void>('app_restart', { force })
};

export const capsApi = {
	list: () => invoke<CapStatus[]>('caps_list'),
	set: (cap: AppCap) => invoke<void>('cap_set', { cap }),
	remove: (path: string) => invoke<void>('cap_remove', { path }),
	/** Blocks the app now; only allowed while its offer is pending. Reconnects the VPN once. */
	block: (path: string) => invoke<void>('cap_block', { path }),
	notNow: (path: string) => invoke<void>('cap_not_now', { path }),
	unblock: (path: string) => invoke<void>('cap_unblock', { path })
};
