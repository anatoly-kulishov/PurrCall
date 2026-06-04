import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type AlertStage = "t5" | "t1" | "t0" | "custom";

export interface NextEventDto {
  title: string;
  start: string;
  conferenceUrl?: string;
  minutesLeft: number;
  eventId: string;
}

export interface AppSettings {
  offsetsMinutes: number[];
  silentHoursStart?: string;
  silentHoursEnd?: string;
  professionalMode: boolean;
  skipAllDay: boolean;
  soundEnabled: boolean;
  meowPackEnabled: boolean;
  onboardingComplete: boolean;
}

export interface AccountDto {
  id: string;
  provider: string;
  email?: string;
  displayName?: string;
}

export interface AlertPayload {
  stage: string;
  title: string;
  start: string;
  minutesLeft: number;
  conferenceUrl?: string;
  eventId: string;
  professionalMode: boolean;
}

export interface OAuthStatus {
  provider: string;
  connected: boolean;
  email?: string;
}

export interface SyncResult {
  eventsSynced: number;
  message: string;
}

export const getNextEvent = () =>
  invoke<NextEventDto | null>("get_next_event");

export const getSettings = () => invoke<AppSettings>("get_settings");

export const saveSettings = (settings: AppSettings) =>
  invoke<void>("save_settings", { settings });

export const listAccounts = () => invoke<AccountDto[]>("list_accounts");

export const disconnectAccount = (id: string) =>
  invoke<void>("disconnect_account", { id });

export const triggerTestAlert = (stage: AlertStage) =>
  invoke<void>("trigger_test_alert", { stage });

export const snoozeAlert = (minutes: number) =>
  invoke<void>("snooze_alert", { minutes });

export const dismissAlert = () => invoke<void>("dismiss_alert");

export const openMeetingUrl = (url: string) =>
  invoke<void>("open_meeting_url", { url });

export const oauthStart = (provider: string) =>
  invoke<string>("oauth_start_cmd", { provider });

export const oauthStatus = () => invoke<OAuthStatus[]>("oauth_status_cmd");

export const syncNow = () => invoke<SyncResult>("sync_now");

export const connectDemo = () => invoke<SyncResult>("connect_demo");

export const completeOauthMock = (provider: string) =>
  invoke<void>("complete_oauth_mock", { provider });

export const seedDemoEvents = () => invoke<number>("seed_demo_events");

export const eventkitAvailable = () =>
  invoke<boolean>("eventkit_available_cmd");

export const listenAlertShow = (
  handler: (payload: AlertPayload) => void,
) =>
  listen<AlertPayload>("alert:show", (e) => handler(e.payload));

export const listenPlaySound = (handler: (stage: string) => void) =>
  listen<string>("alert:play-sound", (e) => handler(e.payload));
