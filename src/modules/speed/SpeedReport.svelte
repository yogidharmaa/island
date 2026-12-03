<script lang="ts">
  // Usage report (V.3 report view): period switch, chart with hover tooltip,
  // KPI column, 7-day / month totals and PNG export.
  import { store, t } from '../../lib/state.svelte';
  import { fmtAxis, fmtTotal } from '../../lib/format';
  import { bucketLabel, bucketTip, reportSubtitle } from '../../lib/i18n';
  import { nearestIndex, reportMax, smoothPath, type Pt } from '../../lib/chart';
  import type { ReportMode } from '../../lib/types';
  import IconButton from '../../ui/IconButton.svelte';
  import Icon from '../../ui/Icon.svelte';
  import Segmented from '../../ui/Segmented.svelte';

  const H = 230;
  let W = $state(300);
  let hover = $state<number | null>(null);

  const rep = $derived(store.report);
  const buckets = $derived(rep?.buckets ?? []);
  const mode = $derived<ReportMode>(rep?.mode ?? store.reportMode);
  const maxVal = $derived(reportMax(buckets));

  const pl = 46;
  const pt = 22;
  const pr = $derived(W - 14);
  const pb = H - 30;
  const plotH = pb - pt;

  const step = $derived((pr - pl) / Math.max(buckets.length - 1, 1));
  const down = $derived<Pt[]>(buckets.map((b, i) => ({ x: pl + i * step, y: pb - (b.recv / maxVal) * plotH })));
  const up = $derived<Pt[]>(buckets.map((b, i) => ({ x: pl + i * step, y: pb - (b.sent / maxVal) * plotH })));
  const downPath = $derived(smoothPath(down));
  const upPath = $derived(smoothPath(up));
  const skipOdd = $derived(step < 30);

  const modes = $derived([
    { value: 'daily' as ReportMode, label: t('report.daily') },
    { value: 'weekly' as ReportMode, label: t('report.weekly') },
    { value: 'monthly' as ReportMode, label: t('report.monthly') },
  ]);

  const tip = $derived.by(() => {
    if (hover == null || !buckets[hover]) return null;
    const b = buckets[hover];
    const apps = b.apps.length ? b.apps.join(', ') : '-';
    const bw = 158;
    const x = down[hover].x;
    const left = Math.max(6, Math.min(x + 10 + bw <= pr ? x + 10 : x - 10 - bw, W - bw - 6));
    return {
      left,
      x,
      yd: down[hover].y,
      yu: up[hover].y,
      title: `${bucketTip(store.lang, mode, b.key, b.current)} • ${fmtTotal(b.recv + b.sent)}`,
      recv: fmtTotal(b.recv),
      sent: fmtTotal(b.sent),
      apps: apps.length > 26 ? `${apps.slice(0, 24)}…` : apps,
    };
  });

  function onMove(e: PointerEvent) {
    const box = (e.currentTarget as SVGSVGElement).getBoundingClientRect();
    const x = e.clientX - box.left;
    hover = buckets.length ? nearestIndex(x, pl, pr, buckets.length) : null;
  }

  // Keep the numbers fresh while the report is open.
  $effect(() => {
    const id = setInterval(() => void store.loadReport(), 10_000);
    return () => clearInterval(id);
  });
</script>

<div class="rep">
  <header class="fh">
    <IconButton icon="back" title={t('btn.back')} size={26} onclick={() => store.setView('expanded')} />
    <div class="fh-title center">
      <div class="t-title">{t('report.title')}</div>
      <div class="t-small sub">{rep ? reportSubtitle(store.lang, mode, rep.today) : ' '}</div>
    </div>
    <span class="spacer"></span>
    <button type="button" class="btn" disabled={!rep} onclick={() => store.exportReport()}>
      <Icon name="export" size={13} />{t('report.export')}
    </button>
  </header>

  <div class="seg">
    <Segmented options={modes} value={store.reportMode} onchange={(m: ReportMode) => store.setReportMode(m)} width={66} />
  </div>

  <div class="card chart">
    <div class="plot" bind:clientWidth={W}>
      <svg
        width={W}
        height={H}
        viewBox="0 0 {W} {H}"
        onpointermove={onMove}
        onpointerleave={() => (hover = null)}
        role="img"
        aria-label={t('report.title')}
      >
        {#each [0, 0.5, 1] as f (f)}
          {@const gy = Math.round(pb - plotH * f) + 0.5}
          <line x1={pl} y1={gy} x2={pr} y2={gy} class="grid" class:base={f === 0} />
          <text x={pl - 8} y={gy} class="axis" text-anchor="end" dominant-baseline="middle">{fmtAxis(maxVal * f)}</text>
        {/each}

        {#each buckets as b, i (b.key)}
          {#if !(skipOdd && i % 2 === 1 && i !== buckets.length - 1)}
            <text x={pl + i * step} y={pb + 17} class="xl" class:cur={b.current} text-anchor="middle"
              >{bucketLabel(store.lang, mode, b.key, b.current)}</text
            >
          {/if}
        {/each}

        {#key `${mode}:${buckets.length}`}
          <path d={upPath} style:d={`path("${upPath}")`} class="ln up" pathLength="1" />
          <path d={downPath} style:d={`path("${downPath}")`} class="ln down" pathLength="1" />
          {#each up as p, i (i)}
            <circle r="2.5" class="dot up" style:transform="translate({p.x}px, {p.y}px)" />
          {/each}
          {#each down as p, i (i)}
            <circle r="2.5" class="dot down" style:transform="translate({p.x}px, {p.y}px)" />
          {/each}
        {/key}

        {#if tip}
          <line x1={tip.x} y1={pt - 6} x2={tip.x} y2={pb} class="cross" />
          <circle cx={tip.x} cy={tip.yu} r="4.4" class="hdot up" />
          <circle cx={tip.x} cy={tip.yd} r="4.4" class="hdot down" />
        {/if}
      </svg>

      {#if tip}
        <div class="tip" style:left="{tip.left}px">
          <div class="t-body-b ellipsis tt">{tip.title}</div>
          <div class="tv num"><span class="d">↓{tip.recv}</span><span class="u">↑{tip.sent}</span></div>
          <div class="t-small ellipsis">{t('report.apps', { apps: tip.apps })}</div>
        </div>
      {/if}
    </div>

    <div class="kpi">
      <div class="k">
        <div class="kl down"><i></i>{t('report.download')}</div>
        <div class="kv num">{fmtTotal(rep?.recv ?? 0)}</div>
      </div>
      <div class="k">
        <div class="kl up"><i></i>{t('report.upload')}</div>
        <div class="kv num">{fmtTotal(rep?.sent ?? 0)}</div>
      </div>
      <div class="k">
        <div class="kl tot"><i></i>{t('report.total')}</div>
        <div class="kv num">{fmtTotal((rep?.recv ?? 0) + (rep?.sent ?? 0))}</div>
      </div>
    </div>
  </div>

  <div class="foot">
    <span><b>{t('report.days7')}</b><span class="num">{fmtTotal(rep?.sum7 ?? 0)}</span></span>
    <span><b>{t('report.month')}</b><span class="num">{fmtTotal(rep?.month ?? 0)}</span></span>
  </div>
  <div class="wm">{t('wm')}</div>
</div>

<style>
  .rep {
    position: absolute;
    inset: 0;
    padding: 10px 16px 0;
    display: flex;
    flex-direction: column;
  }
  .spacer {
    flex: 1;
  }
  .sub {
    margin-top: 2px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    font-size: 11.5px;
    color: var(--muted);
  }
  .seg {
    display: flex;
    justify-content: center;
    margin-top: 6px;
  }
  .chart {
    position: relative;
    display: flex;
    height: 232px;
    margin-top: 10px;
    border-radius: 20px;
    overflow: hidden;
  }
  .plot {
    position: relative;
    flex: 1;
    min-width: 0;
  }
  svg {
    display: block;
  }
  .grid {
    stroke: #1c1c21;
    stroke-width: 1;
    stroke-dasharray: 2 3;
  }
  .grid.base {
    stroke: #2a2a30;
    stroke-dasharray: none;
  }
  .axis {
    font: 600 10px var(--font);
    fill: var(--muted);
  }
  .xl {
    font: 400 10.5px var(--font);
    fill: var(--muted);
  }
  .xl.cur {
    font-weight: 700;
    fill: var(--txt);
  }
  .ln {
    fill: none;
    stroke-width: 2;
    stroke-linejoin: round;
    stroke-linecap: round;
    stroke-dasharray: 1;
    stroke-dashoffset: 1;
    animation: draw 0.8s var(--ease-out) forwards;
    transition: d 0.6s var(--ease-out);
  }
  .ln.up {
    stroke: var(--purp);
    animation-delay: 0.08s;
  }
  .ln.down {
    stroke: var(--teal);
  }
  @keyframes draw {
    to {
      stroke-dashoffset: 0;
    }
  }
  .dot {
    transition: transform 0.6s var(--ease-out);
    animation: pop 0.5s 0.45s var(--ease-out) backwards;
  }
  .dot.up {
    fill: var(--purp);
  }
  .dot.down {
    fill: var(--teal);
  }
  @keyframes pop {
    from {
      opacity: 0;
    }
  }
  .cross {
    stroke: var(--muted);
    stroke-width: 1;
    stroke-dasharray: 2 2;
  }
  .hdot {
    stroke: #fff;
    stroke-width: 1.4;
  }
  .hdot.up {
    fill: var(--purp);
  }
  .hdot.down {
    fill: var(--teal);
  }
  .tip {
    position: absolute;
    top: 8px;
    width: 158px;
    padding: 7px 9px;
    border-radius: 10px;
    background: #1a1a1f;
    box-shadow:
      inset 0 0 0 1px #3f3f46,
      0 8px 20px rgba(0, 0, 0, 0.5);
    pointer-events: none;
  }
  .tt {
    font-size: 12px;
  }
  .tv {
    display: flex;
    gap: 10px;
    margin: 3px 0 2px;
    font: 600 11.5px/1.2 var(--font);
  }
  .tv .d {
    color: var(--teal);
  }
  .tv .u {
    color: var(--purp);
  }
  .kpi {
    flex: none;
    width: 118px;
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 20px;
    padding-left: 14px;
    border-left: 1px solid var(--line);
    margin: 14px 0;
  }
  .kl {
    display: flex;
    align-items: center;
    gap: 7px;
    font: 600 12px/1 var(--font);
  }
  .kl i {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: currentColor;
  }
  .kl.down {
    color: var(--teal);
  }
  .kl.up {
    color: var(--purp);
  }
  .kl.tot {
    color: var(--txt2);
  }
  .kv {
    margin-top: 6px;
    font: 700 18px/1 var(--font-display);
    color: var(--txt);
  }
  .foot {
    display: flex;
    justify-content: space-between;
    margin-top: 12px;
    padding: 0 10px;
    font: 600 12px/1 var(--font);
    color: var(--txt2);
  }
  .foot b {
    font-weight: 600;
    color: var(--muted);
    margin-right: 8px;
  }
  .wm {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 9px;
    text-align: center;
  }
</style>
