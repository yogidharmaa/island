<script lang="ts">
  // Next events (ongoing first), topped up with tasks due.
  import { store, t } from '../../lib/state.svelte';
  import Icon from '../../ui/Icon.svelte';
  import Connect from './Connect.svelte';
  import EventRow from './EventRow.svelte';
  import TaskRow from './TaskRow.svelte';

  const events = $derived(
    store.settings.calendarEnabled
      ? store.gdata.events.filter((e) => e.end > store.now).sort((a, b) => a.start - b.start)
      : [],
  );
  const tasks = $derived(store.settings.tasksEnabled ? store.gdata.tasks : []);
  const shownEvents = $derived(events.slice(0, 3));
  const shownTasks = $derived(tasks.slice(0, Math.max(0, 3 - shownEvents.length)));
</script>

{#if !store.google.connected}
  <Connect />
{:else if shownEvents.length || shownTasks.length}
  <div class="list">
    {#each shownEvents as ev (ev.id)}
      <EventRow {ev} showDay />
    {/each}
    {#each shownTasks as task (task.id)}
      <TaskRow {task} />
    {/each}
  </div>
{:else}
  <div class="empty">
    <span class="empty-ic"><Icon name="calendar" size={17} /></span>
    <div class="t-body-b">{t('cal.noEvents')}</div>
    <div class="t-small">{t('cal.noTasks')}</div>
  </div>
{/if}

<style>
  .list {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding-top: 2px;
  }
</style>
