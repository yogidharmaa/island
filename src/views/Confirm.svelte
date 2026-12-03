<script lang="ts">
  // Yes / no question inside the island (V.3 confirm).
  import { store } from '../lib/state.svelte';
  import Icon from '../ui/Icon.svelte';

  const c = $derived(store.confirmData);
</script>

{#if c}
  <div class="confirm">
    <span class="disc" style:--halo="#3b2e08" style:--core="#eab308">
      <Icon name="warn" size={17} stroke={2.6} />
    </span>
    <div class="t-title ttl">{c.title}</div>
    <div class="t-body msg">{c.msg}</div>
    <div class="row">
      <button type="button" class="btn big" onclick={() => store.confirmChoose('secondary')}>{c.secondary}</button>
      <button
        type="button"
        class="btn big"
        class:danger={c.danger}
        class:primary={!c.danger}
        onclick={() => store.confirmChoose('primary')}>{c.primary}</button
      >
    </div>
  </div>
{/if}

<style>
  .confirm {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 14px 20px 0;
  }
  .ttl {
    margin-top: 8px;
    font-size: 16px;
  }
  .msg {
    margin-top: 4px;
    max-width: 300px;
    text-align: center;
    color: var(--txt2);
    font-size: 12.5px;
    min-height: 32px;
  }
  .row {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
    width: 100%;
    margin-top: auto;
    margin-bottom: 18px;
  }
</style>
