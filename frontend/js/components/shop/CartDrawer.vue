<script setup>
import { computed, onMounted, useTemplateRef, watch } from 'vue';
import AppButton from '../AppButton.vue';
import SiteLink from '../SiteLink.vue';
import ProductPhoto from './ProductPhoto.vue';
import { useCart } from '../../composables/useCart';
import { money, whatsapp } from '../../lib/shop';

const props = defineProps({
    texts: { type: Object, required: true },
    /** { currency, whatsapp } from the server. */
    shop: { type: Object, required: true },
});

const { lines, note, open, notice, count, total, asks, load, change, remove, clear, notify, message } = useCart();
const dialog = useTemplateRef('dialog');
const t = computed(() => props.texts.cart);
const price = (value) => money(value, props.shop.currency);
const orderUrl = computed(() =>
    lines.value.length ? whatsapp(props.shop.whatsapp, message(props.texts.message, props.shop.currency)) : null,
);

onMounted(load);
watch(open, (isOpen) => {
    if (isOpen) dialog.value.showModal();
    else if (dialog.value.open) dialog.value.close();
});

function onDialogClick(event) {
    // A click on the backdrop lands on the dialog itself. Links to products leave the cart.
    if (event.target === dialog.value || event.target.closest('a:not([target])')) open.value = false;
}

function empty() {
    clear();
    open.value = false;
    notify(t.value.cleared);
}
</script>

<template>
    <button v-if="count" type="button" class="cart-button" @click="open = true">
        <svg viewBox="0 0 24 24" width="22" height="22" aria-hidden="true">
            <path d="M6 8h12l1 12.5H5zM9 8V6.5a3 3 0 0 1 6 0V8" />
        </svg>
        <span>{{ t.open }}</span>
        <b>{{ count }}</b>
    </button>

    <p class="notice" role="status" :class="{ show: notice }">{{ notice }}</p>

    <dialog ref="dialog" class="cart" aria-labelledby="cart-title" @close="open = false" @click="onDialogClick">
        <div class="sheet">
            <header>
                <h2 id="cart-title">{{ t.title }}</h2>
                <button type="button" class="icon" :aria-label="t.close" @click="open = false">
                    <svg viewBox="0 0 24 24" width="22" height="22" aria-hidden="true"><path d="M5 5l14 14M19 5L5 19" /></svg>
                </button>
            </header>

            <p v-if="!lines.length" class="empty">{{ t.empty }}</p>
            <ul v-else data-lenis-prevent>
                <li v-for="line in lines" :key="line.id">
                    <SiteLink :href="line.path" class="picture" tabindex="-1" aria-hidden="true">
                        <ProductPhoto :src="line.thumb" :name="line.name" />
                    </SiteLink>
                    <div class="what">
                        <SiteLink :href="line.path" class="name" dir="auto">{{ line.name }}</SiteLink>
                        <bdi class="price">{{ line.price > 0 ? price(line.price * line.qty) : texts.message.askPrice }}</bdi>
                        <div class="tools">
                            <div class="qty">
                                <button type="button" class="icon" :aria-label="`${t.less}: ${line.name}`" @click="change(line.id, -1)">
                                    <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true"><path d="M5 12h14" /></svg>
                                </button>
                                <output>{{ line.qty }}</output>
                                <button type="button" class="icon" :aria-label="`${t.more}: ${line.name}`" @click="change(line.id, 1)">
                                    <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true"><path d="M12 5v14M5 12h14" /></svg>
                                </button>
                            </div>
                            <button type="button" class="text" @click="remove(line.id)">
                                {{ t.remove }}<span class="visually-hidden">: {{ line.name }}</span>
                            </button>
                        </div>
                    </div>
                </li>
            </ul>

            <footer v-if="lines.length">
                <label for="cart-note">{{ t.note }}</label>
                <textarea id="cart-note" v-model="note" class="az-control" rows="2" maxlength="300" :placeholder="t.notePlaceholder" />
                <p class="sum">
                    <span>{{ t.total }}</span>
                    <bdi>{{ price(total) }}</bdi>
                </p>
                <p v-if="asks" class="hint">{{ t.plusAsk }}</p>
                <AppButton
                    class="send"
                    target="_blank"
                    rel="noopener"
                    data-umami-event="shop_order"
                    :href="orderUrl"
                    @click="notify(t.kept)"
                >
                    {{ t.send }}
                </AppButton>
                <button type="button" class="text" @click="empty">{{ t.clear }}</button>
            </footer>
        </div>
    </dialog>
</template>

<style scoped>
svg {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
}
button {
    font: inherit;
    cursor: pointer;
}
.cart-button {
    position: fixed;
    inset-inline-start: var(--gutter);
    inset-block-end: calc(var(--gutter) + env(safe-area-inset-bottom, 0px));
    z-index: 40;
    display: inline-flex;
    align-items: center;
    gap: 10px;
    height: 56px;
    padding: 0 20px;
    border: 2px solid var(--ham);
    border-radius: 0;
    background: var(--ink);
    color: var(--ham);
    font-weight: 500;
    box-shadow: var(--shadow-lift);
}
.cart-button:hover {
    background: var(--oud);
}
.cart-button b {
    min-width: 24px;
    padding: 0 6px;
    background: var(--amber);
    color: var(--ink);
    font-size: 14px;
    font-weight: 600;
    line-height: 24px;
    text-align: center;
}
.notice {
    position: fixed;
    inset-block-end: calc(var(--gutter) + 72px);
    inset-inline: var(--gutter);
    z-index: 45;
    width: fit-content;
    max-width: 420px;
    margin: 0 auto;
    padding: 10px 20px;
    background: var(--ink);
    color: var(--ham);
    font-size: 14px;
    opacity: 0;
    transform: translateY(8px);
    pointer-events: none;
    transition:
        opacity 0.2s ease,
        transform 0.2s ease;
}
.notice.show {
    opacity: 1;
    transform: none;
}
.cart {
    width: min(440px, 100vw);
    max-width: none;
    height: 100dvh;
    max-height: none;
    margin: 0;
    margin-inline-start: auto;
    padding: 0;
    border: 0;
    background: var(--ham);
    color: var(--ink);
}
.cart::backdrop {
    background: rgba(30, 30, 30, 0.5);
}
.sheet {
    display: flex;
    flex-direction: column;
    height: 100%;
}
header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    min-height: var(--nav-height);
    padding-inline: var(--space-3) var(--space-1);
    border-bottom: 1px solid var(--line);
}
h2 {
    font-size: 20px;
}
.icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 44px;
    height: 44px;
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--ink);
}
.empty {
    margin: 0;
    padding: var(--space-4) var(--space-3);
    color: var(--ink-muted);
}
ul {
    flex: 1;
    margin: 0;
    padding: 0 var(--space-3);
    overflow-y: auto;
    overscroll-behavior: contain;
    list-style: none;
}
li {
    display: grid;
    grid-template-columns: 84px 1fr;
    gap: var(--space-2);
    padding-block: var(--space-2);
}
li + li {
    border-top: 1px solid var(--line);
}
.picture {
    height: fit-content;
    border: 1px solid var(--line);
}
.what {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
}
.name {
    font-family: var(--font-arabic);
    font-size: 15px;
    font-weight: 500;
    line-height: 1.6;
    text-decoration: none;
}
.price {
    color: var(--ink-muted);
    font-size: 14px;
}
.tools {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-top: var(--space-1);
}
.qty {
    display: inline-flex;
    align-items: center;
    border: 1px solid var(--line-strong);
}
.qty output {
    min-width: 28px;
    text-align: center;
    font-variant-numeric: tabular-nums;
}
.text {
    min-height: 44px;
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--ink-muted);
    font-size: 14px;
    text-decoration: underline;
    text-underline-offset: 4px;
}
.text:hover {
    color: var(--danger);
}
footer {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-2) var(--space-3) calc(var(--space-2) + env(safe-area-inset-bottom, 0px));
    border-top: 1px solid var(--line);
    background: var(--ham-raised);
}
footer label {
    font-size: 14px;
}
.sum {
    display: flex;
    justify-content: space-between;
    margin: var(--space-1) 0 0;
    font-size: 18px;
    font-weight: 600;
}
.hint {
    margin: 0;
    color: var(--ink-muted);
    font-size: 14px;
}
.send {
    width: 100%;
}
footer .text {
    align-self: center;
}
</style>
