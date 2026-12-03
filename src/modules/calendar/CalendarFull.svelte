<script lang="ts">
  // Agenda: the next 7 days grouped per day, then tasks due.
  import { store, t } from '../../lib/state.svelte';
  import { dayDiff, fmtClock } from '../../lib/format';
  import { fmtDayLabel } from '../../lib/i18n';
  import type { CalEvent } from '../../lib/types';
  import IconButton from '../../ui/IconButton.svelte';
  import Connect from './Connect.svelte';
  import EventRow from './EventRow.svelte';
  import TaskRow from './TaskRow.svelte';

  const upcoming = $derived(
    store.settings.calendarEnabled
      ? store.gdata.events.filter((e) => e.end > store.now).sort((a, b) => a.start - b.start)
      : [],
  );
  // Ongoing events count for today; everything else by its start day.
  const days = $derived.by(() => {
    const groups: { key: number; label: string; events: CalEvent[] }[] = [];
    for (const e of upcoming) {
      const at = Math.max(e.start, store.now);
      const key = dayDiff(at, store.now);
      let g = groups.find((x) => x.key === key);
      if (!g) {
        g = { key, label: fmtDayLabel(store.lang, at, store.now), events: [] };
        groups.push(g);
      }
      g.events.push(e);
    }
    return groups;
  });
  const tasks = $derived(store.settings.tasksEnabled ? store.gdata.tasks : []);
</script>

<div class="page">
  <header class="fh">
    <IconButton icon="back" title={t('btn.back')} size={26} onclick={() => store.setView('expanded')} />
    <div class="fh-title">
      <div class="t-title">{t('cal.title')}</div>
      <div class="t-small sub ellipsis">
        {store.google.email ?? 'Google'} · {store.google.lastSync
          ? t('cal.synced', { t: fmtClock(store.google.lastSync) })
          : t('cal.never')}
      </div>
    </div>
    <IconButton
      icon="sync"
      title={t('cal.sync')}
      size={28}
      spin={store.syncing}
      disabled={!store.google.connected}
      onclick={() => store.syncGoogle()}
    />
  </header>

  <div class="card box">
    {#if !store.google.connected}
      <Connect />
    {:else}
      <div class="scroll list">
        {#if store.settings.calendarEnabled}
          {#each days as d (d.key)}
            <div class="sec tag">{d.label}</div>
            {#each d.events as ev (ev.id)}
              <EventRow {ev} />
            {/each}
          {:else}
            <div class="sec tag">{t('cal.today')}</div>
            <div class="none t-small">{t('cal.noEvents')}</div>
          {/each}
        {/if}
        {#if store.settings.tasksEnabled}
          <div class="sec tag">{t('cal.tasks')}</div>
          {#each tasks as task (task.id)}
            <TaskRow {task} />
          {:else}
            <div class="none t-small">{t('cal.noTasks')}</div>
          {/each}
        {/if}
      </div>
    {/if}
  </div>
  <div class="wm">{t('wm')}</div>
</div>

<style>
  .page {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    padding: 10px 16px 0;
  }
  .sub {
    font-size: 11.5px;
    color: var(--muted);
  }
  .box {
    height: 300px;
    margin-top: 10px;
    padding: 6px;
    border-radius: 20px;
  }
  .list {
    height: 100%;
    padding-right: 2px;
  }
  .sec {
    padding: 10px 8px 6px 14px;
  }
  .sec:first-child {
    padding-top: 6px;
  }
  .none {
    padding: 4px 14px 6px;
    color: var(--dim);
  }
  .wm {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 9px;
    text-align: center;
  }
</style>
