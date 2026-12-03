<script lang="ts">
  // Calendar event: time column with status bar, title, when / where.
  import { store, t } from '../../lib/state.svelte';
  import { fmtClock } from '../../lib/format';
  import { fmtDayLabel, fmtDuration } from '../../lib/i18n';
  import type { CalEvent } from '../../lib/types';
  import Icon from '../../ui/Icon.svelte';

  interface Props {
    ev: CalEvent;
    showDay?: boolean;
  }

  let { ev, showDay = false }: Props = $props();

  const now = $derived(store.now);
  const live = $derived(!ev.allDay && ev.start <= now && ev.end > now);
  const soon = $derived(!ev.allDay && !live && ev.start - now <= store.settings.calendarLeadMinutes * 60_000);

  const when = $derived.by(() => {
    if (ev.allDay) return showDay ? fmtDayLabel(store.lang, ev.start, now) : t('cal.allDay');
    if (live) return `${t('cal.now')} · ${fmtClock(ev.start)}–${fmtClock(ev.end)}`;
    if (ev.start - now < 3 * 3600_000) return t('cal.startsIn', { d: fmtDuration(store.lang, ev.start - now) });
    const span = `${fmtClock(ev.start)}–${fmtClock(ev.end)}`;
    return showDay ? `${fmtDayLabel(store.lang, ev.start, now)} · ${span}` : span;
  });

  function open() {
    if (ev.link) store.openUrl(ev.link);
  }
</script>

<button type="button" class="ev" class:live class:soon disabled={!ev.link} onclick={open}>
  <span class="time num">{ev.allDay ? '•' : fmtClock(ev.start)}</span>
  <span class="bar"></span>
  <span class="main">
    <span class="ttl ellipsis">{ev.title}</span>
    <span class="meta ellipsis">
      {when}{#if ev.location}<span class="loc"><Icon name="pin" size={10} stroke={2.4} />{ev.location}</span>{/if}
    </span>
  </span>
  {#if ev.link}<span class="go"><Icon name="link" size={12} /></span>{/if}
</button>

<style>
  .ev {
    display: flex;
    align-items: center;
    gap: 9px;
    width: 100%;
    height: 36px;
    padding: 0 8px 0 4px;
    border-radius: 12px;
    text-align: left;
    transition: background 0.16s;
  }
  .ev:hover:not(:disabled) {
    background: #121215;
  }
  .ev:disabled {
    cursor: default;
  }
  .time {
    flex: none;
    width: 38px;
    text-align: right;
    font: 600 12px/1 var(--font);
    color: var(--txt2);
  }
  .bar {
    flex: none;
    width: 3px;
    height: 24px;
    border-radius: 2px;
    background: #2a2a30;
  }
  .soon .bar {
    background: var(--blue-rim);
  }
  .live .bar {
    background: #4ade80;
  }
  .main {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
  }
  .ttl {
    font: 600 12.5px/1.2 var(--font);
    color: var(--txt);
  }
  .meta {
    display: block;
    margin-top: 2px;
    font: 400 11.5px/1.2 var(--font);
    color: var(--muted);
  }
  .soon .meta {
    color: var(--blue-rim);
  }
  .live .meta {
    color: #4ade80;
  }
  .loc {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    margin-left: 6px;
    color: var(--dim);
  }
  .go {
    flex: none;
    color: var(--dim);
    opacity: 0;
    transition: opacity 0.16s;
  }
  .ev:hover .go {
    opacity: 1;
  }
</style>
