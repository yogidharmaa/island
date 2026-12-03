<script lang="ts">
  // All active reminders with edit / delete, plus quick add.
  import { flip } from 'svelte/animate';
  import { fade } from 'svelte/transition';
  import { store, t } from '../../lib/state.svelte';
  import Icon from '../../ui/Icon.svelte';
  import IconButton from '../../ui/IconButton.svelte';
  import ReminderRow from './ReminderRow.svelte';
</script>

<div class="page">
  <header class="fh">
    <IconButton icon="back" title={t('btn.back')} size={26} onclick={() => store.setView('expanded')} />
    <div class="fh-title">
      <div class="t-title">{t('rem.all')}</div>
      <div class="t-small sub">{t('rem.active', { n: store.reminders.length })}</div>
    </div>
    <button type="button" class="btn primary" onclick={() => store.openQuickAdd()}>
      <Icon name="plus" size={13} stroke={2.4} />{t('qa.title')}
    </button>
  </header>

  <div class="card box">
    {#if store.reminders.length}
      <div class="scroll list">
        {#each store.reminders as r (r.id)}
          <div animate:flip={{ duration: 260 }} in:fade={{ duration: 180 }} out:fade={{ duration: 140 }}>
            <ReminderRow {r} full />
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
  </div>

  <div class="hint t-small">Ctrl+Alt+Space · {t('qa.placeholder')}</div>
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
    height: 276px;
    margin-top: 10px;
    padding: 6px;
    border-radius: 20px;
  }
  .list {
    height: 100%;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding-right: 2px;
  }
  .hint {
    margin-top: 12px;
    text-align: center;
    color: var(--dim);
    font-size: 11.5px;
  }
  .wm {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 9px;
    text-align: center;
  }
</style>
