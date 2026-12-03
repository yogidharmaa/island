<script lang="ts" generics="T extends string | number">
  // Segmented control with a sliding thumb (report period, units, language…).
  interface Option {
    value: T;
    label: string;
  }

  interface Props {
    options: Option[];
    value: T;
    onchange?: (v: T) => void;
    width?: number;
    mono?: boolean;
    accent?: string;
  }

  let { options, value = $bindable(), onchange, width = 62, mono = false, accent = 'var(--txt)' }: Props =
    $props();

  const index = $derived(Math.max(0, options.findIndex((o) => o.value === value)));

  function pick(v: T) {
    if (v === value) return;
    value = v;
    onchange?.(v);
  }
</script>

<div class="seg" class:mono style:--w="{width}px" style:--accent={accent} role="radiogroup">
  <span class="thumb" style:transform="translateX({index * width}px)"></span>
  {#each options as o (o.value)}
    <button
      type="button"
      role="radio"
      aria-checked={o.value === value}
      class:on={o.value === value}
      onclick={() => pick(o.value)}>{o.label}</button
    >
  {/each}
</div>

<style>
  .seg {
    position: relative;
    display: inline-flex;
    flex: none;
    padding: 2px;
    border-radius: 12px;
    background: #0b0b0d;
    box-shadow: inset 0 0 0 1px #26262c;
  }
  .thumb {
    position: absolute;
    top: 2px;
    left: 2px;
    width: var(--w);
    height: calc(100% - 4px);
    border-radius: 10px;
    background: #27272d;
    transition: transform 0.3s cubic-bezier(0.3, 0.7, 0.3, 1.12);
  }
  button {
    position: relative;
    width: var(--w);
    height: 20px;
    font: 600 11.5px/1 var(--font);
    color: var(--muted);
    transition: color 0.18s;
  }
  .mono button {
    font-variant-numeric: tabular-nums;
    font-size: 11px;
  }
  button:hover {
    color: var(--txt2);
  }
  button.on {
    color: var(--accent);
  }
</style>
