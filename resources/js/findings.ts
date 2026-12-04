import { barX, dot, plot, ruleX, text } from '@observablehq/plot';

for (const table of document.querySelectorAll('table.findings-table')) {
    const cells = Array.from(table.querySelectorAll<HTMLElement>('[data-bar]')).filter(
        (cell) => cell.closest('table') === table,
    );
    const maximum = Math.max(...cells.map((cell) => Number(cell.dataset.bar)));
    for (const cell of cells) {
        const chart = plot({
            width: 200,
            height: 12,
            margin: 0,
            x: { domain: [0, maximum], axis: null },
            marks: [barX([Number(cell.dataset.bar)], { x: (value: number) => value })],
        });
        chart.setAttribute('preserveAspectRatio', 'none');
        cell.replaceChildren(chart);
    }
}

for (const field of document.querySelectorAll<HTMLElement>('[data-waffle]')) {
    const share = Number(field.dataset.waffle);
    const points = Array.from({ length: 100 }, (_, i) => ({
        x: i % 20,
        y: Math.floor(i / 20),
        fill: i < share ? 'var(--chart-accent)' : 'var(--color-line)',
    }));
    field.replaceChildren(
        plot({
            width: 200,
            height: 50,
            margin: 5,
            axis: null,
            color: { type: 'identity' },
            y: { reverse: true },
            marks: [dot(points, { x: 'x', y: 'y', fill: 'fill', r: 3.5 })],
        }),
    );
}

const agePlot = document.querySelector<HTMLElement>('[data-age-plot]');
if (agePlot) {
    const labels = ['<1', '1–4', '5–7', '8–11', '12+'];
    const groups = Array.from(agePlot.parentElement!.querySelectorAll<HTMLElement>('[data-share]'), (cell, i) => ({
        label: labels[i],
        share: Number(cell.dataset.share),
    }));
    agePlot.replaceChildren(
        plot({
            width: 520,
            height: 220,
            marginLeft: 43,
            marginBottom: 46,
            marginTop: 18,
            style: { fontSize: '13px', background: 'transparent', fontFamily: 'inherit' },
            x: { domain: labels, label: 'Account age (months)', tickSize: 0 },
            y: { domain: [0, 100], ticks: 4, grid: true, label: null, tickFormat: (value) => value + '%' },
            marks: [
                ruleX(groups, { x: 'label', y1: 0, y2: 'share', stroke: 'var(--chart-accent)', strokeWidth: 2 }),
                dot(groups, { x: 'label', y: 'share', r: 6, fill: 'var(--chart-accent)' }),
                text(groups, { x: 'label', y: 'share', text: (d) => d.share + '%', dy: -14 }),
            ],
        }),
    );
}
