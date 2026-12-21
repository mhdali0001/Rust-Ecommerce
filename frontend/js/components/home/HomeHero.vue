<script setup>
import AppButton from '../AppButton.vue';
import AppImage from '../AppImage.vue';
import BrandSeal from '../BrandSeal.vue';
import { useSite } from '../../composables/useSite';

defineProps({ content: { type: Object, required: true } });

const { paths } = useSite();
</script>

<template>
    <section aria-labelledby="hero-title">
        <div class="inner">
            <div class="text">
                <p class="eyebrow enter">{{ content.eyebrow }}</p>
                <h1 id="hero-title" class="enter enter-2">{{ content.title }}</h1>
                <p class="lead enter enter-3">{{ content.text }}</p>
                <div class="actions enter enter-4">
                    <AppButton :href="paths.catalogs">{{ content.primary }}</AppButton>
                    <AppButton variant="secondary" :href="`${paths.home}#magazalar`">{{ content.secondary }}</AppButton>
                </div>
            </div>
            <div class="visual enter-mask">
                <div class="frame">
                    <div v-parallax="0.06" class="seal"><BrandSeal /></div>
                    <div class="photo">
                        <AppImage
                            v-hero-zoom
                            name="hero-isfahan-oud"
                            width="1200"
                            height="1371"
                            sizes="(max-width: 760px) 80vw, 400px"
                            priority
                            :widths="[480, 720, 960]"
                            :alt="content.imageAlt"
                        />
                    </div>
                </div>
            </div>
        </div>
    </section>
</template>

<style scoped>
.inner {
    box-sizing: border-box;
    display: grid;
    gap: var(--space-6);
    align-items: center;
    max-width: var(--container);
    margin: 0 auto;
    padding: var(--space-6) var(--gutter) var(--section-space-mobile);
}
.text {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
}
h1 {
    margin: 0;
    font-size: var(--fs-kb-h1-mobile);
    line-height: 1.15;
    font-weight: 500;
    color: var(--ink);
}
.lead {
    max-width: 34rem;
    margin: 0;
    font-size: var(--fs-kb-lead-mobile);
    line-height: 1.6;
    font-weight: 300;
    color: var(--ink-muted);
}
.actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
}
.visual {
    width: 100%;
    max-width: 460px;
    justify-self: center;
}
.frame {
    position: relative;
    aspect-ratio: 4/5;
    overflow: clip;
    background: var(--oud);
    color: var(--on-oud);
}
.seal {
    position: absolute;
    inset-block-start: 6%;
    inset-inline: -18% 18%;
    opacity: 0.22;
}
.photo {
    position: absolute;
    inset-inline: 6%;
    inset-block: 10% 0;
    overflow: clip;
}
.photo img {
    width: 100%;
    height: 100%;
    object-fit: contain;
    object-position: 50% 100%;
}
@media (min-width: 761px) {
    h1 {
        font-size: var(--fs-kb-h1);
        line-height: var(--lh-kb-h1);
    }
    .lead {
        font-size: var(--fs-kb-lead);
    }
    .inner {
        padding-block: var(--space-8) var(--section-space);
    }
}
@media (min-width: 1024px) {
    .inner {
        grid-template-columns: minmax(0, 1.2fr) minmax(0, 1fr);
        gap: var(--space-8);
    }
    .visual {
        justify-self: end;
    }
}
.eyebrow {
    line-height: 16px;
}
</style>
