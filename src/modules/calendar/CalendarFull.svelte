<script lang="ts">
  // Agenda: today / tomorrow events and tasks due.
  import { store, t } from '../../lib/state.svelte';
  import { dayDiff, fmtClock } from '../../lib/format';
  import IconButton from '../../ui/IconButton.svelte';
  import Connect from './Connect.svelte';
  import EventRow from './EventRow.svelte';
  import TaskRow from './TaskRow.svelte';

  const upcoming = $derived(
    store.settings.calendarEnabled
      ? store.gdata.events.filter((e) => e.end > store.now).sort((a, b) => a.start - b.start)
      : [],
  );
  const today = $derived(upcoming.filter((e) => dayDiff(Math.max(e.start, store.now), store.now) <= 0));
  const later = $derived(upcoming.filter((e) => dayDiff(Math.max(e.start, store.now), store.now) > 0));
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
          <div class="sec tag">{t('cal.today')}</div>
          {#each today as ev (ev.id)}
            <EventRow {ev} />
          {:else}
            <div class="none t-small">{t('cal.noEvents')}</div>
          {/each}
          {#if later.length}
            <div class="sec tag">{t('cal.tomorrow')}</div>
            {#each later as ev (ev.id)}
              <EventRow {ev} />
            {/each}
          {/if}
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
