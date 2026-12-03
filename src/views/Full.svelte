<script lang="ts">
  // Full-size page of the active module.
  import { store } from '../lib/state.svelte';
  import SpeedReport from '../modules/speed/SpeedReport.svelte';
  import RemindersFull from '../modules/reminders/RemindersFull.svelte';
  import CalendarFull from '../modules/calendar/CalendarFull.svelte';
</script>

{#if store.activeModule === 'reminders'}
  <RemindersFull />
{:else if store.activeModule === 'calendar'}
  <CalendarFull />
{:else}
  <SpeedReport />
{/if}
