<script lang="ts">
  import CatMascot from "$lib/components/CatMascot.svelte";
  import {
    completeOauthMock,
    connectDemo,
    getSettings,
    oauthStart,
    saveSettings,
    syncNow,
    triggerTestAlert,
  } from "$lib/ipc";
  import { goto } from "$app/navigation";
  import { openUrl } from "@tauri-apps/plugin-opener";

  let step = $state(1);
  let message = $state("");
  let loading = $state(false);

  const finishOnboarding = async () => {
    const settings = await getSettings();
    await saveSettings({ ...settings, onboardingComplete: true });
    await goto("/settings");
  };

  const handleDemo = async () => {
    loading = true;
    message = "";
    try {
      const r = await connectDemo();
      message = r.message;
      step = 2;
    } catch (e) {
      message = String(e);
    } finally {
      loading = false;
    }
  };

  const handleOAuth = async (provider: string) => {
    loading = true;
    message = "";
    try {
      if (!import.meta.env.PROD) {
        await completeOauthMock(provider);
        await syncNow();
        message = `${provider} connected (dev mock). Set env vars for real OAuth.`;
        step = 2;
        return;
      }
      const url = await oauthStart(provider);
      await openUrl(url);
      message = "Complete sign-in in your browser, then return here.";
      step = 2;
    } catch (e) {
      message = String(e);
    } finally {
      loading = false;
    }
  };

  const handleTest = async () => {
    await triggerTestAlert("t5");
    step = 3;
  };
</script>

<main class="mx-auto max-w-md p-6">
  <header class="mb-8 text-center">
    <CatMascot stage="t5" />
    <h1 class="mt-2 text-2xl font-bold text-orange-400">PurrCall</h1>
    <p class="text-sm text-slate-400">Your cat won't let you miss meetings</p>
  </header>

  {#if step === 1}
    <section class="space-y-3">
      <h2 class="text-lg font-semibold">Connect a calendar</h2>
      <p class="text-sm text-slate-400">
        Read-only access. Data stays on your device.
      </p>
      <button
        type="button"
        class="btn w-full"
        disabled={loading}
        onclick={handleDemo}
      >
        Try demo calendar
      </button>
      <button
        type="button"
        class="btn w-full"
        disabled={loading}
        onclick={() => handleOAuth("google")}
      >
        Connect Google
      </button>
      <button
        type="button"
        class="btn w-full"
        disabled={loading}
        onclick={() => handleOAuth("microsoft")}
      >
        Connect Microsoft
      </button>
    </section>
  {:else if step === 2}
    <section class="space-y-3">
      <h2 class="text-lg font-semibold">You're set</h2>
      <p class="text-sm text-slate-400">{message || "Calendar linked."}</p>
      <button type="button" class="btn primary w-full" onclick={() => (step = 3)}>
        Continue
      </button>
    </section>
  {:else}
    <section class="space-y-3">
      <h2 class="text-lg font-semibold">Preview alert</h2>
      <p class="text-sm text-slate-400">
        See how your cat wakes you 5 minutes before a call.
      </p>
      <button type="button" class="btn primary w-full" onclick={handleTest}>
        Show T-5 alert
      </button>
      <button type="button" class="btn w-full" onclick={finishOnboarding}>
        Open settings
      </button>
    </section>
  {/if}

  {#if message && step === 1}
    <p class="mt-4 text-xs text-slate-500">{message}</p>
  {/if}
</main>

<style>
  .btn {
    border: none;
    border-radius: 10px;
    padding: 12px 16px;
    font-weight: 600;
    background: #334155;
    color: #f8fafc;
    cursor: pointer;
  }
  .btn:disabled {
    opacity: 0.5;
  }
  .btn.primary {
    background: linear-gradient(135deg, #f97316, #ea580c);
  }
</style>
