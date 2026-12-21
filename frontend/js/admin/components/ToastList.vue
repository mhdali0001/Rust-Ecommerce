<script setup>
import { Link } from '@inertiajs/vue3';
import AppIcon from './AppIcon.vue';
import { act, dismiss, ui } from '../lib/actions';

function undo(item) {
    dismiss(item.id);
    act(item.undo.action, { id: item.undo.id });
}
</script>

<template>
    <div class="toasts no-print" role="status" aria-live="polite">
        <div v-for="item in ui.toasts" :key="item.id" class="toast" :class="item.type">
            <AppIcon :name="item.type === 'err' ? 'alert' : 'ok'" />
            <span class="grow">{{ item.msg }}</span>
            <Link v-if="item.link" :href="item.link.href" @click="dismiss(item.id)">{{ item.link.text }}</Link>
            <button v-if="item.undo" type="button" class="undo" @click="undo(item)">تراجع</button>
            <button type="button" class="x" aria-label="إخفاء الرسالة" @click="dismiss(item.id)"><AppIcon name="x" /></button>
        </div>
    </div>
</template>

<style scoped>
.toasts {
    position: fixed;
    inset-block-end: calc(20px + env(safe-area-inset-bottom, 0px));
    inset-inline-start: calc(var(--side) + 20px);
    z-index: 70;
    display: grid;
    gap: 8px;
    width: min(460px, calc(100vw - 24px));
}
.toast {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 16px;
    border-inline-start: 4px solid var(--amber);
    background: var(--ink);
    color: var(--ham);
    font-size: 15px;
    box-shadow: var(--shadow-lift);
}
.toast.err {
    border-color: #e58a98;
}
.toast a,
.undo {
    padding: 8px 0;
    border: 0;
    background: none;
    color: var(--ham);
    font-weight: 600;
    text-decoration: underline;
    text-decoration-color: var(--amber);
    text-decoration-thickness: 2px;
    text-underline-offset: 5px;
    white-space: nowrap;
    cursor: pointer;
}
.x {
    display: grid;
    place-items: center;
    flex: none;
    width: 32px;
    height: 36px;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    opacity: 0.7;
    cursor: pointer;
}
.x .i {
    width: 16px;
    height: 16px;
}
@media (max-width: 899px) {
    .toasts {
        inset-inline: 12px;
        inset-block-end: calc(80px + env(safe-area-inset-bottom, 0px));
    }
}
</style>
