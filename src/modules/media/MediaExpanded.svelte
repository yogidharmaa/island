<script lang="ts">
  // Now playing (any app that talks to Windows media controls: Spotify,
  // browsers, …): artwork, title, progress and transport buttons.
  import { store, t } from '../../lib/state.svelte';
  import { fmtMinSec } from '../../lib/format';
  import type { MediaData } from '../../lib/types';
  import Icon from '../../ui/Icon.svelte';

  const a = $derived(store.media);
  const d = $derived<MediaData | null>(a?.data ?? null);

  const pos = $derived.by(() => {
    if (!d || !d.durationMs) return 0;
    const live = d.playing ? store.now - d.positionAt : 0;
    return Math.min(d.durationMs, Math.max(0, d.positionMs + live));
  });
  const pct = $derived(d && d.durationMs ? (pos / d.durationMs) * 100 : 0);
</script>

{#if a && d}
  <div class="media">
    <div class="art" class:playing={d.playing}>
      {#if a.artwork}
        <img src={a.artwork} alt="" draggable="false" />
      {:else}
        <Icon name="music" size={30} stroke={1.8} />
      {/if}
    </div>
    <div class="info">
      <div class="ttl ellipsis">{a.title}</div>
      <div class="sub ellipsis">{a.subtitle ?? ''}{a.subtitle && d.app ? ' · ' : ''}<span class="app">{d.app}</span></div>
      {#if d.durationMs > 0}
        <div class="prog"><i style:width="{pct}%"></i></div>
        <div class="times num"><span>{fmtMinSec(pos)}</span><span>-{fmtMinSec(d.durationMs - pos)}</span></div>
      {:else}
        <div class="spacer"></div>
      {/if}
      <div class="ctl">
        <button type="button" class="mb" title={t('media.prev')} aria-label={t('media.prev')} onclick={() => store.mediaControl('prev')}>
          <Icon name="prev" size={15} />
        </button>
        <button
          type="button"
          class="mb play"
          title={t('media.toggle')}
          aria-label={t('media.toggle')}
          onclick={() => store.mediaControl('toggle')}
        >
          <Icon name={d.playing ? 'pause' : 'play'} size={16} />
        </button>
        <button type="button" class="mb" title={t('media.next')} aria-label={t('media.next')} onclick={() => store.mediaControl('next')}>
          <Icon name="next" size={15} />
        </button>
      </div>
    </div>
  </div>
{:else}
  <div class="empty">
    <span class="empty-ic"><Icon name="music" size={17} /></span>
    <div class="t-body-b">{store.settings.mediaEnabled ? t('media.nothing') : t('media.disabled')}</div>
    <div class="t-small">{t('media.hint')}</div>
  </div>
{/if}

<style>
  .media {
    display: flex;
    gap: 14px;
    height: 100%;
    padding: 4px 4px 2px;
  }
  .art {
    display: grid;
    place-items: center;
    flex: none;
    width: 104px;
    height: 104px;
    border-radius: 16px;
    overflow: hidden;
    background: linear-gradient(135deg, #0f2a27, #221632);
    color: var(--txt2);
    box-shadow: inset 0 0 0 1px var(--line);
    transform: scale(0.94);
    transition: transform 0.45s cubic-bezier(0.3, 0.7, 0.3, 1.2);
  }
  .art.playing {
    transform: scale(1);
  }
  .art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .info {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
    padding-top: 4px;
  }
  .ttl {
    font: 700 15px/1.2 var(--font-display);
    color: var(--txt);
  }
  .sub {
    margin-top: 2px;
    font: 400 12px/1.3 var(--font);
    color: var(--txt2);
  }
  .app {
    color: var(--dim);
  }
  .prog {
    height: 4px;
    margin-top: 12px;
    border-radius: 2px;
    background: #232328;
    overflow: hidden;
  }
  .prog i {
    display: block;
    height: 100%;
    border-radius: 2px;
    background: var(--txt);
    transition: width 1s linear;
  }
  .times {
    display: flex;
    justify-content: space-between;
    margin-top: 4px;
    font: 600 10px/1 var(--font);
    color: var(--muted);
  }
  .spacer {
    flex: 1;
  }
  .ctl {
    display: flex;
    justify-content: center;
    gap: 14px;
    margin-top: auto;
  }
  .mb {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 50%;
    color: var(--txt);
    transition:
      background 0.16s,
      transform 0.16s cubic-bezier(0.3, 0.7, 0.4, 1.4);
  }
  .mb:hover {
    background: var(--btn-hi);
  }
  .mb:active {
    transform: scale(0.88);
  }
  .mb.play {
    background: var(--txt);
    color: #000;
  }
  .mb.play:hover {
    background: #fff;
  }
</style>
