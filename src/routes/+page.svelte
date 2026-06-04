<script lang="ts">
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import { getSettings } from "$lib/ipc";

  onMount(async () => {
    try {
      const settings = await getSettings();
      if (!settings.onboardingComplete) {
        await goto("/onboarding");
      } else {
        await goto("/settings");
      }
    } catch {
      await goto("/onboarding");
    }
  });
</script>

<main class="flex min-h-screen items-center justify-center p-8">
  <p class="text-slate-400">Loading PurrCall…</p>
</main>
