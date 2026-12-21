/** Sends an Umami event. Clicks are tracked with data-umami-event attributes; use this for everything else. */
export function track(event, data) {
    try {
        window.umami?.track(event, data);
    } catch {
        // Statistics must never break the page.
    }
}
