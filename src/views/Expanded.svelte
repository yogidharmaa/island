<script lang="ts">
  // Expanded island: module tabs, the active module, a footer with its stats
  // and actions, and the global buttons (settings, ghost, quit) from V.3.
  import { fade } from 'svelte/transition';
  import { store, t } from '../lib/state.svelte';
  import { fmtClock, fmtTotal } from '../lib/format';
  import { fmtDue } from '../lib/i18n';
  import type { ModuleId } from '../lib/types';
  import type { IconName } from '../lib/icons';
  import Icon from '../ui/Icon.svelte';
  import IconButton from '../ui/IconButton.svelte';
  import SpeedExpanded from '../modules/speed/SpeedExpanded.svelte';
  import RemindersExpanded from '../modules/reminders/RemindersExpanded.svelte';
  import CalendarExpanded from '../modules/calendar/CalendarExpanded.svelte';
  import MediaExpanded from '../modules/media/MediaExpanded.svelte';

  const ICON: Record<ModuleId, IconName> = {
    speed: 'bolt',
    reminders: 'bell',
    calendar: 'calendar',
    media: 'music',
  };

  const m = $derived(store.activeModule);
  const sessionTotal = $derived(store.tick.sessionRecv + store.tick.sessionSent);
  const todayTotal = $derived(store.tick.todayRecv + store.tick.todaySent);
  const nextReminder = $derived(store.reminders[0] ?? null);
</script>

<div class="exp">
  <header>
    <nav class="tabs">
      {#each store.modules as id (id)}
        <button
          type="button"
          class="tab"
          class:on={id === m}
          title={t(`tab.${id}`)}
          aria-label={t(`tab.${id}`)}
          onclick={() => (store.module = id)}
        >
          <Icon name={ICON[id]} size={13} stroke={2.1} />
          {#if id === m}<span class="lbl" in:fade={{ duration: 160 }}>{t(`tab.${id}`)}</span>{/if}
        </button>
      {/each}
    </nav>
    <span class="clock num">{fmtClock(store.now)}</span>
  </header>

  <section class="body">
    {#key m}
      <div class="mod" in:fade={{ duration: 180, delay: 60 }} out:fade={{ duration: 80 }}>
        {#if m === 'speed'}
          <SpeedExpanded />
        {:else if m === 'reminders'}
          <RemindersExpanded />
        {:else if m === 'calendar'}
          <CalendarExpanded />
        {:else}
          <MediaExpanded />
        {/if}
      </div>
    {/key}
  </section>

  <footer>
    <div class="info">
      {#if m === 'speed'}
        <div class="stat">
          <span class="tag">{t('speed.session')}</span>
          <span class="v num">{fmtTotal(sessionTotal)}</span>
        </div>
        <div class="stat">
          <span class="tag">{t('speed.today')}</span>
          <span class="v num dim">{fmtTotal(todayTotal)}</span>
        </div>
      {:else if m === 'reminders'}
        <div class="stat">
          <span class="tag">{t('rem.active', { n: store.reminders.length })}</span>
          <span class="v ellipsis dim">
            {nextReminder ? fmtDue(store.lang, nextReminder.snoozedUntil ?? nextReminder.dueAt, store.now) : '—'}
          </span>
        </div>
      {:else if m === 'calendar'}
        <div class="stat">
          <span class="tag">Google</span>
          <span class="v ellipsis dim">
            {store.google.lastSync ? t('cal.synced', { t: fmtClock(store.google.lastSync) }) : t('cal.never')}
          </span>
        </div>
      {:else}
        <div class="stat">
          <span class="tag">{t('tab.media')}</span>
          <span class="v ellipsis dim">{store.media?.data?.app ?? '—'}</span>
        </div>
      {/if}
    </div>

    <div class="btns">
      {#if m === 'speed'}
        <IconButton icon="chart" title={t('speed.report')} onclick={() => store.openFull('speed')} />
        <IconButton icon="reset" title={t('speed.reset')} onclick={() => store.askResetSession()} />
      {:else if m === 'reminders'}
        <IconButton icon="plus" title={t('btn.add')} onclick={() => store.openQuickAdd()} />
        <IconButton icon="list" title={t('btn.full')} onclick={() => store.openFull('reminders')} />
      {:else if m === 'calendar'}
        <IconButton
          icon="sync"
          title={t('cal.sync')}
          spin={store.syncing}
          disabled={!store.google.connected}
          onclick={() => store.syncGoogle()}
        />
        <IconButton icon="list" title={t('btn.full')} onclick={() => store.openFull('calendar')} />
      {/if}
      <span class="sep"></span>
      <IconButton icon="gear" title={t('btn.settings')} onclick={() => store.enterSettings()} />
      <IconButton icon="eye" title={t('btn.ghost')} active={store.ghost} onclick={() => store.toggleGhost()} />
      <IconButton icon="close" title={t('btn.close')} danger onclick={() => store.quit()} />
    </div>
  </footer>

  <div class="wm">{t('wm')}</div>
</div>

<style>
  .exp {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    padding: 12px 16px 0;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 26px;
  }
  .tabs {
    display: flex;
    gap: 4px;
  }
  .tab {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 26px;
    min-width: 30px;
    padding: 0 8px;
    border-radius: 13px;
    color: var(--muted);
    transition:
      background 0.2s,
      color 0.2s;
  }
  .tab:hover {
    color: var(--txt2);
    background: #121215;
  }
  .tab.on {
    padding: 0 11px 0 9px;
    color: var(--txt);
    background: #1c1c21;
    box-shadow: inset 0 0 0 1px #2a2a30;
  }
  .tab .lbl {
    font: 600 12px/1 var(--font);
    white-space: nowrap;
  }
  .clock {
    font: 600 12px/1 var(--font);
    color: var(--muted);
    padding-right: 4px;
  }
  .body {
    position: relative;
    height: 116px;
    margin-top: 8px;
  }
  .mod {
    position: absolute;
    inset: 0;
  }
  footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 34px;
    margin-top: 9px;
    padding: 0 2px 0 6px;
  }
  .info {
    display: flex;
    gap: 22px;
    min-width: 0;
    flex: 1;
  }
  .stat {
    display: flex;
    flex-direction: column;
    gap: 5px;
    min-width: 0;
  }
  .v {
    font: 600 13px/1 var(--font);
    color: var(--txt);
  }
  .v.dim {
    color: var(--txt2);
  }
  .btns {
    display: flex;
    align-items: center;
    gap: 6px;
    flex: none;
  }
  .sep {
    width: 1px;
    height: 18px;
    margin: 0 2px;
    background: var(--line);
  }
  .wm {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 8px;
    text-align: center;
  }
</style>
