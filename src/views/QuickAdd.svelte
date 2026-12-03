<script lang="ts">
  // Quick-add / edit a reminder in plain language ("besok jam 9 rapat tim").
  // The parse is previewed live as chips before saving.
  import { onMount } from 'svelte';
  import { store, t } from '../lib/state.svelte';
  import { parseQuickAdd } from '../lib/quickadd';
  import { fmtClock } from '../lib/format';
  import { fmtDayLabel, fmtDue } from '../lib/i18n';
  import Icon from '../ui/Icon.svelte';

  let input: HTMLInputElement | undefined = $state();
  let busy = $state(false);

  const parsed = $derived(parseQuickAdd(store.qaText, new Date(store.now)));
  const empty = $derived(!store.qaText.trim());
  const soon = $derived(parsed.dueAt - store.now < 60 * 60_000);

  onMount(() => {
    const id = setTimeout(() => {
      input?.focus();
      if (store.editing) input?.select();
    }, 80);
    return () => clearTimeout(id);
  });

  async function submit() {
    if (busy || empty) return;
    busy = true;
    await store.submitQuickAdd(parseQuickAdd(store.qaText, new Date()));
    busy = false;
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === 'Enter') {
      e.preventDefault();
      void submit();
    }
  }
</script>

<div class="qa">
  <div class="line">
    <span class="disc" style:--halo="var(--yel-fill)" style:--core="#3a2f0b" style:--glyph="var(--yel)">
      <Icon name={store.editing ? 'edit' : 'bell'} size={15} stroke={2.2} />
    </span>
    <input
      bind:this={input}
      bind:value={store.qaText}
      class="inp"
      type="text"
      spellcheck="false"
      autocomplete="off"
      placeholder={t('qa.placeholder')}
      onkeydown={onKey}
    />
  </div>

  <div class="chips" class:off={empty}>
    <span class="ptitle ellipsis">{parsed.title || t('qa.untitled')}</span>
    {#if parsed.fallback}
      <span class="chip warn"><Icon name="snooze" size={11} stroke={2.4} />{t('qa.fallback')}</span>
    {:else}
      <span class="chip"><Icon name="calendar" size={11} stroke={2.4} />{fmtDayLabel(store.lang, parsed.dueAt, store.now)}</span>
      <span class="chip num" class:soon><Icon name="snooze" size={11} stroke={2.4} />{soon
          ? fmtDue(store.lang, parsed.dueAt, store.now)
          : fmtClock(parsed.dueAt)}</span>
    {/if}
    {#if parsed.repeat !== 'none'}
      <span class="chip rep"><Icon name="repeat" size={11} stroke={2.4} />{t(`rep.${parsed.repeat}`)}</span>
    {/if}
  </div>

  <div class="foot">
    <span class="hint"><b>{store.editing ? t('qa.editTitle') : t('qa.title')}</b> · {t('qa.hint')}</span>
    <span class="btns">
      <button type="button" class="btn" onclick={() => store.closeQuickAdd()}>{t('qa.cancel')}</button>
      <button type="button" class="btn primary" disabled={empty || busy} onclick={submit}>
        <Icon name="check" size={13} stroke={2.6} />{t('qa.save')}
      </button>
    </span>
  </div>
</div>

<style>
  .qa {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    padding: 13px 16px 14px 13px;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .line .disc {
    width: 34px;
    height: 34px;
  }
  .inp {
    flex: 1;
    min-width: 0;
    height: 34px;
    padding: 0 12px;
    border: none;
    border-radius: 12px;
    background: #111114;
    box-shadow: inset 0 0 0 1px #26262c;
    font: 500 14px/1 var(--font);
    color: var(--txt);
    outline: none;
    transition: box-shadow 0.16s;
  }
  .inp:focus {
    box-shadow: inset 0 0 0 1px var(--blue-rim);
  }
  .inp::placeholder {
    color: var(--dim);
  }
  .chips {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 24px;
    margin: 9px 0 0 44px;
    transition: opacity 0.2s;
  }
  .chips.off {
    opacity: 0.35;
  }
  .ptitle {
    font: 600 12px/1 var(--font);
    color: var(--txt);
    max-width: 150px;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    flex: none;
    height: 20px;
    padding: 0 7px;
    border-radius: 10px;
    background: #18181c;
    box-shadow: inset 0 0 0 1px #26262c;
    font: 600 11px/1 var(--font);
    color: var(--txt2);
  }
  .chip.soon {
    color: var(--teal);
  }
  .chip.rep {
    color: var(--purp);
  }
  .chip.warn {
    color: var(--yel);
  }
  .foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-top: auto;
    padding-left: 4px;
  }
  .hint {
    font: 400 11px/1 var(--font);
    color: var(--dim);
    white-space: nowrap;
  }
  .hint b {
    font-weight: 600;
    color: var(--muted);
  }
  .btns {
    display: flex;
    gap: 8px;
  }
</style>
