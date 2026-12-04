import { expect, test } from 'bun:test';
import { execFileSync } from 'node:child_process';

// Run against the local development server with agent-browser on PATH.
test('reloading a current draft restores its question, answer, and edit mode', () => {
    const session = 'draft-test-' + crypto.randomUUID();
    function browser(...args: string[]) {
        return execFileSync('agent-browser', ['--session', session, ...args], { encoding: 'utf8' }).trim();
    }

    try {
        browser('open', 'http://localhost:8000/reports/new');
        browser('wait', 'input[name="company"]');
        browser(
            'eval',
            `
            const draft = JSON.parse(sessionStorage.getItem('ban-report.draft.v1'));
            draft.answers = { company: 'Another company', company_name: 'Example', action: 'Both apply' };
            sessionStorage.setItem('ban-report.draft.v1', JSON.stringify(draft));
            history.replaceState(history.state, '', '?step=action');
        `,
        );
        browser('reload');
        browser('wait', 'input[name="action"]:checked');
        expect(browser('get', 'text', '#question')).toBe('What happened when you lost access?');
        expect(browser('get', 'text', 'label:has(input[name="action"]:checked)')).toBe('Both happened');
        expect(browser('get', 'count', 'button.back')).toBe('1');

        // An edit opened from review has a matching edit flag in browser history.
        browser('eval', "history.replaceState({ ...history.state, editing: true }, '')");
        browser('reload');
        browser('wait', 'input[name="action"]:checked');
        expect(browser('get', 'count', 'button.back')).toBe('0');
    } finally {
        browser('close');
    }
}, 60_000);
