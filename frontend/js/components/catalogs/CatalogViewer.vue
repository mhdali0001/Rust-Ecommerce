<script setup>
import { computed, nextTick, onBeforeUnmount, onMounted, ref, useTemplateRef } from 'vue';
import { router } from '@inertiajs/vue3';
import { useSite } from '../../composables/useSite';
import { track } from '../../lib/analytics';

const props = defineProps({
    content: { type: Object, required: true },
    /** From lib/catalogs.js */
    cards: { type: Array, required: true },
});

// ?katalog=oud-amber&sayfa=2 opens a catalog directly, so a page can be shared.
const CATALOG_PARAM = 'katalog';
const PAGE_PARAM = 'sayfa';
const SWIPE_DISTANCE = 50;

const { locale } = useSite();
const dialog = useTemplateRef('dialog');
const closeButton = useTemplateRef('closeButton');

const current = ref(null);
const page = ref(0);
const zoomed = ref(false);
const direction = ref(null);
let opener = null;

const rtl = computed(() => locale.value === 'ar');
const pages = computed(() => current.value?.files.pages ?? []);
const pageLabel = computed(() =>
    props.content.viewer.page.replace('{n}', String(page.value + 1)).replace('{total}', String(pages.value.length)),
);
const sizes = computed(() => (zoomed.value ? '1280px' : '(max-width: 760px) 100vw, min(1280px, 60vh)'));

const findCard = (id) => props.cards.find((card) => card.id === id && card.available);
const viewButton = (id) => document.querySelector(`[data-open-catalog="${id}"]`);

function showPage(index) {
    page.value = Math.max(0, Math.min(pages.value.length - 1, index));
    zoomed.value = false;
    updateUrl();

    const next = pages.value[page.value + 1];
    if (next) new Image().src = next.mobile;
}

async function open(id, index = 0, trigger = null) {
    const card = findCard(id);
    if (!card) return;

    opener = trigger;
    current.value = card;
    direction.value = null;
    showPage(index);

    if (!dialog.value.open) {
        track('catalog_open', { catalog: id });
        dialog.value.showModal();
        document.documentElement.classList.add('viewer-open');
    }
    await nextTick();
    closeButton.value.focus();
}

function onClosed() {
    document.documentElement.classList.remove('viewer-open');
    const returnTo = opener ?? viewButton(current.value.id);
    opener = null;
    current.value = null;
    updateUrl();
    returnTo?.focus();
}

function go(index) {
    if (index < 0 || index >= pages.value.length || index === page.value) return;
    direction.value = index > page.value ? 'next' : 'prev';
    showPage(index);
}

function updateUrl() {
    const url = new URL(window.location.href);
    url.searchParams.delete(CATALOG_PARAM);
    url.searchParams.delete(PAGE_PARAM);
    if (current.value) {
        url.searchParams.set(CATALOG_PARAM, current.value.id);
        if (page.value > 0) url.searchParams.set(PAGE_PARAM, String(page.value + 1));
    }
    router.replace({ url: url.pathname + url.search + url.hash, preserveScroll: true, preserveState: true });
}

function onKeydown(event) {
    if (event.key === 'Tab') {
        trapFocus(event);
        return;
    }
    // While zoomed in, the arrow keys scroll the focused page.
    if (zoomed.value && event.target.classList.contains('frame') && event.key.startsWith('Arrow')) return;

    const next = () => go(page.value + 1);
    const previous = () => go(page.value - 1);
    const zoom = (value) => () => (zoomed.value = value);
    const action = {
        ArrowRight: rtl.value ? previous : next,
        ArrowLeft: rtl.value ? next : previous,
        PageDown: next,
        PageUp: previous,
        Home: () => go(0),
        End: () => go(pages.value.length - 1),
        '+': zoom(true),
        '=': zoom(true),
        '-': zoom(false),
    }[event.key];
    if (!action) return;
    event.preventDefault();
    action();
}

function trapFocus(event) {
    const active = document.activeElement;
    const focusable = [...dialog.value.querySelectorAll('button:not([disabled]), a[href], [tabindex="0"]')].filter(
        (element) => element.offsetParent !== null || element === active,
    );
    const first = focusable[0];
    const last = focusable.at(-1);
    const outside = !dialog.value.contains(active);
    if (event.shiftKey && (active === first || outside)) {
        event.preventDefault();
        last.focus();
    } else if (!event.shiftKey && (active === last || outside)) {
        event.preventDefault();
        first.focus();
    }
}

// Swiping turns the page; while zoomed in, dragging with the mouse moves it.
let swipe = null;
let pan = null;

function onPointerDown(event) {
    if (!zoomed.value) {
        swipe = { x: event.clientX, y: event.clientY };
    } else if (event.pointerType === 'mouse') {
        const frame = event.currentTarget;
        pan = { x: event.clientX, y: event.clientY, left: frame.scrollLeft, top: frame.scrollTop };
        frame.setPointerCapture(event.pointerId);
    }
}

function onPointerMove(event) {
    if (!pan) return;
    event.currentTarget.scrollLeft = pan.left - (event.clientX - pan.x);
    event.currentTarget.scrollTop = pan.top - (event.clientY - pan.y);
}

function endPointer() {
    swipe = null;
    pan = null;
}

function onPointerUp(event) {
    const start = swipe;
    endPointer();
    if (!start) return;
    const x = event.clientX - start.x;
    const y = event.clientY - start.y;
    if (Math.abs(x) < SWIPE_DISTANCE || Math.abs(x) < Math.abs(y)) return;
    const forward = rtl.value ? x > 0 : x < 0;
    go(page.value + (forward ? 1 : -1));
}

onMounted(() => {
    const query = new URLSearchParams(window.location.search);
    const id = query.get(CATALOG_PARAM);
    if (id === null) return;
    if (findCard(id)) open(id, (Number.parseInt(query.get(PAGE_PARAM), 10) || 1) - 1, viewButton(id));
    else updateUrl();
});
onBeforeUnmount(() => document.documentElement.classList.remove('viewer-open'));

defineExpose({ open });
</script>

<template>
    <dialog
        ref="dialog"
        class="viewer"
        data-lenis-prevent
        aria-labelledby="viewer-title"
        @keydown="onKeydown"
        @close="onClosed"
    >
        <template v-if="current">
            <div class="bar">
                <div class="bar-title">
                    <h2 id="viewer-title">{{ current.name }}</h2>
                    <p class="count" aria-live="polite" aria-atomic="true">{{ pageLabel }}</p>
                </div>
                <div class="tools">
                    <button
                        type="button"
                        class="tool"
                        :aria-pressed="zoomed"
                        :aria-label="zoomed ? content.viewer.zoomOut : content.viewer.zoomIn"
                        @click="zoomed = !zoomed"
                    >
                        <svg
                            viewBox="0 0 24 24"
                            width="22"
                            height="22"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="1.5"
                            aria-hidden="true"
                            focusable="false"
                        >
                            <circle cx="10.5" cy="10.5" r="6.5" />
                            <path d="M15.5 15.5L21 21M7.5 10.5h6" />
                            <path v-if="!zoomed" d="M10.5 7.5v6" />
                        </svg>
                    </button>
                    <a
                        class="tool text"
                        type="application/pdf"
                        data-umami-event="pdf_download"
                        data-umami-event-location="viewer"
                        :data-umami-event-catalog="current.id"
                        :download="current.pdfName"
                        :href="current.files.pdf"
                    >
                        {{ content.buttons.download }}
                    </a>
                    <button
                        ref="closeButton"
                        type="button"
                        class="tool"
                        :aria-label="content.viewer.close"
                        @click="dialog.close()"
                    >
                        <svg viewBox="0 0 24 24" width="22" height="22" aria-hidden="true" focusable="false">
                            <path d="M6 6l12 12M18 6L6 18" fill="none" stroke="currentColor" stroke-width="1.5" />
                        </svg>
                    </button>
                </div>
            </div>
            <div class="stage">
                <button
                    type="button"
                    class="nav prev"
                    :disabled="page === 0"
                    :aria-label="content.viewer.prev"
                    @click="go(page - 1)"
                >
                    <svg viewBox="0 0 24 24" width="24" height="24" aria-hidden="true" focusable="false">
                        <path d="M15 5l-7 7 7 7" fill="none" stroke="currentColor" stroke-width="1.5" />
                    </svg>
                </button>
                <div
                    class="frame"
                    :class="{ 'is-zoomed': zoomed }"
                    :tabindex="zoomed ? 0 : null"
                    @dblclick="zoomed = !zoomed"
                    @pointerdown="onPointerDown"
                    @pointermove="onPointerMove"
                    @pointerup="onPointerUp"
                    @pointercancel="endPointer"
                >
                    <!-- The key restarts the page-turn animation. -->
                    <img
                        :key="`${current.id}:${page}`"
                        width="1280"
                        height="1810"
                        decoding="async"
                        draggable="false"
                        :class="direction && `flip-${direction}`"
                        :alt="`${current.name} · ${pageLabel}`"
                        :sizes="sizes"
                        :srcset="`${pages[page].mobile} 640w, ${pages[page].desktop} 1280w`"
                        :src="zoomed ? pages[page].desktop : pages[page].mobile"
                    />
                </div>
                <button
                    type="button"
                    class="nav next"
                    :disabled="page === pages.length - 1"
                    :aria-label="content.viewer.next"
                    @click="go(page + 1)"
                >
                    <svg viewBox="0 0 24 24" width="24" height="24" aria-hidden="true" focusable="false">
                        <path d="M15 5l-7 7 7 7" fill="none" stroke="currentColor" stroke-width="1.5" />
                    </svg>
                </button>
            </div>
            <p v-if="current.fallbackNote" class="viewer-note">{{ current.fallbackNote }}</p>
        </template>
    </dialog>
</template>

<style scoped>
.viewer {
    box-sizing: border-box;
    width: 100%;
    max-width: none;
    height: 100%;
    max-height: none;
    margin: 0;
    padding: 0;
    border: 0;
    background: #1e1e1ef5;
    color: var(--ham);
    --focus-ring: var(--ham);
}
.viewer[open] {
    display: flex;
    flex-direction: column;
    animation: viewer-in 0.3s ease-out both;
}
.viewer::backdrop {
    background: transparent;
}
@keyframes viewer-in {
    0% {
        opacity: 0;
    }
    to {
        opacity: 1;
    }
}
.bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    padding: var(--space-1) var(--gutter);
    border-bottom: var(--border-hairline) solid var(--ink-muted);
}
.bar-title {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0 var(--space-2);
    min-width: 0;
}
.bar-title h2 {
    margin: 0;
    font-size: var(--fs-kb-body);
    line-height: 1.3;
    font-weight: 500;
}
.count {
    margin: 0;
    font-size: 14px;
    font-variant-numeric: tabular-nums;
    color: var(--ham);
    opacity: 0.85;
}
.tools {
    display: flex;
    flex-shrink: 0;
    gap: var(--space-1);
}
.tool,
.nav {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: 44px;
    height: 44px;
    padding: 0;
    border: var(--border-hairline) solid var(--line-strong);
    border-radius: var(--radius-0);
    background: transparent;
    color: var(--ham);
    font: inherit;
    font-size: 14px;
    font-weight: 500;
    text-decoration: none;
    cursor: pointer;
}
.tool.text {
    padding: 0 var(--space-2);
}
.tool:hover,
.nav:hover:not(:disabled) {
    background: var(--ham);
    border-color: var(--ham);
    color: var(--ink);
}
.tool:focus-visible,
.nav:focus-visible,
.frame:focus-visible {
    outline: var(--border-strong) solid var(--ham);
    outline-offset: 3px;
}
.stage {
    position: relative;
    display: flex;
    flex: 1;
    align-items: center;
    justify-content: center;
    gap: var(--space-3);
    min-height: 0;
    padding: var(--space-2) var(--gutter);
}
.frame {
    position: relative;
    height: 100%;
    max-width: 100%;
    aspect-ratio: 1280/1810;
    overflow: hidden;
    touch-action: pan-y pinch-zoom;
    perspective: 1600px;
}
.frame.is-zoomed {
    aspect-ratio: auto;
    width: 100%;
    overflow: auto;
    touch-action: auto;
    cursor: grab;
}
.frame img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: contain;
    background: var(--ham-raised);
    -webkit-user-select: none;
    user-select: none;
    -webkit-user-drag: none;
}
.frame.is-zoomed img {
    width: min(1280px, 200%);
    height: auto;
    max-width: none;
    margin-inline: auto;
}
.frame img.flip-next {
    transform-origin: left center;
    animation: flip-next 0.6s cubic-bezier(0.2, 0.7, 0.2, 1) both;
}
.frame img.flip-prev {
    transform-origin: right center;
    animation: flip-prev 0.6s cubic-bezier(0.2, 0.7, 0.2, 1) both;
}
[dir='rtl'] .frame img.flip-next {
    transform-origin: right center;
    animation-name: flip-prev;
}
[dir='rtl'] .frame img.flip-prev {
    transform-origin: left center;
    animation-name: flip-next;
}
@keyframes flip-next {
    0% {
        opacity: 0;
        transform: rotateY(-24deg) translate(40px);
    }
    to {
        opacity: 1;
        transform: none;
    }
}
@keyframes flip-prev {
    0% {
        opacity: 0;
        transform: rotateY(24deg) translate(-40px);
    }
    to {
        opacity: 1;
        transform: none;
    }
}
.nav {
    flex-shrink: 0;
    width: 56px;
    height: 56px;
}
.nav:disabled {
    opacity: 0.35;
    cursor: default;
}
.nav.next svg {
    transform: scaleX(-1);
}
[dir='rtl'] .nav.prev svg {
    transform: scaleX(-1);
}
[dir='rtl'] .nav.next svg {
    transform: none;
}
.viewer-note {
    margin: 0;
    padding: 0 var(--gutter) var(--space-2);
    text-align: center;
    font-size: 14px;
}
@media (max-width: 760px) {
    .stage {
        padding-inline: var(--space-1);
    }
    .frame {
        width: 100%;
        height: auto;
        max-height: 100%;
    }
    .nav {
        position: absolute;
        bottom: var(--space-3);
        z-index: 1;
        width: 48px;
        height: 48px;
        background: #1e1e1ecc;
    }
    .nav.prev {
        inset-inline-start: var(--space-2);
    }
    .nav.next {
        inset-inline-end: var(--space-2);
    }
}
@media (prefers-reduced-motion: reduce) {
    .viewer[open],
    .frame img.flip-next,
    .frame img.flip-prev {
        animation: none !important;
    }
}
</style>
