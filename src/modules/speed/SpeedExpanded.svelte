<script lang="ts">
  // Download / upload cards with live number and sparkline (V.3 expanded).
  import { store, t } from '../../lib/state.svelte';
  import { fmtAxis, speedParts } from '../../lib/format';
  import Sparkline from './Sparkline.svelte';

  const pulse = $derived(store.settings.alertPulse);

  const cols = $derived([
    {
      key: 'down',
      tag: t('speed.download'),
      accent: 'var(--teal)',
      fill: 'var(--teal-fill)',
      hist: store.downHist,
      value: store.tick.down,
      high: pulse && store.tick.downHigh,
    },
    {
      key: 'up',
      tag: t('speed.upload'),
      accent: 'var(--purp)',
      fill: 'var(--purp-fill)',
      hist: store.upHist,
      value: store.tick.up,
      high: pulse && store.tick.upHigh,
    },
  ]);
</script>

<div class="cards">
  {#each cols as c (c.key)}
    {@const parts = speedParts(c.value)}
    <div class="card sc" class:hi={c.high} style:--accent={c.accent}>
      <div class="row">
        <span class="tag">{c.tag}</span>
        <span class="peak num">{t('speed.peak', { v: fmtAxis(Math.max(0, ...c.hist)) })}</span>
      </div>
      <div class="big">
        <span class="n num">{parts[0]}</span>
        <span class="u">{parts[1]}</span>
      </div>
      <Sparkline
        values={c.hist}
        color={c.high ? 'var(--yel)' : c.accent}
        fill={c.high ? 'var(--yel-fill)' : c.fill}
      />
    </div>
  {/each}
</div>

<style>
  .cards {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
    height: 100%;
  }
  .sc {
    display: flex;
    flex-direction: column;
    padding: 11px 11px 8px;
    border-radius: 17px;
    transition:
      background 0.3s,
      border-color 0.3s;
  }
  .sc.hi {
    animation: pulse-card 1.2s ease-in-out infinite;
  }
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 2px;
  }
  .sc.hi .tag {
    animation: pulse-tag 1.2s ease-in-out infinite;
  }
  .peak {
    font: 600 10px/1 var(--font);
    color: var(--dim);
  }
  .big {
    display: flex;
    align-items: baseline;
    gap: 4px;
    margin: 7px 0 auto 1px;
  }
  .n {
    font: 600 25px/1 var(--font-display);
    color: var(--accent);
    letter-spacing: -0.01em;
  }
  .sc.hi .n {
    animation: pulse-yel 1.2s ease-in-out infinite;
  }
  .u {
    font: 600 12px/1 var(--font);
    color: var(--txt2);
  }
</style>
