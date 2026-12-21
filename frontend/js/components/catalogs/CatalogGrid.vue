<script setup>
import AppImage from '../AppImage.vue';
import BrandSeal from '../BrandSeal.vue';
import { useSite } from '../../composables/useSite';

defineProps({
    content: { type: Object, required: true },
    /** From lib/catalogs.js */
    cards: { type: Array, required: true },
});

/** (catalogId, buttonThatWasClicked) */
const emit = defineEmits(['open']);

const { common, newTab, whatsappUrl } = useSite();
</script>

<template>
    <section class="grid" :aria-label="content.header.eyebrow">
        <article
            v-for="(card, index) in cards"
            :id="card.id"
            :key="card.id"
            v-reveal
            data-lift
            class="card"
            :class="{ soon: !card.available }"
            :aria-labelledby="`${card.id}-title`"
            :style="{ '--family-bg': `var(--${card.color})`, '--family-fg': `var(--on-${card.color})` }"
        >
            <div class="cover">
                <img
                    v-if="card.available"
                    width="960"
                    height="1200"
                    :alt="content.coverAlt.replace('{name}', card.name)"
                    :loading="index < 2 ? 'eager' : 'lazy'"
                    :fetchpriority="index < 2 ? 'high' : 'auto'"
                    :src="card.files.cover"
                />
                <AppImage
                    v-else-if="card.coverPhoto"
                    fill
                    sizes="(max-width: 640px) 100vw, 320px"
                    :name="card.coverPhoto"
                    :alt="common.carPhotoAlt"
                />
                <div v-else class="cover-soon">
                    <span class="cover-muhur"><BrandSeal /></span>
                    <span class="cover-name">{{ card.name }}</span>
                </div>
            </div>
            <div class="body">
                <p class="family">
                    <span>{{ card.familyLabel }}</span>
                    <span v-if="!card.available" class="tag">{{ content.comingSoonTag }}</span>
                    <span v-if="card.alcoholFree" class="tag free">{{ common.badges.alcoholFree }}</span>
                </p>
                <h2 :id="`${card.id}-title`" class="name">
                    <span>{{ card.name }}</span>
                    <span v-if="card.descriptor" class="descriptor">({{ card.descriptor }})</span>
                </h2>
                <p class="text">{{ card.text }}</p>
                <template v-if="card.available">
                    <p v-if="card.fallbackNote" class="note">{{ card.fallbackNote }}</p>
                    <div class="actions">
                        <button
                            type="button"
                            class="view-btn"
                            aria-haspopup="dialog"
                            :data-open-catalog="card.id"
                            @click="emit('open', card.id, $event.currentTarget)"
                        >
                            {{ content.buttons.view }}
                        </button>
                        <div class="links">
                            <a
                                type="application/pdf"
                                data-umami-event="pdf_download"
                                data-umami-event-location="catalogs"
                                :data-umami-event-catalog="card.id"
                                :download="card.pdfName"
                                :href="card.files.pdf"
                            >
                                {{ content.buttons.download }}
                            </a>
                            <a
                                target="_blank"
                                rel="noopener"
                                data-umami-event="whatsapp_click"
                                data-umami-event-location="catalogs"
                                :href="whatsappUrl"
                            >
                                {{ content.buttons.order }} <span class="visually-hidden">{{ newTab }}</span>
                            </a>
                        </div>
                    </div>
                </template>
                <p v-else class="note">{{ content.comingSoon }}</p>
            </div>
        </article>
    </section>
</template>

<style scoped>
.grid {
    box-sizing: border-box;
    display: grid;
    grid-template-columns: 1fr;
    gap: var(--space-3);
    max-width: var(--container);
    margin: 0 auto;
    padding: 0 var(--gutter) var(--section-space-mobile);
}
.card {
    display: flex;
    flex-direction: column;
    background: var(--ham-raised);
    scroll-margin-top: calc(var(--nav-height) + var(--space-2));
}
.cover {
    position: relative;
    aspect-ratio: 4/5;
    overflow: hidden;
    background: var(--family-bg);
    color: var(--family-fg);
}
.cover img {
    width: 100%;
    height: 100%;
    object-fit: cover;
}
.cover-soon {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    padding: var(--space-3);
}
.cover-muhur {
    position: absolute;
    inset-inline-end: -18%;
    top: 12%;
    width: 110%;
    opacity: 0.22;
    pointer-events: none;
}
.cover-name {
    position: relative;
    font-size: var(--fs-kb-h2-mobile);
    line-height: 1.2;
    font-weight: 500;
}
.body {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-3);
}
.family {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1);
    margin: 0;
    font-family: var(--font-display);
    font-size: var(--fs-kb-eyebrow);
    font-weight: 500;
    letter-spacing: var(--ls-kb-eyebrow);
    text-transform: uppercase;
    color: var(--ink-muted);
}
[dir='rtl'] .family span[lang='tr'] {
    font-family: var(--font-display);
    letter-spacing: var(--ls-kb-eyebrow);
    text-transform: uppercase;
}
.tag {
    padding: 2px var(--space-1);
    background: var(--ink);
    color: var(--ham);
}
.name {
    display: flex;
    flex-direction: column;
    margin: 0;
    font-size: var(--fs-kb-h3-mobile);
    line-height: 1.3;
    font-weight: 500;
}
.descriptor {
    font-size: var(--fs-kb-body);
    font-weight: 400;
    color: var(--ink-muted);
}
.text {
    margin: 0;
    color: var(--ink-muted);
}
.note {
    margin: 0;
    font-size: 14px;
    line-height: 20px;
    color: var(--ink);
}
.soon .note {
    margin-top: auto;
    padding-top: var(--space-2);
    color: var(--ink-muted);
}
.actions {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin-top: auto;
    padding-top: var(--space-2);
}
.view-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    min-height: var(--control-height);
    padding: 0 var(--space-3);
    border: var(--border-hairline) solid var(--ink);
    border-radius: var(--radius-0);
    background: var(--ink);
    color: var(--ham);
    font: inherit;
    font-weight: 500;
    cursor: pointer;
}
.view-btn:hover {
    background: var(--oud);
    border-color: var(--oud);
}
.links {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-3);
    font-size: 14px;
    font-weight: 500;
}
.links a {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
    text-underline-offset: 4px;
}
@media (min-width: 640px) {
    .grid {
        grid-template-columns: repeat(2, 1fr);
    }
}
@media (min-width: 761px) {
    .grid {
        padding-bottom: var(--section-space);
    }
    .name {
        font-size: var(--fs-kb-h3);
        line-height: var(--lh-kb-h3);
    }
    .cover-name {
        font-size: var(--fs-kb-h2);
        line-height: var(--lh-kb-h2);
    }
}
@media (min-width: 1100px) {
    .grid {
        grid-template-columns: repeat(4, 1fr);
    }
}
.tag.free {
    background: transparent;
    border: var(--border-hairline) solid var(--ink);
    color: var(--ink);
}
.cover img[fill],
.cover img {
    object-fit: cover;
}
</style>
