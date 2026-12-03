<script lang="ts">
  // Split-island bubble (media now playing). Click opens the media module.
  import { store, t } from '../lib/state.svelte';
  import type { Activity } from '../lib/types';
  import Icon from '../ui/Icon.svelte';

  interface Props {
    activity: Activity;
  }

  let { activity }: Props = $props();

  const playing = $derived(!!activity.data?.playing);
</script>

<button
  type="button"
  class="bub"
  class:playing
  title="{activity.title}{activity.subtitle ? ` — ${activity.subtitle}` : ''}"
  aria-label={t('tab.media')}
  onclick={() => store.openExpanded('media')}
>
  {#if activity.artwork}
    <img src={activity.artwork} alt="" draggable="false" />
  {:else}
    <Icon name="music" size={15} />
  {/if}
  <span class="eq" aria-hidden="true"><i></i><i></i><i></i></span>
</button>

<style>
  .bub {
    position: relative;
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border-radius: 50%;
    background: #000;
    color: var(--teal);
    box-shadow:
      0 0 0 1px var(--isl-edge),
      0 10px 28px rgba(0, 0, 0, 0.42);
    overflow: hidden;
    transition: transform 0.2s cubic-bezier(0.3, 0.7, 0.4, 1.4);
  }
  .bub:hover {
    transform: scale(1.07);
  }
  img {
    width: 28px;
    height: 28px;
    border-radius: 50%;
    object-fit: cover;
  }
  .eq {
    position: absolute;
    right: 5px;
    bottom: 6px;
    display: flex;
    align-items: flex-end;
    gap: 1.5px;
    height: 8px;
    padding: 1.5px 2px;
    border-radius: 3px;
    background: rgba(0, 0, 0, 0.6);
    opacity: 0;
    transition: opacity 0.2s;
  }
  .playing .eq {
    opacity: 1;
  }
  .eq i {
    display: block;
    width: 1.6px;
    height: 100%;
    border-radius: 1px;
    background: var(--teal);
    transform-origin: bottom;
    transform: scaleY(0.35);
  }
  .playing .eq i {
    animation: eq 0.9s ease-in-out infinite;
  }
  .playing .eq i:nth-child(2) {
    animation-delay: -0.3s;
  }
  .playing .eq i:nth-child(3) {
    animation-delay: -0.6s;
  }
  @keyframes eq {
    0%,
    100% {
      transform: scaleY(0.35);
    }
    50% {
      transform: scaleY(1);
    }
  }
</style>
