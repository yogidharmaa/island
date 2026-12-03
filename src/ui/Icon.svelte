<script lang="ts">
  import { ICONS, type IconName, type Shape } from '../lib/icons';

  interface Props {
    name: IconName;
    size?: number;
    stroke?: number;
  }

  let { name, size = 16, stroke = 2 }: Props = $props();

  const shapes = $derived<Shape[]>(ICONS[name] ?? []);
</script>

<svg
  class="ic"
  width={size}
  height={size}
  viewBox="0 0 24 24"
  stroke-width={stroke}
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  {#each shapes as s, i (i)}
    {#if 'd' in s}
      <path d={s.d} fill={s.fill ? 'currentColor' : 'none'} stroke={s.fill ? 'none' : 'currentColor'} />
    {:else}
      <circle cx={s.c[0]} cy={s.c[1]} r={s.c[2]} fill={s.fill ? 'currentColor' : 'none'} stroke={s.fill ? 'none' : 'currentColor'} />
    {/if}
  {/each}
</svg>

<style>
  .ic {
    display: block;
    flex: none;
  }
</style>
