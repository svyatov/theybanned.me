(() => {
    const system = matchMedia('(prefers-color-scheme: dark)');
    const root = document.documentElement;
    try {
        const saved = localStorage.getItem('theme');
        if (saved === 'light' || saved === 'dark') root.style.colorScheme = saved;
    } catch {
        // Storage can be unavailable in restricted browsing contexts.
    }

    function currentTheme() {
        return root.style.colorScheme || (system.matches ? 'dark' : 'light');
    }
    root.dataset.theme = currentTheme();

    document.addEventListener('DOMContentLoaded', () => {
        const control = document.querySelector('.theme-control');
        const input = control.querySelector('input');
        function sync() {
            root.dataset.theme = currentTheme();
            input.checked = root.dataset.theme === 'dark';
        }
        sync();
        control.hidden = false;
        system.addEventListener('change', sync);
        input.addEventListener('change', () => {
            const theme = input.checked ? 'dark' : 'light';
            root.style.colorScheme = theme;
            sync();
            try {
                localStorage.setItem('theme', theme);
            } catch {
                // The selection still applies for this page.
            }
        });
    });
})();
