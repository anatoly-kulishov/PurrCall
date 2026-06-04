<script lang="ts">
  let { stage = "t5", hidden = false }: { stage?: string; hidden?: boolean } =
    $props();
</script>

{#if !hidden}
  <div
    class="cat-mascot stage-{stage}"
    class:stage-t5={stage === "t5"}
    class:stage-t1={stage === "t1"}
    class:stage-t0={stage === "t0"}
    role="img"
    aria-label="PurrCall cat mascot"
  >
    <div class="cat-face">
      <span class="ear ear-l"></span>
      <span class="ear ear-r"></span>
      <span class="eye eye-l"></span>
      <span class="eye eye-r"></span>
      <span class="nose"></span>
      <span class="whisker w1"></span>
      <span class="whisker w2"></span>
    </div>
    <div class="cat-body"></div>
    <div class="cat-tail"></div>
  </div>
{/if}

<style>
  .cat-mascot {
    position: relative;
    width: 140px;
    height: 120px;
    margin: 0 auto 12px;
  }

  .cat-face {
    position: absolute;
    left: 50%;
    top: 8px;
    width: 72px;
    height: 64px;
    transform: translateX(-50%);
    background: #fb923c;
    border-radius: 45% 45% 40% 40%;
    box-shadow: inset -4px -6px 0 #ea580c;
  }

  .ear {
    position: absolute;
    top: -14px;
    width: 22px;
    height: 26px;
    background: #fb923c;
    border-radius: 4px 4px 0 0;
  }
  .ear-l {
    left: 4px;
    transform: rotate(-18deg);
  }
  .ear-r {
    right: 4px;
    transform: rotate(18deg);
  }

  .eye {
    position: absolute;
    top: 26px;
    width: 10px;
    height: 12px;
    background: #1e1b2e;
    border-radius: 50%;
  }
  .eye-l {
    left: 18px;
  }
  .eye-r {
    right: 18px;
  }

  .nose {
    position: absolute;
    left: 50%;
    top: 40px;
    width: 10px;
    height: 8px;
    transform: translateX(-50%);
    background: #f472b6;
    border-radius: 40% 40% 50% 50%;
  }

  .whisker {
    position: absolute;
    top: 44px;
    width: 28px;
    height: 2px;
    background: #fde68a;
  }
  .w1 {
    left: -20px;
    transform: rotate(-8deg);
  }
  .w2 {
    right: -20px;
    transform: rotate(8deg);
  }

  .cat-body {
    position: absolute;
    bottom: 0;
    left: 50%;
    width: 90px;
    height: 48px;
    transform: translateX(-50%);
    background: #f97316;
    border-radius: 40% 40% 30% 30%;
  }

  .cat-tail {
    position: absolute;
    right: 8px;
    bottom: 12px;
    width: 36px;
    height: 12px;
    background: #fb923c;
    border-radius: 12px;
    transform-origin: left center;
    animation: wag 1.2s ease-in-out infinite;
  }

  .stage-t5 .cat-face {
    animation: stretch 2s ease-in-out infinite;
  }
  .cat-mascot.stage-t1 {
    animation: run-bob 0.35s ease-in-out infinite;
  }
  .cat-mascot.stage-t0 {
    animation: jump 0.6s ease-in-out infinite;
  }

  @keyframes wag {
    0%,
    100% {
      transform: rotate(-8deg);
    }
    50% {
      transform: rotate(18deg);
    }
  }

  @keyframes stretch {
    0%,
    100% {
      transform: translateX(-50%) scaleY(1);
    }
    50% {
      transform: translateX(-50%) scaleY(1.08) translateY(-4px);
    }
  }

  @keyframes run-bob {
    0%,
    100% {
      transform: translateY(0);
    }
    50% {
      transform: translateY(-6px);
    }
  }

  @keyframes jump {
    0%,
    100% {
      transform: translateY(0) scale(1);
    }
    40% {
      transform: translateY(-14px) scale(1.05);
    }
  }
</style>
