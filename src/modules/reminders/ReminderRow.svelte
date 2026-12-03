<script lang="ts">
  // One reminder: round "done" check, title, due + repeat; edit / delete when full.
  import { store, t } from '../../lib/state.svelte';
  import { fmtDue } from '../../lib/i18n';
  import type { Reminder } from '../../lib/types';
  import Icon from '../../ui/Icon.svelte';

  interface Props {
    r: Reminder;
    full?: boolean;
  }

  let { r, full = false }: Props = $props();

  const due = $derived(r.snoozedUntil ?? r.dueAt);
  const overdue = $derived(due <= store.now);
  const soon = $derived(!overdue && due - store.now < 15 * 60_000);
  // A repeating reminder comes back with a new due time: the row resets itself.
  let doneFor = $state<number | null>(null);
  const done = $derived(doneFor === r.dueAt);

  function complete() {
    doneFor = r.dueAt;
    const target = r;
    setTimeout(() => store.completeReminder(target), 260);
  }
</script>

<div class="rr" class:full class:done>
  <button type="button" class="chk" class:overdue title={t('rem.done')} aria-label={t('rem.done')} onclick={complete}>
    <Icon name="check" size={12} stroke={3} />
  </button>
  <div class="main">
    <div class="ttl ellipsis">{r.title}</div>
    <div class="meta">
      <span class="due num" class:overdue class:soon>{fmtDue(store.lang, due, store.now)}</span>
      {#if r.snoozedUntil}<span class="badge"><Icon name="snooze" size={10} stroke={2.4} /></span>{/if}
      {#if r.repeat !== 'none'}
        <span class="badge"><Icon name="repeat" size={10} stroke={2.4} />{t(`rep.${r.repeat}`)}</span>
      {/if}
    </div>
  </div>
  {#if full}
    <div class="acts">
      <button type="button" class="ab" title={t('rem.edit')} aria-label={t('rem.edit')} onclick={() => store.openQuickAdd(r)}>
        <Icon name="edit" size={13} />
      </button>
      <button
        type="button"
        class="ab del"
        title={t('rem.delete')}
        aria-label={t('rem.delete')}
        onclick={() => store.askDeleteReminder(r)}
      >
        <Icon name="trash" size={13} />
      </button>
    </div>
  {/if}
</div>

<style>
  .rr {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 36px;
    padding: 0 8px 0 6px;
    border-radius: 12px;
    transition:
      background 0.16s,
      opacity 0.25s,
      transform 0.25s;
  }
  .rr:hover {
    background: #121215;
  }
  .rr.full {
    height: 44px;
  }
  .rr.done {
    opacity: 0.35;
    transform: translateX(6px);
  }
  .chk {
    display: grid;
    place-items: center;
    flex: none;
    width: 20px;
    height: 20px;
    border-radius: 50%;
    color: transparent;
    box-shadow: inset 0 0 0 1.6px #3f3f46;
    transition:
      background 0.16s,
      color 0.16s,
      box-shadow 0.16s;
  }
  .chk.overdue {
    box-shadow: inset 0 0 0 1.6px var(--yel);
  }
  .chk:hover,
  .done .chk {
    background: var(--green-hi);
    color: #fff;
    box-shadow: none;
  }
  .main {
    flex: 1;
    min-width: 0;
  }
  .ttl {
    font: 600 12.5px/1.2 var(--font);
    color: var(--txt);
  }
  .done .ttl {
    text-decoration: line-through;
  }
  .meta {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 2px;
  }
  .due {
    font: 400 11.5px/1.2 var(--font);
    color: var(--muted);
  }
  .due.soon {
    color: var(--teal);
  }
  .due.overdue {
    color: var(--yel);
  }
  .badge {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    padding: 1px 5px;
    border-radius: 6px;
    background: #18181c;
    font: 600 10px/1.4 var(--font);
    color: var(--txt2);
  }
  .acts {
    display: flex;
    gap: 2px;
    opacity: 0;
    transition: opacity 0.16s;
  }
  .rr:hover .acts,
  .acts:focus-within {
    opacity: 1;
  }
  .ab {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border-radius: 8px;
    color: var(--txt2);
  }
  .ab:hover {
    background: var(--btn-hi);
    color: var(--txt);
  }
  .ab.del:hover {
    background: #2a1416;
    color: var(--red-soft);
  }
</style>
