
export function run_theme_transition(x, y, btn, apply) {
    const prefersReduced = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (prefersReduced || typeof document.startViewTransition !== 'function') {
        apply();
        return;
    }
    let cx = x;
    let cy = y;
    if ((cx === 0 && cy === 0) && btn && typeof btn.getBoundingClientRect === 'function') {
        const rect = btn.getBoundingClientRect();
        cx = rect.left + rect.width / 2;
        cy = rect.top + rect.height / 2;
    }
    const maxRadius = Math.hypot(
        Math.max(cx, window.innerWidth - cx),
        Math.max(cy, window.innerHeight - cy)
    );
    const transition = document.startViewTransition(() => {
        apply();
    });
    if (btn && typeof btn.animate === 'function') {
        btn.animate(
            [
                { transform: 'scale(1)' },
                { transform: 'scale(0.88)', offset: 0.25 },
                { transform: 'scale(1.1)', offset: 0.6 },
                { transform: 'scale(1)' }
            ],
            {
                duration: 450,
                easing: 'ease-out'
            }
        );
        const icon = btn.querySelector('.theme-icon');
        if (icon && typeof icon.animate === 'function') {
            icon.animate(
                [
                    { transform: 'rotate(-90deg) scale(0.72)', opacity: 0.4 },
                    { transform: 'rotate(0deg) scale(1)', opacity: 1 }
                ],
                {
                    duration: 380,
                    easing: 'cubic-bezier(0.22, 1, 0.36, 1)'
                }
            );
        }
    }
    const ring = document.createElement('span');
    ring.style.cssText = `position:fixed;left:${cx}px;top:${cy}px;width:0;height:0;border-radius:50%;pointer-events:none;z-index:9999;transform:translate(-50%,-50%);border:2px solid rgba(128,128,128,0.45);box-shadow:0 0 24px rgba(128,128,128,0.2);`;
    document.body.appendChild(ring);
    const ringAnim = ring.animate(
        [
            { width: '0px', height: '0px', opacity: 0.8 },
            { width: `${maxRadius * 2}px`, height: `${maxRadius * 2}px`, opacity: 0 }
        ],
        {
            duration: 1150,
            easing: 'cubic-bezier(0.4, 0, 0.2, 1)'
        }
    );
    ringAnim.onfinish = () => ring.remove();
    transition.ready.then(() => {
        document.documentElement.animate(
            [
                { clipPath: `circle(0px at ${cx}px ${cy}px)` },
                { clipPath: `circle(${maxRadius}px at ${cx}px ${cy}px)` }
            ],
            {
                duration: 1150,
                easing: 'cubic-bezier(0.4, 0, 0.2, 1)',
                pseudoElement: '::view-transition-new(root)'
            }
        );
    }).catch(() => {});
}
