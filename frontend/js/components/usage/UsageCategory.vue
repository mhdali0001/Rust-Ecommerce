<script setup>
import { computed } from 'vue';
import AppImage from '../AppImage.vue';
import UsageArt from './UsageArt.vue';

const props = defineProps({
    group: { type: Object, required: true },
    labels: { type: Object, required: true },
    tone: { type: String, required: true }, // oud | misk | amber | gul
    headingId: { type: String, required: true },
    photo: { type: String, default: null },
    /** Picture before the text. */
    flip: { type: Boolean, default: false },
});

const ART = { oud: 'bottle', misk: 'sticks' };

/** One list item per sentence; the Arabic question mark ends a sentence too. */
const safety = computed(() => (props.group.safety ?? '').split(/(?<=[.!؟])\s+/).filter(Boolean));
const columns = computed(() => (props.flip ? ['visual', 'content'] : ['content', 'visual']));
</script>

<template>
    <div class="usage-category" :class="`tone-${tone}`">
        <section :aria-labelledby="headingId">
            <div class="container inner" :class="{ flip }">
                <template v-for="column in columns" :key="column">
                    <div v-if="column === 'content'" class="content">
                        <div v-reveal class="category-header">
                            <span class="category-label">{{ group.name }}</span>
                        </div>
                        <h2 :id="headingId" v-reveal:lines>{{ group.name }}</h2>
                        <div v-reveal class="block">
                            <h3 class="block-title">
                                <svg width="20" height="20" viewBox="0 0 20 20" fill="none" aria-hidden="true">
                                    <path
                                        d="M4 10h12M10 4v12"
                                        stroke="currentColor"
                                        stroke-width="1.5"
                                        stroke-linecap="round"
                                    />
                                </svg>
                                {{ labels.steps }}
                            </h3>
                            <ol class="steps">
                                <li v-for="(step, index) in group.steps" :key="index">
                                    <span class="step-num" aria-hidden="true">{{ index + 1 }}</span>
                                    <span>{{ step }}</span>
                                </li>
                            </ol>
                        </div>
                        <div v-reveal class="block">
                            <h3 class="block-title">
                                <svg width="20" height="20" viewBox="0 0 20 20" fill="none" aria-hidden="true">
                                    <rect x="3" y="7" width="14" height="10" stroke="currentColor" stroke-width="1.5" />
                                    <path d="M7 7V5a3 3 0 0 1 6 0v2" stroke="currentColor" stroke-width="1.5" />
                                </svg>
                                {{ labels.storage }}
                            </h3>
                            <p>{{ group.storage }}</p>
                        </div>
                        <div v-if="group.tip" v-reveal class="block">
                            <h3 class="block-title">
                                <svg width="20" height="20" viewBox="0 0 20 20" fill="none" aria-hidden="true">
                                    <path
                                        d="M10 3a5 5 0 0 0-3 9v2h6v-2a5 5 0 0 0-3-9zM8 17h4"
                                        stroke="currentColor"
                                        stroke-width="1.5"
                                        stroke-linecap="round"
                                        stroke-linejoin="round"
                                    />
                                </svg>
                                {{ labels.tip }}
                            </h3>
                            <p>{{ group.tip }}</p>
                        </div>
                        <div v-if="safety.length" v-reveal class="block safety">
                            <h3 class="block-title">
                                <svg width="20" height="20" viewBox="0 0 20 20" fill="none" aria-hidden="true">
                                    <path
                                        d="M10 2 L18 17 H2 Z"
                                        stroke="currentColor"
                                        stroke-width="1.5"
                                        stroke-linejoin="round"
                                    />
                                    <path
                                        d="M10 8v4M10 14.5v.5"
                                        stroke="currentColor"
                                        stroke-width="1.5"
                                        stroke-linecap="round"
                                    />
                                </svg>
                                {{ labels.safety }}
                            </h3>
                            <ul class="safety-list">
                                <li v-for="(sentence, index) in safety" :key="index">{{ sentence }}</li>
                            </ul>
                        </div>
                    </div>
                    <div v-else v-reveal class="visual">
                        <div v-if="photo" class="photo">
                            <AppImage fill sizes="220px" :name="photo" :alt="group.photoAlt ?? ''" />
                        </div>
                        <div v-else class="placeholder" role="img" :aria-label="`${group.name}: ${labels.imageSoon}`">
                            <UsageArt class="art" :kind="ART[tone] ?? 'car'" />
                            <span class="placeholder-label">{{ group.name }}</span>
                        </div>
                    </div>
                </template>
            </div>
        </section>
    </div>
</template>

<style scoped>
.usage-category {
    display: block;
}
section {
    padding-block: var(--section-space-mobile);
}
.inner {
    display: grid;
    grid-template-columns: 1fr;
    gap: var(--space-8);
    align-items: start;
}
.visual {
    display: flex;
    justify-content: center;
}
.tone-oud.usage-category section {
    background: var(--oud);
    color: var(--on-oud);
}
.tone-gul.usage-category section {
    background: var(--gul);
    color: var(--on-gul);
}
.tone-misk.usage-category section {
    background: var(--misk);
    color: var(--on-misk);
}
.tone-amber.usage-category section {
    background: var(--amber-soft);
    color: var(--ink);
}
.tone-oud.usage-category .category-label,
.tone-misk.usage-category .category-label,
.tone-gul.usage-category .category-label {
    background: #ffffff1f;
}
.tone-oud.usage-category h2,
.tone-misk.usage-category h2,
.tone-gul.usage-category h2 {
    color: var(--ham);
}
.tone-oud.usage-category .block-title,
.tone-misk.usage-category .block-title,
.tone-gul.usage-category .block-title {
    color: var(--ham);
    opacity: 0.75;
}
.tone-oud.usage-category .steps,
.tone-oud.usage-category p,
.tone-oud.usage-category .safety-list,
.tone-misk.usage-category .steps,
.tone-misk.usage-category p,
.tone-misk.usage-category .safety-list,
.tone-gul.usage-category .steps,
.tone-gul.usage-category p,
.tone-gul.usage-category .safety-list {
    color: var(--ham);
    opacity: 0.9;
}
.tone-oud.usage-category .step-num,
.tone-misk.usage-category .step-num,
.tone-gul.usage-category .step-num {
    background: #ffffff26;
    color: var(--ham);
}
.tone-oud.usage-category .safety,
.tone-misk.usage-category .safety,
.tone-gul.usage-category .safety {
    border-color: #fff3;
}
.tone-oud.usage-category .placeholder,
.tone-misk.usage-category .placeholder,
.tone-gul.usage-category .placeholder {
    border-color: #fff3;
    color: var(--ham);
}
.tone-amber.usage-category .category-label {
    background: var(--amber);
    color: var(--ink);
}
.tone-amber.usage-category h2,
.tone-amber.usage-category .steps,
.tone-amber.usage-category p,
.tone-amber.usage-category .safety-list {
    color: var(--ink);
}
.tone-amber.usage-category .block-title {
    color: var(--ink-muted);
}
.tone-amber.usage-category .step-num {
    background: var(--amber);
    color: var(--ink);
}
.tone-amber.usage-category .safety {
    border-color: var(--line-strong);
}
.tone-amber.usage-category .placeholder {
    border-color: var(--line-strong);
    color: var(--ink-muted);
}
.category-label {
    display: inline-block;
    padding: var(--space-0-5) var(--space-2);
    font-family: var(--font-display);
    font-size: var(--fs-kb-eyebrow);
    font-weight: 600;
    letter-spacing: var(--ls-kb-eyebrow);
    text-transform: uppercase;
}
h2 {
    margin: var(--space-2) 0 var(--space-5);
    font-size: var(--fs-kb-h2-mobile);
    line-height: var(--lh-kb-h2);
    font-weight: 600;
}
.block {
    margin-bottom: var(--space-5);
}
.block p {
    margin: 0;
    font-size: var(--fs-kb-body);
    line-height: var(--lh-kb-body);
}
.block-title {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    margin: 0 0 var(--space-2);
    font-size: 13px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
}
.block-title svg {
    flex-shrink: 0;
}
.steps {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
}
.steps li {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    font-size: var(--fs-kb-body);
    line-height: var(--lh-kb-body);
}
.step-num {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    width: 28px;
    height: 28px;
    margin-top: -2px;
    font-family: var(--font-display);
    font-size: 13px;
    font-weight: 600;
}
.safety {
    padding: var(--space-3);
    border: var(--border-hairline) solid;
}
.safety-list {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin: 0;
    padding: 0;
    list-style: none;
}
.safety-list li {
    position: relative;
    padding-inline-start: var(--space-3);
    font-size: var(--fs-kb-body);
    line-height: var(--lh-kb-body);
}
.safety-list li:before {
    content: '\2014';
    position: absolute;
    inset-inline-start: 0;
    opacity: 0.5;
}
.placeholder {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    width: 180px;
    height: 220px;
    border: 1px dashed;
}
.art {
    opacity: 0.6;
}
.placeholder-label {
    font-family: var(--font-display);
    font-size: var(--fs-kb-eyebrow);
    font-weight: 600;
    letter-spacing: var(--ls-kb-eyebrow);
    text-transform: uppercase;
}
html[lang='ar'] .category-label,
html[lang='ar'] .block-title,
html[lang='ar'] .placeholder-label {
    letter-spacing: 0;
    text-transform: none;
}
@media (min-width: 761px) {
    section {
        padding-block: var(--section-space);
    }
    .inner {
        grid-template-columns: 1fr 220px;
        align-items: center;
    }
    .inner.flip {
        grid-template-columns: 220px 1fr;
    }
    h2 {
        font-size: var(--fs-kb-h2);
    }
}
.photo {
    position: relative;
    width: 220px;
    height: 275px;
    overflow: clip;
    background: #ffffff14;
}
.photo img {
    object-fit: cover;
}
.tone-oud.usage-category .photo img {
    object-fit: contain;
}
</style>
