<script lang="ts">
  // The island itself: one black shape whose width / height / radius follow
  // springs, with each view's content cross-fading inside it. Everything
  // around it in the transparent window is click-through (see lib/hit.ts).
  import { untrack } from 'svelte';
  import { Spring } from 'svelte/motion';
  import { store } from '../lib/state.svelte';
  import { api } from '../lib/ipc';
  import { BUBBLE_GAP, SPRING_H, SPRING_R, SPRING_W, TOP_PAD } from '../lib/sizes';
  import { bubblePop, contentIn, contentOut } from '../lib/transitions';
  import { requestHitUpdate, setHitSource } from '../lib/hit';
  import Compact from './Compact.svelte';
  import Bubble from './Bubble.svelte';
  import Splash from '../views/Splash.svelte';
  import Expanded from '../views/Expanded.svelte';
  import Full from '../views/Full.svelte';
  import Settings from '../views/Settings.svelte';
  import QuickAdd from '../views/QuickAdd.svelte';
  import Toast from '../views/Toast.svelte';
  import Confirm from '../views/Confirm.svelte';
  import Alert from '../views/Alert.svelte';

  const w = new Spring(untrack(() => store.size.w), SPRING_W);
  const h = new Spring(untrack(() => store.size.h), SPRING_H);
  const r = new Spring(untrack(() => store.size.r), SPRING_R);

  $effect(() => {
    const s = store.size;
    untrack(() => {
      w.target = s.w;
      h.target = s.h;
      r.target = s.r;
    });
  });

  // V.3 `_bounce`: a little extra stretch when a peek gets pinned.
  $effect(() => {
    if (!store.bounceSeq) return;
    const s = untrack(() => store.size);
    untrack(() => {
      w.target = s.w + 8;
      h.target = s.h + 12;
    });
    const id = setTimeout(() => {
      const now = untrack(() => store.size);
      w.target = now.w;
      h.target = now.h;
    }, 110);
    return () => clearTimeout(id);
  });

  let islandEl: HTMLDivElement | undefined = $state();
  let bubbleEl: HTMLDivElement | undefined = $state();

  $effect(() => {
    const isl = islandEl;
    const bub = bubbleEl;
    setHitSource(() => [isl, bub]);
  });

  $effect(() => {
    // Position changes (anchor, bubble following the width) aren't resizes.
    void store.anchor;
    void w.current;
    requestHitUpdate();
  });

  const bottom = $derived(store.anchor === 'bottom');
  const showBubble = $derived(store.view === 'compact' && !!store.bubble);
  const pulse = $derived(store.pulsing && (store.view === 'compact' || store.view === 'expanded'));
  const ringing = $derived(store.view === 'alert' && store.alertAct?.source === 'reminder');

  // ---------------------------------------------------------- pointer
  // Click = tap (expand / pin / collapse); press + move = drag the window
  // (only when not docked, like V.3). Buttons and fields handle themselves.
  let press: { x: number; y: number; moved: boolean } | null = null;

  const interactive = (t: EventTarget | null) =>
    t instanceof Element && !!t.closest('button, input, textarea, select, a, [data-nodrag]');

  function onDown(e: PointerEvent) {
    if (e.button !== 0 || interactive(e.target)) {
      press = null;
      return;
    }
    press = { x: e.screenX, y: e.screenY, moved: false };
  }

  function onMove(e: PointerEvent) {
    if (!press || press.moved || !(e.buttons & 1)) return;
    if (Math.hypot(e.screenX - press.x, e.screenY - press.y) < 5) return;
    press.moved = true;
    if (!store.settings.dockTop) api.islandStartDrag().catch(() => {});
  }

  function onUp(e: PointerEvent) {
    const p = press;
    press = null;
    if (!p || p.moved || e.button !== 0 || interactive(e.target)) return;
    store.tapIsland();
  }

  function onContext(e: MouseEvent) {
    e.preventDefault();
    if (!interactive(e.target)) store.back();
  }
</script>

<div class="stage" class:bottom style:--pad="{TOP_PAD}px">
  <div
    bind:this={islandEl}
    class="island"
    class:pulse
    class:ringing
    class:ghost={store.ghost}
    style:width="{w.current}px"
    style:height="{h.current}px"
    style:border-radius="{Math.max(0, r.current)}px"
    style:margin-left="{-w.current / 2}px"
    onpointerdown={onDown}
    onpointermove={onMove}
    onpointerup={onUp}
    oncontextmenu={onContext}
    role="presentation"
  >
    {#key store.contentKey}
      <div
        class="content"
        style:width="{store.size.w}px"
        style:height="{store.size.h}px"
        style:margin-left="{-store.size.w / 2}px"
        in:contentIn
        out:contentOut
      >
        {#if store.view === 'splash'}
          <Splash />
        {:else if store.view === 'compact'}
          <Compact />
        {:else if store.view === 'expanded'}
          <Expanded />
        {:else if store.view === 'full'}
          <Full />
        {:else if store.view === 'settings'}
          <Settings />
        {:else if store.view === 'quickadd'}
          <QuickAdd />
        {:else if store.view === 'toast'}
          <Toast />
        {:else if store.view === 'confirm'}
          <Confirm />
        {:else if store.view === 'alert'}
          <Alert />
        {/if}
      </div>
    {/key}
  </div>

  {#if showBubble && store.bubble}
    <div
      bind:this={bubbleEl}
      class="bubble"
      style:left="calc(50% + {w.current / 2 + BUBBLE_GAP}px)"
      transition:bubblePop
    >
      <Bubble activity={store.bubble} />
    </div>
  {/if}
</div>

<style>
  .stage {
    position: fixed;
    inset: 0;
    pointer-events: none;
  }
  .island,
  .bubble {
    position: absolute;
    top: var(--pad);
    pointer-events: auto;
  }
  .stage.bottom .island,
  .stage.bottom .bubble {
    top: auto;
    bottom: var(--pad);
  }
  .island {
    left: 50%;
    overflow: hidden;
    background: var(--isl);
    box-shadow:
      0 0 0 1px var(--isl-edge),
      0 10px 28px rgba(0, 0, 0, 0.42);
    contain: layout paint;
    will-change: width, height, border-radius;
    cursor: default;
  }
  .island.pulse {
    animation: rim-yel 1.2s ease-in-out infinite;
  }
  .island.ringing {
    animation: rim-ring 1.4s ease-out infinite;
  }
  .island.ghost {
    box-shadow:
      0 0 0 1px #164e63,
      0 10px 28px rgba(0, 0, 0, 0.42);
  }
  .content {
    position: absolute;
    left: 50%;
    top: 0;
  }
  .stage.bottom .content {
    top: auto;
    bottom: 0;
  }
  @keyframes rim-yel {
    50% {
      box-shadow:
        0 0 0 1px var(--yel),
        0 0 22px rgba(250, 204, 21, 0.28),
        0 10px 28px rgba(0, 0, 0, 0.42);
    }
  }
  @keyframes rim-ring {
    0% {
      box-shadow:
        0 0 0 1px var(--yel),
        0 0 0 0 rgba(250, 204, 21, 0.5),
        0 10px 28px rgba(0, 0, 0, 0.42);
    }
    100% {
      box-shadow:
        0 0 0 1px var(--isl-edge),
        0 0 0 10px rgba(250, 204, 21, 0),
        0 10px 28px rgba(0, 0, 0, 0.42);
    }
  }
</style>
