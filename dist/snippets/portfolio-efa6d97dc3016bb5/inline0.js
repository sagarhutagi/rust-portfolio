
export function run_theme_transition(x, y, btn, apply) {
    const prefersReduced = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (prefersReduced || typeof document.startViewTransition !== 'function') {
        apply();
        return;
    }
    let cx = x;
    let cy = y;
    if (btn && typeof btn.getBoundingClientRect === 'function') {
        const rect = btn.getBoundingClientRect();
        cx = rect.left + rect.width / 2;
        cy = rect.top + rect.height / 2;
    }
    const vw = document.documentElement.clientWidth || window.innerWidth;
    const vh = document.documentElement.clientHeight || window.innerHeight;
    const maxRadius = Math.hypot(
        Math.max(cx, vw - cx),
        Math.max(cy, vh - cy)
    );
    const duration = 750;
    const easing = 'cubic-bezier(0.22, 1, 0.36, 1)';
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
                duration: 400,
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
                    duration: 360,
                    easing
                }
            );
        }
    }
    const diameter = maxRadius * 2;
    const ring = document.createElement('span');
    ring.style.cssText = `position:fixed;left:${cx}px;top:${cy}px;width:${diameter}px;height:${diameter}px;border-radius:50%;pointer-events:none;z-index:9999;border:2px solid rgba(128,128,128,0.4);will-change:transform,opacity;transform:translate(-50%,-50%) scale(0);opacity:0;`;
    document.body.appendChild(ring);
    const ringAnim = ring.animate(
        [
            { transform: 'translate(-50%, -50%) scale(0)', opacity: 0.75 },
            { transform: 'translate(-50%, -50%) scale(1)', opacity: 0 }
        ],
        {
            duration,
            easing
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
                duration,
                easing,
                pseudoElement: '::view-transition-new(root)'
            }
        );
    }).catch(() => {});
}
