<script lang="ts">
  import { onMount } from "svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import CatMascot from "$lib/components/CatMascot.svelte";
  import {
    disconnectAccount,
    getNextEvent,
    getSettings,
    listAccounts,
    oauthStart,
    saveSettings,
    syncNow,
    triggerTestAlert,
    type AccountDto,
    type AppSettings,
    type NextEventDto,
  } from "$lib/ipc";

  let settings = $state<AppSettings | null>(null);
  let accounts = $state<AccountDto[]>([]);
  let nextEvent = $state<NextEventDto | null>(null);
  let status = $state("");

  const load = async () => {
    settings = await getSettings();
    accounts = await listAccounts();
    nextEvent = await getNextEvent();
  };

  onMount(() => {
    load();
    const id = setInterval(load, 30_000);
    return () => clearInterval(id);
  });

  const persist = async () => {
    if (!settings) return;
    await saveSettings(settings);
    status = "Saved";
  };

  const handleSync = async () => {
    const r = await syncNow();
    status = r.message;
    await load();
  };

  const handleOAuth = async (provider: string) => {
    try {
      const url = await oauthStart(provider);
      await openUrl(url);
      status = "Browser opened — finish sign-in, then Sync now.";
    } catch (e) {
      status = String(e);
    }
  };
</script>

<main class="mx-auto max-w-lg p-6 pb-12">
  <header class="mb-6 flex items-center gap-4">
    <CatMascot stage="t5" />
    <div>
      <h1 class="text-xl font-bold text-orange-400">PurrCall</h1>
      <p class="text-xs text-slate-400">Settings</p>
    </div>
  </header>

  {#if nextEvent}
    <section class="mb-6 rounded-xl border border-slate-700 bg-slate-800/50 p-4">
      <p class="text-xs uppercase text-slate-500">Next meeting</p>
      <p class="font-semibold">{nextEvent.title}</p>
      <p class="text-sm text-orange-300">in {nextEvent.minutesLeft} min</p>
    </section>
  {/if}

  {#if settings}
    <section class="mb-6 space-y-4">
      <h2 class="font-semibold">Alerts</h2>
      <label class="flex items-center gap-2 text-sm">
        <input
          type="checkbox"
          bind:checked={settings.soundEnabled}
          onchange={persist}
        />
        Sound enabled
      </label>
      <label class="flex items-center gap-2 text-sm">
        <input
          type="checkbox"
          bind:checked={settings.professionalMode}
          onchange={persist}
        />
        Professional mode (hide cat)
      </label>
      <label class="flex items-center gap-2 text-sm">
        <input
          type="checkbox"
          bind:checked={settings.skipAllDay}
          onchange={persist}
        />
        Skip all-day events
      </label>
      <label class="flex items-center gap-2 text-sm">
        <input
          type="checkbox"
          bind:checked={settings.meowPackEnabled}
          onchange={persist}
        />
        Meow sound pack
      </label>
      <div class="flex gap-2">
        <button type="button" class="btn" onclick={() => triggerTestAlert("t5")}>
          Test T-5
        </button>
        <button type="button" class="btn" onclick={() => triggerTestAlert("t1")}>
          Test T-1
        </button>
        <button type="button" class="btn" onclick={() => triggerTestAlert("t0")}>
          Test T-0
        </button>
      </div>
    </section>

    <section class="mb-6 space-y-3">
      <h2 class="font-semibold">Accounts</h2>
      {#each accounts as acc (acc.id)}
        <div
          class="flex items-center justify-between rounded-lg bg-slate-800/60 px-3 py-2 text-sm"
        >
          <span>{acc.provider} {acc.email ?? ""}</span>
          <button
            type="button"
            class="text-xs text-red-400"
            onclick={() => disconnectAccount(acc.id).then(load)}
          >
            Disconnect
          </button>
        </div>
      {:else}
        <p class="text-sm text-slate-500">No accounts — use demo or OAuth.</p>
      {/each}
      <button type="button" class="btn w-full" onclick={handleSync}>
        Sync now
      </button>
      <button
        type="button"
        class="btn w-full"
        onclick={() => handleOAuth("google")}
      >
        Add Google
      </button>
      <button
        type="button"
        class="btn w-full"
        onclick={() => handleOAuth("microsoft")}
      >
        Add Microsoft
      </button>
    </section>
  {/if}

  <p class="text-xs text-slate-500">
    <a href="/onboarding" class="text-orange-400">Replay onboarding</a>
    · Calendar data stays on device ·
    <a
      href="https://github.com"
      target="_blank"
      rel="noreferrer"
      class="text-orange-400">Privacy</a
    >
  </p>
  {#if status}
    <p class="mt-2 text-sm text-green-400">{status}</p>
  {/if}
</main>

<style>
  .btn {
    border: none;
    border-radius: 8px;
    padding: 8px 12px;
    font-size: 0.875rem;
    font-weight: 600;
    background: #334155;
    color: #f8fafc;
    cursor: pointer;
  }
</style>
