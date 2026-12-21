<script setup>
import { computed, reactive, ref } from 'vue';
import AppButton from '../AppButton.vue';
import StarRating from './StarRating.vue';
import { useSite } from '../../composables/useSite';
import { fill, plural } from '../../lib/shop';

const props = defineProps({
    product: { type: Object, required: true },
    reviews: { type: Array, required: true },
    /** Signed by the server for this product. */
    token: { type: Object, required: true },
    texts: { type: Object, required: true },
});

const { locale } = useSite();
const values = reactive({ rating: 0, name: '', comment: '', website: '' });
const sending = ref(false);
const sent = ref(false);
const error = ref('');

const distribution = computed(() =>
    [5, 4, 3, 2, 1].map((stars) => ({ stars, n: props.reviews.filter((review) => review.rating === stars).length })),
);
const date = (iso) => new Date(`${iso}T12:00:00`).toLocaleDateString(`${locale.value}-u-nu-latn`, { dateStyle: 'medium' });

async function submit() {
    if (sending.value) return;
    error.value = values.rating ? '' : props.texts.errors.rating;
    if (error.value) return;
    sending.value = true;
    try {
        const response = await fetch(`/reviews/${props.product.id}`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
            body: JSON.stringify({ ...values, ...props.token }),
        });
        const result = await response.json().catch(() => ({}));
        if (response.ok) sent.value = true;
        else error.value = props.texts.errors[result.error] ?? props.texts.errors.general;
    } catch {
        error.value = props.texts.errors.general;
    } finally {
        sending.value = false;
    }
}
</script>

<template>
    <section class="reviews container" aria-labelledby="reviews-title">
        <h2 id="reviews-title">{{ texts.heading }}</h2>
        <div class="columns">
            <div>
                <p v-if="!product.rating" class="muted">{{ texts.none }}</p>
                <template v-else>
                    <div class="summary">
                        <p class="average">
                            <b>{{ product.rating.avg }}</b>
                            <StarRating
                                :value="product.rating.avg"
                                :size="20"
                                :label="fill(texts.outOf, { n: product.rating.avg })"
                            />
                            <span class="muted">{{ plural(texts.count, product.rating.n, locale) }}</span>
                        </p>
                        <ul class="bars" :aria-label="texts.distribution">
                            <li v-for="row in distribution" :key="row.stars">
                                <span>{{ row.stars }}</span>
                                <i><b :style="{ width: `${reviews.length ? (row.n / reviews.length) * 100 : 0}%` }"></b></i>
                                <span>{{ row.n }}</span>
                            </li>
                        </ul>
                    </div>
                    <ul class="list">
                        <li v-for="review in reviews" :key="review.id">
                            <p class="who">
                                <bdi>{{ review.name }}</bdi>
                                <StarRating
                                    :value="review.rating"
                                    :size="14"
                                    :label="fill(texts.outOf, { n: review.rating })"
                                />
                                <time :datetime="review.date" class="muted">{{ date(review.date) }}</time>
                            </p>
                            <p v-if="review.comment" class="comment" dir="auto">{{ review.comment }}</p>
                        </li>
                    </ul>
                </template>
            </div>

            <p v-if="sent" class="done" role="status">{{ texts.done }}</p>
            <form v-else novalidate @submit.prevent="submit">
                <h3>{{ texts.form }}</h3>
                <fieldset>
                    <legend>{{ texts.rating }}</legend>
                    <div class="pick">
                        <label v-for="n in 5" :key="n" :class="{ on: n <= values.rating }">
                            <input v-model="values.rating" type="radio" name="rating" class="visually-hidden" :value="n" />
                            <span class="visually-hidden">{{ fill(texts.outOf, { n }) }}</span>
                            <svg viewBox="0 0 24 24" aria-hidden="true">
                                <path d="M12 2.6l2.9 6 6.5.9-4.7 4.6 1.1 6.5L12 17.5l-5.8 3.1 1.1-6.5L2.6 9.5l6.5-.9z" />
                            </svg>
                        </label>
                    </div>
                </fieldset>
                <label for="review-name">{{ texts.name }}</label>
                <input id="review-name" v-model="values.name" class="az-control" maxlength="60" autocomplete="name" />
                <label for="review-comment">{{ texts.comment }}</label>
                <textarea id="review-comment" v-model="values.comment" class="az-control" rows="4" maxlength="1000" />
                <div class="az-hp" aria-hidden="true">
                    <input v-model="values.website" name="website" tabindex="-1" autocomplete="off" />
                </div>
                <p v-if="error" class="error" role="alert">{{ error }}</p>
                <AppButton type="submit" class="submit" :disabled="sending">
                    {{ sending ? texts.sending : texts.submit }}
                </AppButton>
                <p class="muted">{{ texts.hint }}</p>
            </form>
        </div>
    </section>
</template>

<style scoped>
.reviews {
    padding-block: var(--section-space-mobile);
}
h2 {
    font-size: var(--fs-kb-h2-mobile);
    line-height: 1.3;
}
h3 {
    font-size: 20px;
}
p {
    margin: 0;
}
.muted {
    color: var(--ink-muted);
    font-size: 14px;
}
.columns {
    display: grid;
    gap: var(--space-5);
    margin-top: var(--space-3);
}
.summary {
    display: grid;
    gap: var(--space-3);
    padding-bottom: var(--space-3);
    border-bottom: 1px solid var(--line);
}
.average {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1) var(--space-2);
}
.average b {
    font-size: 40px;
    font-weight: 500;
    line-height: 1;
}
.bars,
.list {
    margin: 0;
    padding: 0;
    list-style: none;
}
.bars li {
    display: grid;
    grid-template-columns: 1ch 1fr 3ch;
    align-items: center;
    gap: var(--space-1);
    font-size: 14px;
    font-variant-numeric: tabular-nums;
}
.bars i {
    height: 6px;
    background: var(--line);
}
.bars b {
    display: block;
    height: 100%;
    background: var(--amber);
}
.list li {
    padding-block: var(--space-2);
}
.list li + li {
    border-top: 1px solid var(--line);
}
.who {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 12px;
}
.who bdi {
    font-weight: 500;
}
.comment {
    margin-top: 6px;
    font-family: var(--font-arabic);
    white-space: pre-line;
    overflow-wrap: anywhere;
}
form {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: var(--space-3);
    border: 1px solid var(--line);
    background: var(--ham-raised);
}
.submit {
    align-self: flex-start;
    margin-top: var(--space-1);
}
fieldset {
    margin: 0;
    padding: 0;
    border: 0;
}
legend {
    padding: 0;
}
.pick {
    display: flex;
}
.pick label {
    position: relative;
    padding: 6px;
    cursor: pointer;
}
.pick svg {
    display: block;
    width: 32px;
    height: 32px;
    fill: none;
    stroke: var(--amber-text);
    stroke-width: 1.3;
    stroke-linejoin: round;
}
.pick .on svg {
    fill: var(--amber);
}
.pick label:hover svg {
    stroke: var(--ink);
}
.pick label:has(input:focus-visible) {
    outline: 2px solid var(--focus-ring);
}
.error {
    color: var(--danger);
}
.done {
    align-self: start;
    padding: var(--space-3);
    border-inline-start: 3px solid var(--success);
    background: var(--ham-raised);
}
@media (min-width: 1024px) {
    .reviews {
        padding-block: var(--section-space);
    }
    .columns {
        grid-template-columns: 1.2fr 1fr;
        gap: var(--space-8);
    }
    .summary {
        grid-template-columns: auto 1fr;
        align-items: center;
        gap: var(--space-5);
    }
    .average {
        flex-direction: column;
        align-items: flex-start;
    }
}
</style>
