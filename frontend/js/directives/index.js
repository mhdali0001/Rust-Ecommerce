import { formatStat } from '../lib/numbers';
import { isTouchOrSmall, onScrollFrame, prefersReducedMotion } from '../lib/motion';

const cleanups = new WeakMap();

/**
 * A directive that marks its element with a data attribute (resources/css/app.css styles it, also in prerendered
 * HTML) and starts an effect once mounted. The effect may return a cleanup function.
 */
function effectDirective(attribute, attributeValue, start) {
    return {
        getSSRProps: (binding) => ({ [attribute]: attributeValue(binding) }),
        created: (element, binding) => element.setAttribute(attribute, attributeValue(binding)),
        mounted: (element, binding) => cleanups.set(element, start(element, binding)),
        unmounted: (element) => cleanups.get(element)?.(),
    };
}

function whenVisible(element, options, callback) {
    const observer = new IntersectionObserver((entries) => {
        if (!entries.some((entry) => entry.isIntersecting)) return;
        observer.disconnect();
        callback();
    }, options);
    observer.observe(element);
    return () => observer.disconnect();
}

/** Follows the scroll position, except on touch devices, small screens and with reduced motion. */
function followScroll(update) {
    if (prefersReducedMotion() || isTouchOrSmall()) return undefined;
    update();
    return onScrollFrame(update);
}

function wrapWords(element) {
    const words = element.textContent.trim().split(/\s+/);
    const line = document.createElement('span');
    line.className = 'reveal-line';
    words.forEach((word, index) => {
        const span = document.createElement('span');
        span.textContent = word + (index < words.length - 1 ? '\u00A0' : '');
        span.style.setProperty('--reveal-delay', `${Math.min(index * 0.05, 0.4)}s`);
        line.appendChild(span);
    });
    element.replaceChildren(line);
}

/** v-reveal fades in on scroll, v-reveal:lines animates word by word (text-only elements), v-reveal:mask unveils. */
export const reveal = effectDirective(
    'data-reveal',
    (binding) => binding.arg ?? 'default',
    (element, binding) => {
        if (binding.arg === 'lines') wrapWords(element);

        const show = () => element.classList.add('is-revealed');
        if (prefersReducedMotion()) return show();

        const options = isTouchOrSmall()
            ? { threshold: 0.1, rootMargin: '0px 0px -5% 0px' }
            : { threshold: 0.2, rootMargin: '0px 0px -10% 0px' };
        return whenVisible(element, options, show);
    },
);

/** v-parallax="0.15": moves the element against the scroll direction at that speed. */
export const parallax = effectDirective(
    'data-parallax',
    (binding) => String(binding.value),
    (element, binding) =>
        followScroll(() => {
            const box = (element.parentElement ?? element).getBoundingClientRect();
            const offset = box.top + box.height / 2 - window.innerHeight / 2;
            element.style.setProperty('--parallax-y', `${(-offset * binding.value).toFixed(1)}px`);
        }),
);

/** v-hero-zoom: zooms the image in slightly while it scrolls through the viewport. */
export const heroZoom = effectDirective(
    'data-hero-zoom',
    () => '',
    (element) =>
        followScroll(() => {
            const progress = Math.min(Math.max(1 - element.getBoundingClientRect().top / window.innerHeight, 0), 1);
            element.style.setProperty('--zoom-scale', (1 + progress * 0.08).toFixed(3));
        }),
);

const COUNT_DURATION = 900;
const easeOut = (t) => 1 - (1 - t) * (1 - t);

/** v-count-up="{ count, decimals, suffix, locale }": counts up to the number already printed in the element. */
export const countUp = effectDirective(
    'data-count',
    (binding) => String(binding.value.count),
    (element, binding) => {
        if (prefersReducedMotion()) return undefined;

        return whenVisible(element, { threshold: 0.4 }, () => {
            const { count, decimals, suffix, locale } = binding.value;
            const text = element.firstChild;
            const final = text.nodeValue;
            const start = performance.now();
            const step = (now) => {
                const progress = Math.min(Math.max((now - start) / COUNT_DURATION, 0), 1);
                text.nodeValue = progress < 1 ? formatStat(count * easeOut(progress), decimals, suffix, locale) : final;
                if (progress < 1) requestAnimationFrame(step);
            };
            step(start);
        });
    },
);
