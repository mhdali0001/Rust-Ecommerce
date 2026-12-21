const isBrowser = typeof window !== 'undefined';

export const prefersReducedMotion = () => !isBrowser || window.matchMedia('(prefers-reduced-motion: reduce)').matches;

export const isTouchOrSmall = () => isBrowser && window.matchMedia('(max-width: 760px), (pointer: coarse)').matches;

const frameCallbacks = new Set();
let listening = false;
let ticking = false;

function onScrollOrResize() {
    if (ticking) return;
    ticking = true;
    requestAnimationFrame(() => {
        frameCallbacks.forEach((callback) => callback());
        ticking = false;
    });
}

/** Runs the callback at most once per frame while scrolling or resizing. Returns a function that stops it. */
export function onScrollFrame(callback) {
    frameCallbacks.add(callback);
    if (!listening) {
        listening = true;
        window.addEventListener('scroll', onScrollOrResize, { passive: true });
        window.addEventListener('resize', onScrollOrResize, { passive: true });
    }
    return () => frameCallbacks.delete(callback);
}

export async function startSmoothScroll() {
    if (prefersReducedMotion() || isTouchOrSmall()) return () => {};

    const { default: Lenis } = await import('lenis');
    const lenis = new Lenis({ duration: 0.9, smoothWheel: true });
    let frame = requestAnimationFrame(function raf(time) {
        lenis.raf(time);
        frame = requestAnimationFrame(raf);
    });

    return () => {
        cancelAnimationFrame(frame);
        lenis.destroy();
    };
}
