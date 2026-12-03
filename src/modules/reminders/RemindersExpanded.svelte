<script lang="ts">
  // Next three reminders.
  import { flip } from 'svelte/animate';
  import { fade } from 'svelte/transition';
  import { store, t } from '../../lib/state.svelte';
  import Icon from '../../ui/Icon.svelte';
  import ReminderRow from './ReminderRow.svelte';

  const next = $derived(store.reminders.slice(0, 3));
</script>

{#if next.length}
  <div class="list">
    {#each next as r (r.id)}
      <div animate:flip={{ duration: 260 }} in:fade={{ duration: 180 }}>
        <ReminderRow {r} />
      </div>
    {/each}
  </div>
{:else}
  <div class="empty">
    <span class="empty-ic"><Icon name="bell" size={17} /></span>
    <div class="t-body-b">{t('rem.empty')}</div>
    <div class="t-small">{t('rem.emptyHint')}</div>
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
