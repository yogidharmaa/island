<script lang="ts">
  // Settings (V.3 flow: edit a copy, Discard / Save with saving → saved states,
  // confirm before leaving with unsaved changes).
  import { store, t } from '../lib/state.svelte';
  import { googleErrorText } from '../lib/i18n';
  import type { Lang, SpeedUnit } from '../lib/types';
  import Icon from '../ui/Icon.svelte';
  import IconButton from '../ui/IconButton.svelte';
  import Segmented from '../ui/Segmented.svelte';
  import Toggle from '../ui/Toggle.svelte';

  const UNITS: SpeedUnit[] = ['KB/s', 'MB/s', 'Kbps', 'Mbps'];
  const unitOpts = UNITS.map((u) => ({ value: u, label: u }));
  const langOpts: { value: Lang; label: string }[] = [
    { value: 'id', label: 'Indonesia' },
    { value: 'en', label: 'English' },
  ];
  const minuteOpts = $derived([5, 10, 15, 30].map((n) => ({ value: n, label: t('set.min', { n }) })));

  const credsDirty = $derived(
    store.form.googleClientId.trim() !== store.settings.googleClientId ||
      store.form.googleClientSecret.trim() !== store.settings.googleClientSecret,
  );
  const g = $derived(store.google);
  const gLine = $derived.by(() => {
    if (g.connected) return t('set.connectedAs', { email: g.email ?? 'Google' });
    if (g.connecting) return t('set.connecting');
    if (g.error) return googleErrorText(store.lang, g.error);
    return t('set.notConnected');
  });
</script>

<div class="set">
  <header class="fh">
    <IconButton icon="back" title={t('btn.back')} size={26} onclick={() => store.settingsBack()} />
    <div class="fh-title t-title">{t('set.title')}</div>
    {#if store.dirty}
      <button type="button" class="btn soft-danger" onclick={() => store.discardSettings()}>{t('set.discard')}</button>
    {:else}
      <span class="prefs">{t('set.prefs')}</span>
    {/if}
  </header>

  <div class="scroll body">
    <section class="card sec">
      <div class="tag head"><Icon name="globe" size={12} stroke={2.2} />{t('set.general')}</div>
      <div class="row">
        <span class="t-body">{t('set.language')}</span>
        <Segmented options={langOpts} bind:value={store.form.language} width={72} />
      </div>
      <div class="row">
        <span class="t-body">{t('set.hover')} <span class="hint">{t('set.hoverHint')}</span></span>
        <Toggle bind:checked={store.form.hoverExpand} label={t('set.hover')} />
      </div>
      <div class="row">
        <span class="t-body">{t('set.dock')} <span class="hint">{t('set.dockHint')}</span></span>
        <Toggle bind:checked={store.form.dockTop} label={t('set.dock')} />
      </div>
      <div class="row">
        <span class="t-body">{t('set.splash')}</span>
        <Toggle bind:checked={store.form.splashEnabled} label={t('set.splash')} />
      </div>
      <div class="row">
        <span class="t-body">{t('set.login')}</span>
        <Toggle bind:checked={store.form.launchAtLogin} label={t('set.login')} />
      </div>
    </section>

    <section class="card sec">
      <div class="tag head"><Icon name="bolt" size={12} />{t('set.speedAlerts')}</div>
      <div class="row">
        <span class="t-body">{t('set.pulse')}</span>
        <Toggle bind:checked={store.form.alertPulse} label={t('set.pulse')} />
      </div>
      <div class="row">
        <span class="t-body">{t('set.popup')}</span>
        <Toggle bind:checked={store.form.alertPopup} label={t('set.popup')} />
      </div>
      <div class="row">
        <span class="t-body-b down">{t('set.down')}</span>
        <span class="thr">
          <input class="field num val" type="number" min="0" step="0.5" bind:value={store.form.downWarnVal} />
          <Segmented options={unitOpts} bind:value={store.form.downWarnUnit} width={44} mono accent="var(--teal)" />
        </span>
      </div>
      <div class="row">
        <span class="t-body-b up">{t('set.up')}</span>
        <span class="thr">
          <input class="field num val" type="number" min="0" step="0.5" bind:value={store.form.upWarnVal} />
          <Segmented options={unitOpts} bind:value={store.form.upWarnUnit} width={44} mono accent="var(--purp)" />
        </span>
      </div>
    </section>

    <section class="card sec">
      <div class="tag head"><Icon name="bell" size={12} stroke={2.2} />{t('set.reminders')}</div>
      <div class="row">
        <span class="t-body">{t('set.winNotify')} <span class="hint">{t('set.winNotifyHint')}</span></span>
        <Toggle bind:checked={store.form.reminderWindowsNotify} label={t('set.winNotify')} />
      </div>
      <div class="row">
        <span class="t-body">{t('set.snooze')}</span>
        <Segmented options={minuteOpts} bind:value={store.form.snoozeMinutes} width={52} mono />
      </div>
    </section>

    <section class="card sec">
      <div class="tag head"><Icon name="calendar" size={12} stroke={2.2} />{t('set.google')}</div>
      <div class="gstat" class:ok={g.connected} class:err={!!g.error && !g.connected}>
        <span class="gdot"></span>
        <span class="t-small ellipsis gl">{gLine}</span>
        {#if g.connected}
          <button type="button" class="btn soft-danger" onclick={() => store.askDisconnectGoogle()}>
            {t('set.disconnect')}
          </button>
        {:else}
          <button
            type="button"
            class="btn primary"
            class:busy={g.connecting}
            disabled={g.connecting || !g.configured || credsDirty}
            title={!g.configured || credsDirty ? t('set.saveFirst') : ''}
            onclick={() => store.connectGoogle()}
          >
            <Icon name="google" size={13} stroke={2.4} />{t('set.connect')}
          </button>
        {/if}
      </div>
      <label class="fld">
        <span class="t-small">{t('set.clientId')}</span>
        <input class="field" type="text" spellcheck="false" autocomplete="off" bind:value={store.form.googleClientId} />
      </label>
      <label class="fld">
        <span class="t-small">{t('set.clientSecret')}</span>
        <input class="field" type="password" autocomplete="off" bind:value={store.form.googleClientSecret} />
      </label>
      <div class="note">
        <span class="t-small">{t('set.clientHint')}</span>
        <button
          type="button"
          class="link"
          onclick={() => store.openUrl('https://console.cloud.google.com/apis/credentials')}
        >
          {t('set.openConsole')}<Icon name="link" size={11} />
        </button>
      </div>
      <div class="row">
        <span class="t-body">{t('set.calendar')}</span>
        <Toggle bind:checked={store.form.calendarEnabled} label={t('set.calendar')} />
      </div>
      <div class="row">
        <span class="t-body">{t('set.tasks')}</span>
        <Toggle bind:checked={store.form.tasksEnabled} label={t('set.tasks')} />
      </div>
      <div class="row">
        <span class="t-body">{t('set.lead')}</span>
        <Segmented options={minuteOpts} bind:value={store.form.calendarLeadMinutes} width={52} mono />
      </div>
    </section>

    <section class="card sec">
      <div class="tag head"><Icon name="music" size={12} stroke={2.2} />{t('set.media')}</div>
      <div class="row">
        <span class="t-body">{t('set.mediaToggle')} <span class="hint">{t('set.mediaHint')}</span></span>
        <Toggle bind:checked={store.form.mediaEnabled} label={t('set.mediaToggle')} />
      </div>
    </section>

    <section class="card sec">
      <div class="tag head"><Icon name="data" size={12} stroke={2.2} />{t('set.data')}</div>
      <div class="row">
        <span class="t-small">{t('set.localNote')}</span>
        <button type="button" class="btn" onclick={() => store.importV3()}>
          <Icon name="export" size={13} />{t('set.import')}
        </button>
      </div>
    </section>
  </div>

  <footer>
    <span class="wm">{t('wm')}</span>
    {#if store.saveState === 'saving'}
      <button type="button" class="btn big busy" disabled>{t('set.saving')}</button>
    {:else if store.saveState === 'saved'}
      <button type="button" class="btn big ok">{t('set.saved')}</button>
    {:else}
      <button type="button" class="btn big primary" disabled={!store.dirty} onclick={() => store.saveSettings()}>
        {t('set.save')}
      </button>
    {/if}
  </footer>
</div>

<style>
  .set {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    padding: 10px 16px 0;
  }
  .prefs {
    font: 600 12px/1 var(--font);
    color: var(--muted);
    padding-right: 6px;
  }
  .body {
    height: 336px;
    margin-top: 8px;
    padding-right: 4px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .sec {
    flex: none;
    padding: 4px 14px 6px;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 7px;
    height: 32px;
    color: var(--txt2);
    border-bottom: 1px solid var(--line);
    margin-bottom: 4px;
  }
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-height: 34px;
  }
  .hint {
    font-size: 12px;
    color: var(--dim);
  }
  .down {
    color: var(--teal);
  }
  .up {
    color: var(--purp);
  }
  .thr {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .val {
    width: 58px;
    height: 24px;
    padding: 0 8px;
    text-align: right;
  }
  .val::-webkit-inner-spin-button {
    opacity: 0.4;
  }
  .gstat {
    display: flex;
    align-items: center;
    gap: 9px;
    min-height: 40px;
  }
  .gdot {
    flex: none;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--dim);
  }
  .gstat.ok .gdot {
    background: #4ade80;
    box-shadow: 0 0 8px rgba(74, 222, 128, 0.6);
  }
  .gstat.err .gdot {
    background: var(--red-soft);
  }
  .gl {
    flex: 1;
  }
  .gstat.ok .gl {
    color: var(--txt);
  }
  .gstat.err .gl {
    color: var(--red-soft);
  }
  .fld {
    display: grid;
    grid-template-columns: 92px 1fr;
    align-items: center;
    gap: 10px;
    margin: 4px 0;
  }
  .note {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    margin: 6px 0 2px;
  }
  .note .t-small {
    color: var(--dim);
    font-size: 11.5px;
  }
  .link {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    flex: none;
    font: 600 11.5px/1 var(--font);
    color: var(--blue-rim);
  }
  .link:hover {
    text-decoration: underline;
  }
  footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 44px;
    margin-top: 6px;
    padding: 0 2px 0 10px;
  }
  footer .btn {
    min-width: 128px;
  }
</style>
