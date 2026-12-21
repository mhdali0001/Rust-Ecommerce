<script setup>
import AppImage from '../AppImage.vue';
import BrandSeal from '../BrandSeal.vue';
import SectionHeading from '../SectionHeading.vue';
import SiteLink from '../SiteLink.vue';
import { useSite } from '../../composables/useSite';

defineProps({
    content: { type: Object, required: true },
    catalogs: { type: Array, required: true },
});

const { common, paths } = useSite();
</script>

<template>
    <section aria-labelledby="catalogs-title">
        <div class="container">
            <div v-reveal class="head">
                <SectionHeading heading-id="catalogs-title" :eyebrow="content.eyebrow" :heading="content.title" />
                <SiteLink class="text-link" :href="paths.catalogs">{{ content.all }}</SiteLink>
            </div>
            <ul>
                <li v-for="catalog in catalogs" :key="catalog.id" v-reveal>
                    <SiteLink data-lift class="card" :href="`${paths.catalogs}#${catalog.id}`">
                        <span
                            class="art"
                            :style="{ '--fam': `var(--${catalog.color})`, '--on-fam': `var(--on-${catalog.color})` }"
                        >
                            <AppImage
                                v-if="catalog.photo"
                                fill
                                class="photo"
                                sizes="(max-width: 760px) 50vw, 280px"
                                :name="catalog.photo"
                                :alt="catalog.id === 'ev-arac' ? common.carPhotoAlt : ''"
                            />
                            <span v-else class="seal"><BrandSeal /></span>
                            <span v-if="catalog.alcoholFree" class="free">{{ common.badges.alcoholFree }}</span>
                            <span v-if="catalog.status !== 'available'" class="soon">{{ content.soon }}</span>
                        </span>
                        <span class="body">
                            <span class="name">{{ common.catalogs[catalog.nameKey] }}</span>
                            <span class="open">{{ content.open }}</span>
                        </span>
                    </SiteLink>
                </li>
            </ul>
        </div>
    </section>
</template>

<style scoped>
.container {
    padding-block: var(--section-space-mobile);
}
.head {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: end;
    gap: var(--space-3);
    margin-bottom: var(--space-6);
}
.text-link {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
    font-weight: 500;
    color: var(--ink);
    text-decoration: underline;
    text-underline-offset: 4px;
}
ul {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
}
.card {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: var(--ham-raised);
    color: var(--ink);
    text-decoration: none;
}
.art {
    position: relative;
    display: block;
    aspect-ratio: 4/5;
    overflow: clip;
    background: var(--fam);
    color: var(--on-fam);
}
.seal {
    position: absolute;
    inset-inline: -30%;
    inset-block-start: 30%;
    opacity: 0.3;
    transition: transform 0.8s ease;
}
.card:hover .seal {
    transform: scale(1.08);
}
.soon {
    position: absolute;
    inset-block-start: var(--space-3);
    inset-inline-start: var(--space-3);
    font-family: var(--font-display);
    font-size: var(--fs-kb-eyebrow);
    font-weight: 500;
    letter-spacing: var(--ls-kb-eyebrow);
    text-transform: uppercase;
}
.body {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-3);
}
.name {
    font-size: 16px;
    line-height: 1.4;
    font-weight: 500;
    overflow-wrap: anywhere;
}
.open {
    font-size: 14px;
    line-height: 20px;
    color: var(--ink-muted);
}
@media (min-width: 761px) {
    .container {
        padding-block: var(--section-space);
    }
    .name {
        font-size: var(--fs-kb-lead);
    }
}
@media (min-width: 1024px) {
    ul {
        grid-template-columns: repeat(4, 1fr);
    }
}
.photo {
    object-fit: cover;
}
.soon {
    padding: 2px var(--space-1);
    background: var(--ink);
    color: var(--ham);
}
.free {
    position: absolute;
    inset-block-end: var(--space-2);
    inset-inline-start: var(--space-2);
    padding: 2px var(--space-1);
    background: var(--ham);
    color: var(--ink);
    font-size: 12px;
    font-weight: 500;
}
</style>
