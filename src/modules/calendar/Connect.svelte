<script lang="ts">
  // Shown while Google isn't connected yet.
  import { store, t } from '../../lib/state.svelte';
  import { googleErrorText } from '../../lib/i18n';
  import Icon from '../../ui/Icon.svelte';
</script>

<div class="empty">
  <div class="t-body-b head"><Icon name="google" size={14} stroke={2.4} />{t('cal.notConnected')}</div>
  <div class="t-small">
    {store.google.error ? googleErrorText(store.lang, store.google.error) : t('cal.connectHint')}
  </div>
  <button type="button" class="btn" onclick={() => store.enterSettings()}>
    <Icon name="gear" size={13} />{t('cal.openSettings')}
  </button>
</div>

<style>
  .head {
    display: inline-flex;
    align-items: center;
    gap: 7px;
  }
  .btn {
    margin-top: 6px;
  }
</style>
