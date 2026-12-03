<script lang="ts">
  // Live activity meter in the middle of the compact island (V.3 bars).
  import { store } from '../../lib/state.svelte';

  const COLORS = ['#2dd4bf', '#5ac0d8', '#7fb3e8', '#a39ef2', '#c084fc'];
  const SHAPE = [0.7, 0.85, 1, 0.85, 0.7];

  let levels = $state<number[]>([0, 0, 0, 0, 0]);

  $effect(() => {
    const total = store.tick.down + store.tick.up;
    // 0 at idle, 1 at ≈10 MB/s, log-scaled so small traffic still moves.
    const lvl = total <= 0 ? 0 : Math.min(1, Math.log10(1 + total / 1024) / Math.log10(1 + 10240));
    levels = SHAPE.map((s) => (lvl > 0 ? lvl * s * (0.55 + 0.45 * Math.random()) : 0));
  });
</script>

<div class="bars" class:ghost={store.ghost} aria-hidden="true">
  {#each levels as v, i (i)}
    <i style:--c={COLORS[i]} style:transform="scaleY({(2.6 + 10.4 * v) / 13})"></i>
  {/each}
</div>

<style>
  .bars {
    display: flex;
    align-items: center;
    gap: 2.4px;
    height: 13px;
    flex: none;
  }
  i {
    display: block;
    width: 2.6px;
    height: 13px;
    border-radius: 2px;
    background: var(--c);
    transition: transform 0.5s cubic-bezier(0.3, 0.7, 0.3, 1.1);
  }
  .ghost i {
    background: color-mix(in srgb, var(--c) 50%, #38bdf8);
  }
</style>
