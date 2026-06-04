<script lang="ts">
  import { onMount } from "svelte";
  import CatMascot from "$lib/components/CatMascot.svelte";
  import {
    dismissAlert,
    listenAlertShow,
    listenPlaySound,
    openMeetingUrl,
    snoozeAlert,
    type AlertPayload,
  } from "$lib/ipc";
  import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

  let payload = $state<AlertPayload | null>(null);

  const playSound = (stage: string) => {
    const ctx = new AudioContext();
    const osc = ctx.createOscillator();
    const gain = ctx.createGain();
    osc.connect(gain);
    gain.connect(ctx.destination);
    const freq = stage === "t0" ? 880 : stage === "t1" ? 660 : 520;
    osc.frequency.value = freq;
    gain.gain.value = 0.08;
    osc.start();
    osc.stop(ctx.currentTime + 0.25);
  };

  onMount(() => {
    const unsubs: Array<() => void> = [];
    listenAlertShow((p) => {
      payload = p;
    }).then((u) => unsubs.push(u));
    listenPlaySound((stage) => playSound(stage)).then((u) => unsubs.push(u));
    return () => unsubs.forEach((u) => u());
  });

  const handleJoin = async () => {
    if (payload?.conferenceUrl) {
      await openMeetingUrl(payload.conferenceUrl);
    }
    await dismissAlert();
    await getCurrentWebviewWindow().hide();
  };

  const handleSnooze = async (minutes: number) => {
    await snoozeAlert(minutes);
    await dismissAlert();
    await getCurrentWebviewWindow().hide();
  };

  const handleDismiss = async () => {
    await dismissAlert();
    await getCurrentWebviewWindow().hide();
  };
</script>

{#if payload}
  <div
    class="overlay-root stage-{payload.stage}"
    class:professional={payload.professionalMode}
  >
    <div class="card">
      <CatMascot stage={payload.stage} hidden={payload.professionalMode} />
      <p class="label">
        {#if payload.stage === "t0"}
          Starting now
        {:else if payload.stage === "t1"}
          1 minute left
        {:else}
          {payload.minutesLeft} minutes left
        {/if}
      </p>
      <h1 class="title">{payload.title}</h1>
      <div class="actions">
        {#if payload.conferenceUrl}
          <button type="button" class="btn primary" onclick={handleJoin}>
            Join meeting
          </button>
        {/if}
        <button
          type="button"
          class="btn"
          onclick={() => handleSnooze(5)}
        >
          Snooze 5m
        </button>
        <button type="button" class="btn ghost" onclick={handleDismiss}>
          Dismiss
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  :global(html),
  :global(body) {
    background: transparent !important;
  }

  .overlay-root {
    width: 100vw;
    height: 100vh;
    display: flex;
    align-items: flex-end;
    justify-content: flex-end;
    padding: 24px;
    background: transparent;
    pointer-events: none;
  }

  .card {
    pointer-events: auto;
    width: 380px;
    padding: 20px;
    border-radius: 20px;
    background: rgba(30, 27, 46, 0.95);
    border: 2px solid #fb923c;
    box-shadow:
      0 0 40px rgba(249, 115, 22, 0.35),
      0 12px 40px rgba(0, 0, 0, 0.4);
    animation: slide-in 0.4s ease-out;
  }

  .stage-t1 .card {
    border-color: #f97316;
    box-shadow: 0 0 60px rgba(249, 115, 22, 0.55);
  }

  .stage-t0 .card {
    border-color: #ef4444;
    box-shadow: 0 0 70px rgba(239, 68, 68, 0.45);
  }

  .professional .card {
    border-color: #64748b;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.35);
  }

  .label {
    margin: 0 0 4px;
    font-size: 0.75rem;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: #fb923c;
  }

  .title {
    margin: 0 0 16px;
    font-size: 1.25rem;
    font-weight: 600;
    line-height: 1.3;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .btn {
    border: none;
    border-radius: 10px;
    padding: 10px 14px;
    font-size: 0.875rem;
    font-weight: 600;
    cursor: pointer;
    background: #334155;
    color: #f8fafc;
  }

  .btn.primary {
    background: linear-gradient(135deg, #f97316, #ea580c);
    flex: 1 1 100%;
  }

  .btn.ghost {
    background: transparent;
    color: #94a3b8;
  }

  @keyframes slide-in {
    from {
      opacity: 0;
      transform: translateY(16px) scale(0.96);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }
</style>
