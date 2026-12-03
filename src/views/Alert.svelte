<script lang="ts">
  // Pop-up for an activity: speed alert (slim, V.3), reminder due, calendar
  // event soon / now, Google re-auth notice. Actions talk to the backend.
  import { store, t } from '../lib/state.svelte';
  import { fmtClock } from '../lib/format';
  import { fmtDuration } from '../lib/i18n';
  import Icon from '../ui/Icon.svelte';

  const a = $derived(store.alertAct);
  const speed = $derived(a && a.source === 'speed' ? store.speedAlertText(a) : null);

  const sub = $derived.by(() => {
    if (!a) return '';
    const now = store.now;
    if (a.source === 'reminder') {
      const due = a.startsAt ?? now;
      const rep = a.data?.repeat && a.data.repeat !== 'none' ? ` · ${t(`rep.${a.data.repeat}` as 'rep.daily')}` : '';
      return `${t('rem.dueAt', { t: fmtClock(due) })}${rep}`;
    }
    if (a.source === 'calendar') {
      const start = a.startsAt ?? now;
      const when =
        start > now + 30_000
          ? t('cal.startsIn', { d: fmtDuration(store.lang, start - now) })
          : `${t('cal.now')} · ${fmtClock(start)}–${fmtClock(a.endsAt ?? start)}`;
      return a.subtitle ? `${when} · ${a.subtitle}` : when;
    }
    if (a.source === 'system' && a.kind === 'reauth') return t('reauth.sub');
    return a.subtitle ?? '';
  });
</script>

{#if a && speed}
  <div class="slim">
    <span class="disc" style:--halo="#3b2e08" style:--core="var(--yel)" style:--glyph="#1c1400">
      <Icon name="bolt" size={15} />
    </span>
    <div class="txt">
      <div class="t-body-b ellipsis">{speed.title}</div>
      <div class="t-small ellipsis">{speed.sub}</div>
    </div>
    <span class="val num" class:up={speed.dir === 'up'}>{speed.dir === 'down' ? '↓' : '↑'} {speed.value}</span>
  </div>
{:else if a}
  <div class="rich {a.source}">
    <div class="top">
      {#if a.source === 'reminder'}
        <span class="disc ring" style:--halo="#3b2e08" style:--core="var(--yel)" style:--glyph="#1c1400">
          <Icon name="bell" size={17} stroke={2.2} />
        </span>
      {:else if a.source === 'calendar'}
        <span class="disc" style:--halo="#0c2533" style:--core="var(--blue)">
          <Icon name="calendar" size={16} stroke={2.2} />
        </span>
      {:else}
        <span class="disc" style:--halo="#1f2937" style:--core="#334155">
          <Icon name="google" size={16} stroke={2.4} />
        </span>
      {/if}
      <div class="txt">
        <div class="kicker">
          {#if a.source === 'reminder'}{t('rem.due')}{:else if a.source === 'calendar'}{t('tab.calendar')}{:else}Google{/if}
        </div>
        <div class="t-title ellipsis">{a.source === 'system' ? t('reauth.title') : a.title}</div>
        <div class="t-small ellipsis">{sub}</div>
      </div>
    </div>
    <div class="row">
      {#if a.source === 'reminder'}
        <button type="button" class="btn big" onclick={() => store.act(a, 'snooze')}>
          <Icon name="snooze" size={14} />{t('rem.snooze', { n: store.settings.snoozeMinutes })}
        </button>
        <button type="button" class="btn big ok" onclick={() => store.act(a, 'done')}>
          <Icon name="check" size={14} stroke={2.6} />{t('rem.done')}
        </button>
      {:else if a.source === 'calendar'}
        <button type="button" class="btn big" onclick={() => store.act(a, 'dismiss')}>{t('cal.dismiss')}</button>
        {#if a.actions.includes('open')}
          <button type="button" class="btn big primary" onclick={() => store.act(a, 'open')}>
            <Icon name="link" size={13} />{t('cal.open')}
          </button>
        {/if}
      {:else}
        <button type="button" class="btn big" onclick={() => store.act(a, 'dismiss')}>{t('reauth.later')}</button>
        <button type="button" class="btn big primary" onclick={() => store.act(a, 'settings')}>
          {t('reauth.settings')}
        </button>
      {/if}
    </div>
  </div>
{/if}

<style>
  .slim {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0 20px 0 13px;
  }
  .txt {
    flex: 1;
    min-width: 0;
  }
  .val {
    flex: none;
    font: 600 13px/1 var(--font);
    color: var(--teal);
  }
  .val.up {
    color: var(--purp);
  }
  .rich {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    padding: 16px 18px 16px 16px;
  }
  .top {
    display: flex;
    align-items: center;
    gap: 13px;
  }
  .kicker {
    font: 700 10px/1 var(--font);
    letter-spacing: 0.09em;
    text-transform: uppercase;
    color: var(--yel);
    margin-bottom: 4px;
  }
  .calendar .kicker {
    color: var(--blue-rim);
  }
  .system .kicker {
    color: var(--txt2);
  }
  .disc.ring {
    animation: ring 1.4s ease-out infinite;
  }
  .row {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: auto;
  }
</style>
