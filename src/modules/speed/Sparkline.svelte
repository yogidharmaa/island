<script lang="ts">
  // Smooth, gently scrolling sparkline: each new sample slides in from the
  // right over one second instead of jumping (the V.3 chart redrew in steps).
  import { tick } from 'svelte';
  import { areaPath, smoothPath, sparkPoints } from '../../lib/chart';

  interface Props {
    values: number[];
    color: string;
    fill: string;
    height?: number;
  }

  let { values, color, fill, height = 34 }: Props = $props();

  let width = $state(160);
  let slide = $state(true);
  let prevFirst = 0;
  let lastRef: number[] | null = null;

  const n = $derived(values.length);
  const step = $derived(n > 1 ? width / (n - 1) : 0);
  // One extra (just dropped) sample on the left keeps the edge filled while sliding.
  const pts = $derived.by(() => {
    const base = sparkPoints([prevFirst, ...values], width + step, height);
    return base.map((p) => ({ x: p.x - step, y: p.y }));
  });
  const line = $derived(smoothPath(pts));
  const area = $derived(areaPath(pts, height));

  $effect.pre(() => {
    const v = values;
    if (lastRef && lastRef !== v) {
      prevFirst = lastRef[0] ?? 0;
      slide = false;
      // Let one frame render the shifted start before sliding back to 0.
      tick().then(() =>
        requestAnimationFrame(() =>
          requestAnimationFrame(() => {
            slide = true;
          }),
        ),
      );
    }
    lastRef = v;
  });
</script>

<div class="spark" bind:clientWidth={width} style:height="{height}px">
  <svg width={width} {height} viewBox="0 0 {width} {height}">
    <line x1="0" y1={height - 0.5} x2={width} y2={height - 0.5} class="base" />
    <g class="track" class:slide style:transform="translateX({slide ? 0 : step}px)">
      <path d={area} fill={fill} />
      <path d={line} fill="none" stroke={color} stroke-width="1.6" stroke-linejoin="round" stroke-linecap="round" />
    </g>
  </svg>
</div>

<style>
  .spark {
    width: 100%;
    overflow: hidden;
  }
  svg {
    display: block;
    overflow: hidden;
  }
  .base {
    stroke: #1c1c21;
    stroke-width: 1;
    stroke-dasharray: 2 3;
  }
  .track.slide {
    transition: transform 0.95s linear;
  }
  path {
    transition:
      fill 0.3s,
      stroke 0.3s;
  }
</style>
