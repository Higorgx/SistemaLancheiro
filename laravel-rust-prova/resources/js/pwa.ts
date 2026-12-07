// Service worker registration and safe updates (D-07, RNF-16).
//
// A new version reaches an open page in two ways:
// - Inertia: a visit with an outdated asset version gets 409 + X-Inertia-Location and the client
//   reloads the page. Inertia fires the cancelable `inertia:location` event first.
// - Service worker: a new sw.js installs and waits (skipWaiting is off) until the page asks it to
//   take over with SKIP_WAITING.
// Both are held while there are pending sales and applied by applyUpdate() once the queue is empty.

type PendingCheck = () => boolean;

let hasPendingSales: PendingCheck = () => false;
let updateAvailable = false;

export function setPendingSalesCheck(check: PendingCheck) {
    hasPendingSales = check;
}

export function isUpdateAvailable() {
    return updateAvailable;
}

function markUpdateAvailable() {
    updateAvailable = true;
    document.dispatchEvent(new CustomEvent('pwa:update-available'));
}

export async function applyUpdate(): Promise<boolean> {
    if (hasPendingSales()) {
        return false;
    }

    const registration = await navigator.serviceWorker?.getRegistration();
    if (registration?.waiting) {
        navigator.serviceWorker.addEventListener('controllerchange', () => window.location.reload(), { once: true });
        registration.waiting.postMessage({ type: 'SKIP_WAITING' });
    } else {
        window.location.reload();
    }

    return true;
}

export function setupPwa() {
    document.addEventListener('inertia:location', (event) => {
        const { versionChange } = (event as CustomEvent<{ versionChange: boolean }>).detail;
        if (versionChange && hasPendingSales()) {
            event.preventDefault();
            markUpdateAvailable();
        }
    });

    if (!('serviceWorker' in navigator)) {
        return;
    }

    void navigator.serviceWorker
        .register('/sw.js', { scope: '/' })
        .then((registration) => {
            const watch = (worker: ServiceWorker | null) => {
                worker?.addEventListener('statechange', () => {
                    if (worker.state === 'installed' && navigator.serviceWorker.controller) {
                        markUpdateAvailable();
                    }
                });
            };

            if (registration.waiting && navigator.serviceWorker.controller) {
                markUpdateAvailable();
            }
            watch(registration.installing);
            registration.addEventListener('updatefound', () => watch(registration.installing));
        })
        .catch((error: unknown) => {
            console.error('PWA service worker registration failed', error);
        });
}
