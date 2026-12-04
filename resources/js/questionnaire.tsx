import { useCallback, useEffect, useId, useLayoutEffect, useRef, useState } from 'react';
import type { ComponentProps } from 'react';
import { createRoot } from 'react-dom/client';
import questionnaire from '../questionnaire.json';
import countryData from '../countries.json';
import { HumanVerification } from './turnstile';

type Answers = Record<string, string | string[]>;
const root = document.getElementById('report')!;
const companies: { id: number; name: string }[] = JSON.parse(root?.dataset.companies ?? '[]');
const companyLabels = Object.fromEntries(companies.map(({ id, name }) => [String(id), name]));
const questions = questionnaire.map((question) => {
    if (question.id === 'company')
        return {
            ...question,
            choices: [...companies.map(({ id }) => String(id)), 'Another company'],
            choiceLabels: companyLabels,
        };
    return question.choices ? { ...question, choices: Object.keys(question.choices) } : question;
});
const countries = Object.entries(countryData)
    .map(([code, { name }]) => ({ code, name }))
    .sort((a, b) => a.name.localeCompare(b.name));
const countryNames = new Map(countries.map(({ code, name }) => [code, name]));
const forgotten = 'I don’t remember';
const unknown = 'I don’t know';
const reviewSections = {
    'Account incident': {
        company: 'Company',
        action: 'Account action',
        incident_month: 'Incident date',
        incident_count: 'Times this company blocked access',
        reason: 'Reason given',
        appeal: 'Appeal submitted',
    },
    'Plan and usage': {
        account_age: 'Account age',
        price: 'Monthly price',
        refund: 'Subscription refund',
        access: 'Access methods',
        purpose: 'Main uses',
        weekly_limit_count_4_weeks: 'Weekly limits reached in four weeks',
    },
    'Location and billing': {
        residence: 'Residence',
        location: 'Location at last use',
        card_used: 'Payment card used',
        card_country: 'Card issued in',
    },
    'VPN use': { vpn: 'Connected at last use', vpn_type: 'VPN type', vpn_country: 'VPN country' },
};
const hints: Record<string, string> = {
    company:
        'Report an incident if you currently cannot access the service because your account is suspended or closed, or because you must complete verification to continue.',
    access: 'Select all that apply. A native coding tool is provided by the AI company. A third-party coding tool is provided by someone else.',
    price: 'Choose the closest monthly price in US dollars.',
    incident_count: 'Enter 1 if this was the first time, 2 if it was the second, and so on.',
    reason: 'If the company listed several reasons, choose the main one.',
};
function StepHeading(props: Pick<ComponentProps<'h1'>, 'ref' | 'id' | 'children'>) {
    return <h1 {...props} tabIndex={-1} />;
}

function InputField({ label, ...inputProps }: { label: string } & ComponentProps<'input'>) {
    return (
        <label className="field">
            {label}
            <input {...inputProps} />
        </label>
    );
}

function ChoiceRow({ label, ...inputProps }: ComponentProps<'input'> & { type: 'radio' | 'checkbox'; label: string }) {
    return (
        <label className="choice">
            <input {...inputProps} />
            {label}
        </label>
    );
}

function CountryPicker({
    value,
    multiple,
    change,
}: {
    value: string | string[];
    multiple: boolean;
    change: (value: string | string[]) => void;
}) {
    const [open, setOpen] = useState(false);
    const [search, setSearch] = useState('');
    const [index, setIndex] = useState(0);
    const listId = useId();
    const activeRef = useRef<HTMLLIElement>(null);
    const inputRef = useRef<HTMLInputElement>(null);
    const selected = (Array.isArray(value) ? value : [value]).filter(Boolean);
    const query = search.trim().toLowerCase();
    const shown = countries.filter((c) => c.name.toLowerCase().includes(query) || c.code.toLowerCase() === query);
    const active = shown[index];
    useEffect(() => {
        if (open) activeRef.current?.scrollIntoView({ block: 'nearest' });
    }, [open, index, search]);
    function show() {
        if (open) return;
        setSearch('');
        setIndex(
            Math.max(
                0,
                countries.findIndex((c) => selected.includes(c.code)),
            ),
        );
        setOpen(true);
    }
    function choose(code: string) {
        if (multiple) {
            change(selected.includes(code) ? selected.filter((s) => s !== code) : [...selected, code]);
            setSearch('');
            setIndex(0);
        } else {
            change(code);
            setOpen(false);
        }
    }
    const summary = selected.map((code) => countryNames.get(code)).join(', ');
    const placeholder = multiple ? 'Select countries or territories' : 'Select a country or territory';
    return (
        <div className="relative my-4">
            <label htmlFor={listId + '-input'}>{multiple ? 'Countries or territories' : 'Country or territory'}</label>
            <div className={multiple ? 'country-control country-tags relative' : 'country-control relative'}>
                {multiple &&
                    selected.map((code) => (
                        <button
                            key={code}
                            type="button"
                            className="country-tag"
                            aria-label={'Remove ' + countryNames.get(code)}
                            onMouseDown={(e) => e.preventDefault()}
                            onClick={() => {
                                change(selected.filter((s) => s !== code));
                                inputRef.current?.focus();
                            }}
                        >
                            {countryNames.get(code)} <span aria-hidden="true">×</span>
                        </button>
                    ))}
                <input
                    ref={inputRef}
                    id={listId + '-input'}
                    role="combobox"
                    autoComplete="off"
                    aria-autocomplete="list"
                    aria-expanded={open}
                    aria-controls={open ? listId : undefined}
                    aria-activedescendant={open && active ? listId + active.code : undefined}
                    placeholder={
                        multiple && selected.length
                            ? 'Add a country'
                            : open
                              ? 'Search countries and territories'
                              : placeholder
                    }
                    value={open ? search : multiple ? '' : summary}
                    onClick={show}
                    onBlur={() => setOpen(false)}
                    onChange={(e) => {
                        setOpen(true);
                        setSearch(e.target.value);
                        setIndex(0);
                    }}
                    onFocus={(e) => e.target.select()}
                    onKeyDown={(e) => {
                        if (e.nativeEvent.isComposing) return;
                        if (multiple && e.key === 'Backspace' && !e.currentTarget.value && selected.length) {
                            e.preventDefault();
                            change(selected.slice(0, -1));
                            return;
                        }
                        if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
                            e.preventDefault();
                            if (!open) show();
                            else
                                setIndex(
                                    Math.max(0, Math.min(shown.length - 1, index + (e.key === 'ArrowDown' ? 1 : -1))),
                                );
                        } else if (e.key === 'Enter') {
                            e.preventDefault();
                            if (!open) show();
                            else if (active) choose(active.code);
                        } else if (e.key === 'Escape' && open) {
                            e.preventDefault();
                            setOpen(false);
                        }
                    }}
                />
                <span
                    aria-hidden="true"
                    className="pointer-events-none absolute top-[40%] right-4 size-2 rotate-45 border-r-[1.5px] border-b-[1.5px]"
                />
            </div>
            {open && (
                <div className="country-menu mt-1 rounded-field border border-line bg-paper p-1">
                    <ul
                        id={listId}
                        role="listbox"
                        aria-label="Countries and territories"
                        aria-multiselectable={multiple || undefined}
                    >
                        {shown.map((c, i) => (
                            <li
                                key={c.code}
                                role="option"
                                id={listId + c.code}
                                ref={i === index ? activeRef : null}
                                aria-selected={selected.includes(c.code)}
                                className={i === index ? 'active' : ''}
                                onMouseDown={(e) => e.preventDefault()}
                                onClick={() => choose(c.code)}
                            >
                                {c.name}
                                {selected.includes(c.code) && <span aria-hidden="true">✓</span>}
                            </li>
                        ))}
                    </ul>
                    {!shown.length && <p role="status">No matching countries.</p>}
                </div>
            )}
        </div>
    );
}

const draftStorageKey = 'ban-report.draft.v1';

type Draft = {
    answers: Answers;
    step: number;
    key: string;
    locationMode: string;
    editing: boolean;
};

function loadDraft(): Draft {
    try {
        const stored = sessionStorage.getItem(draftStorageKey);
        const draft = stored && JSON.parse(stored);
        if (
            draft &&
            typeof draft.key === 'string' &&
            draft.answers &&
            typeof draft.answers === 'object' &&
            !Array.isArray(draft.answers) &&
            Object.values(draft.answers).every(
                (v) => typeof v === 'string' || (Array.isArray(v) && v.every((s) => typeof s === 'string')),
            ) &&
            Number.isInteger(draft.step) &&
            draft.step >= 0 &&
            ['', 'same', 'different', 'unknown'].includes(draft.locationMode) &&
            typeof draft.editing === 'boolean'
        ) {
            delete draft.answers.citizenship;
            if (draft.answers.company && draft.answers.company !== 'Another company') {
                const listed = companies.find(
                    ({ id, name }) => String(id) === draft.answers.company || name === draft.answers.company,
                );
                if (listed) draft.answers.company = String(listed.id);
                else {
                    delete draft.answers.company;
                    draft.step = 0;
                }
            }
            for (const field of Object.keys(draft.answers)) {
                if (/^document_(type|country)_\d+$/.test(field) && !field.endsWith('_1')) delete draft.answers[field];
            }
            if (
                draft.answers.action &&
                !questions.find((q) => q.id === 'action')?.choices?.includes(draft.answers.action)
            ) {
                delete draft.answers.action;
            }
            if (['Refund pending', 'No refund received', 'Nothing yet'].includes(draft.answers.refund))
                draft.answers.refund = 'No refund';
            if (draft.answers.incident_month === forgotten) {
                delete draft.answers.incident_month;
                const monthStep = questions.findIndex((q) => q.id === 'incident_month');
                if (draft.step > monthStep) {
                    draft.step = monthStep;
                    draft.editing = true;
                }
            }
            if (!accountSuspended(draft.answers.action)) {
                delete draft.answers.reason;
                delete draft.answers.appeal;
            }
            if (Array.isArray(draft.answers.reason) && draft.answers.reason.length > 1) {
                delete draft.answers.reason;
                const reasonStep = questions.findIndex((q) => q.id === 'reason');
                if (draft.step > reasonStep) {
                    draft.step = reasonStep;
                    draft.editing = true;
                }
            }
            const age = draft.answers.account_age;
            if (age === 'Less than 1 month') draft.answers.account_age = '< 1 month';
            else if (age === '1 year or more') draft.answers.account_age = '12+ months';
            else if (typeof age === 'string' && /^(?:~ )?(?:[1-9]|10|11) months?$/.test(age)) {
                const months = Number.parseInt(age.replace('~ ', ''), 10);
                draft.answers.account_age = months <= 4 ? '1–4 months' : months <= 7 ? '5–7 months' : '8–11 months';
            } else if (age === forgotten) {
                delete draft.answers.account_age;
                const ageStep = questions.findIndex((q) => q.id === 'account_age');
                if (draft.step > ageStep) {
                    draft.step = ageStep;
                    draft.editing = true;
                }
            }
            const priceStep = questions.findIndex((q) => q.id === 'price');
            if (typeof draft.answers.price === 'string') draft.answers.price = draft.answers.price.replace(/^~ /, '≈ ');
            if (draft.answers.price === '$500 or more') draft.answers.price = '$300+';
            if (draft.answers.price && !questions[priceStep].choices?.includes(draft.answers.price)) {
                delete draft.answers.price;
                if (draft.step > priceStep) {
                    draft.step = priceStep;
                    draft.editing = true;
                }
            }
            if (
                !hasSubscription(draft.answers.price) ||
                !questions.find((q) => q.id === 'refund')?.choices?.includes(draft.answers.refund)
            ) {
                delete draft.answers.refund;
            }
            const access = draft.answers.access;
            if (access !== undefined) {
                const accessStep = questions.findIndex((q) => q.id === 'access');
                const previous: string[] = Array.isArray(access) ? access : [access];
                const retained = previous.filter((method) => questions[accessStep].choices?.includes(method));
                draft.answers.access = retained;
                if (retained.length !== previous.length) {
                    if (draft.step > accessStep) {
                        draft.step = accessStep;
                        draft.editing = true;
                    }
                }
            }
            if (typeof draft.answers.purpose === 'string') {
                draft.answers.purpose = draft.answers.purpose ? [draft.answers.purpose] : [];
            }
            if (
                'limits' in draft.answers ||
                'weekly_limit_frequency' in draft.answers ||
                draft.answers.weekly_limit_count_4_weeks === unknown
            ) {
                delete draft.answers.limits;
                delete draft.answers.weekly_limit_frequency;
                delete draft.answers.weekly_limit_count_4_weeks;
                const limitStep = questions.findIndex((q) => q.id === 'weekly_limit_count_4_weeks');
                if (draft.step > limitStep) {
                    draft.step = limitStep;
                    draft.editing = true;
                }
            }
            const count = draft.answers.weekly_limit_count_4_weeks;
            if (count === '0' || count === '1') draft.answers.weekly_limit_count_4_weeks = '0-1';
            else if (count === '2' || count === '3') draft.answers.weekly_limit_count_4_weeks = '2-3';
            else if (count === '4 or more') draft.answers.weekly_limit_count_4_weeks = '4+';
            if (draft.locationMode === 'unknown' || draft.answers.location === forgotten) {
                delete draft.answers.location;
                draft.locationMode = '';
                const locationStep = questions.findIndex((q) => q.id === 'location');
                if (draft.step > locationStep) {
                    draft.step = locationStep;
                    draft.editing = true;
                }
            }
            if (draft.answers.vpn_country === unknown) {
                delete draft.answers.vpn_country;
                const vpnCountryStep = questions.findIndex((q) => q.id === 'vpn_country');
                if (draft.answers.vpn === 'Yes' && draft.step > vpnCountryStep) {
                    draft.step = vpnCountryStep;
                    draft.editing = true;
                }
            }
            return draft;
        }
    } catch {
        // Storage can be blocked by the browser or contain an incomplete draft.
    }
    return { answers: {}, step: 0, key: crypto.randomUUID(), locationMode: '', editing: false };
}

function hasSubscription(price: Answers[string]) {
    return typeof price === 'string' && ['≈ $20', '≈ $100', '≈ $200', '$300+'].includes(price);
}

function accountSuspended(action: Answers[string]) {
    return action === 'My account is suspended or closed' || action === 'Both apply';
}

function verificationRequired(action: Answers[string]) {
    return action === 'Both apply' || action === 'I have to complete verification before I can use the service';
}

function submissionAnswers(answers: Answers) {
    const payload: Record<string, unknown> = { ...answers };
    if (answers.company !== 'Another company') payload.company = Number(answers.company);
    payload.incident_count = Number(answers.incident_count);
    if (answers.document_submitted === 'Yes') {
        payload.documents = [{ type: answers.document_type_1, issuing_country: answers.document_country_1 }];
        delete payload.document_type_1;
        delete payload.document_country_1;
    }
    return payload;
}

function reportSteps(answers: Answers) {
    const cardUsed = answers.card_used === 'Yes';
    return questions
        .filter((q) => {
            if (q.id === 'reason' || q.id === 'appeal') return accountSuspended(answers.action);
            if (q.id === 'document_submitted') return verificationRequired(answers.action);
            if (q.id === 'documents')
                return verificationRequired(answers.action) && answers.document_submitted === 'Yes';
            if (q.id === 'card_country') return cardUsed;
            if (q.id === 'refund') return hasSubscription(answers.price);
            return answers.vpn === 'Yes' || !['vpn_type', 'vpn_country'].includes(q.id);
        })
        .flatMap((q): typeof questions =>
            q.id !== 'documents'
                ? [q]
                : [
                      { ...q, id: 'document_type_1' },
                      {
                          id: 'document_country_1',
                          kind: 'country',
                          question: 'Which country or territory issued that document?',
                      },
                  ],
        );
}

function answered(answers: Answers, id: string) {
    if (id === 'incident_count') {
        const count = Number(answers[id]);
        return typeof answers[id] === 'string' && Number.isSafeInteger(count) && count >= 1;
    }
    return (
        Boolean(answers[id]?.length) &&
        (id !== 'company' ||
            answers.company !== 'Another company' ||
            Boolean(String(answers.company_name ?? '').trim()))
    );
}

function stepUrl(steps: typeof questions, index: number) {
    const url = new URL(location.href);
    if (index === 0) url.searchParams.delete('step');
    else url.searchParams.set('step', steps[index]?.id.replaceAll('_', '-') ?? 'review');
    return url;
}

function addressedStep(steps: typeof questions, lastReachable: number) {
    const slug = new URLSearchParams(location.search).get('step');
    if ((slug === 'reason' || slug === 'appeal') && !steps.some((q) => q.id === slug)) {
        return Math.min(
            steps.findIndex((q) => q.id === 'action'),
            lastReachable,
        );
    }
    if (
        slug === 'citizenship' ||
        (slug?.startsWith('document-') && !steps.some((q) => q.id.replaceAll('_', '-') === slug))
    ) {
        const fallback = steps.some((q) => q.id === 'document_submitted')
            ? 'document_submitted'
            : slug === 'citizenship'
              ? 'card_used'
              : 'action';
        return Math.min(
            steps.findIndex((q) => q.id === fallback),
            lastReachable,
        );
    }
    if (slug === 'card-country' && !steps.some((q) => q.id === 'card_country')) {
        return Math.min(
            steps.findIndex((q) => q.id === 'card_used'),
            lastReachable,
        );
    }
    if (slug === 'refund' && !steps.some((q) => q.id === 'refund')) {
        return Math.min(
            steps.findIndex((q) => q.id === 'price'),
            lastReachable,
        );
    }
    if ((slug === 'vpn-type' || slug === 'vpn-country') && !steps.some((item) => item.id === 'vpn_type')) {
        return Math.min(
            steps.findIndex((item) => item.id === 'vpn'),
            lastReachable,
        );
    }
    const index = slug === 'review' ? steps.length : steps.findIndex((q) => q.id.replaceAll('_', '-') === slug);
    return Math.min(Math.max(0, index), lastReachable);
}

function WaitNotice({ seconds, onReady }: { seconds: number; onReady: () => void }) {
    const [remaining, setRemaining] = useState(seconds);
    useEffect(() => {
        let deadline = Date.now() + seconds * 1000;
        let timer: number;
        let stopped = false;
        async function tick() {
            let left = Math.ceil((deadline - Date.now()) / 1000);
            if (left <= 0) {
                try {
                    const response = await fetch('/reports/new', { cache: 'no-store' });
                    if (stopped) return;
                    if (!response.ok) throw new Error();
                    left = Number(response.headers.get('Retry-After'));
                    if (left <= 0) return onReady();
                    deadline = Date.now() + left * 1000;
                } catch {
                    if (!stopped) timer = window.setTimeout(tick, 5000);
                    return;
                }
            }
            setRemaining(left);
            const unit = left >= 3600 ? 3600 : 60;
            const next = left === 3600 ? 1 : ((left - 1) % unit) + 1;
            timer = window.setTimeout(tick, next * 1000);
        }
        void tick();
        return () => {
            stopped = true;
            clearTimeout(timer);
        };
    }, [seconds, onReady]);
    const unit = remaining >= 3600 ? 'hour' : 'minute';
    const count = Math.ceil(remaining / (unit === 'hour' ? 3600 : 60));
    return (
        <>
            <h1>Report limit reached</h1>
            <p>
                This site accepts one report per IP address every 24 hours. You can report another incident in about{' '}
                {count} {unit}
                {count === 1 ? '' : 's'}.
            </p>
        </>
    );
}

function Report() {
    const [draft] = useState(() => {
        const restored = loadDraft();
        restored.answers.incident_count ??= '1';
        const steps = reportSteps(restored.answers);
        const missing = steps.findIndex((item) => !answered(restored.answers, item.id));
        const step = addressedStep(steps, missing < 0 ? steps.length : missing);
        const entry = history.state;
        return {
            ...restored,
            step,
            editing: Boolean(entry?.reportKey === restored.key && entry.step === step && entry.editing),
        };
    });
    const [answers, setAnswers] = useState<Answers>(draft.answers);
    const [step, setStep] = useState(draft.step);
    const [error, setError] = useState('');
    const [busy, setBusy] = useState(false);
    const [token, setToken] = useState('');
    const [verificationAttempt, setVerificationAttempt] = useState(0);
    const [saved, setSaved] = useState(false);
    const [waitSeconds, setWaitSeconds] = useState(0);
    const resume = useCallback(() => setWaitSeconds(0), []);
    const key = draft.key;
    const historyPosition = useRef<number>(history.state?.position ?? 0);
    const pendingBack = useRef<string | null>(null);
    const [locationMode, setLocationMode] = useState(draft.locationMode);
    const [editing, setEditing] = useState(draft.editing);
    const [storageFailed, setStorageFailed] = useState(false);
    useLayoutEffect(() => {
        try {
            if (saved) sessionStorage.removeItem(draftStorageKey);
            else sessionStorage.setItem(draftStorageKey, JSON.stringify({ answers, step, key, locationMode, editing }));
            setStorageFailed(false);
        } catch {
            setStorageFailed(true);
        }
    }, [answers, step, key, locationMode, editing, saved]);
    const storageNotice = storageFailed && (
        <p role="status">Your browser could not save this draft. Keep this page open until you submit.</p>
    );
    const title = useRef<HTMLHeadingElement>(null);
    const editedField = useRef('');
    const steps = reportSteps(answers);
    const q = steps[step];
    const value = q ? (answers[q.id] ?? '') : '';
    const screen = saved ? 'saved' : (q?.id ?? 'review');
    const previousScreen = useRef(screen);
    useEffect(() => {
        if (previousScreen.current === screen) return;
        previousScreen.current = screen;
        if (!q && !saved && editedField.current) {
            const button = document.getElementById('edit-' + editedField.current);
            editedField.current = '';
            if (button) {
                button.focus();
                return;
            }
        }
        title.current?.focus();
        window.scrollTo(0, 0);
    }, [screen, q, saved]);
    function update(id: string, answer: string | string[]) {
        setError('');
        setAnswers((prev) => {
            const next = { ...prev, [id]: answer };
            if (id === 'action' && !accountSuspended(answer)) {
                delete next.reason;
                delete next.appeal;
            }
            if (id === 'action' && !verificationRequired(answer)) delete next.document_submitted;
            if (next.document_submitted !== 'Yes') {
                for (const field of Object.keys(next)) if (/^document_(type|country)_/.test(field)) delete next[field];
            }
            if (id === 'card_used' && answer !== 'Yes') delete next.card_country;
            if (id === 'price' && !hasSubscription(answer)) delete next.refund;
            if (id === 'company' && answer !== 'Another company') delete next.company_name;
            if (id === 'vpn' && answer !== 'Yes') {
                delete next.vpn_type;
                delete next.vpn_country;
            }
            if (id === 'residence' && locationMode === 'same') next.location = answer;
            return next;
        });
    }
    function complete(id: string) {
        return answered(answers, id);
    }
    const firstMissing = steps.findIndex((item) => !complete(item.id));
    const lastReachable = firstMissing < 0 ? steps.length : firstMissing;
    const reviewStep = steps.length;
    useLayoutEffect(() => {
        const label = saved
            ? 'Report received'
            : q
              ? 'Question ' + (step + 1) + ': ' + q.question
              : 'Review your report';
        document.title = label + ' | TheyBanned.Me';
        history.replaceState(
            {
                ...history.state,
                reportKey: key,
                position: historyPosition.current,
                step,
                editing,
                review: step === reviewStep,
            },
            '',
            stepUrl(steps, saved ? 0 : step),
        );
    }, [key, step, editing, reviewStep, saved, q]);
    useLayoutEffect(() => {
        function restore(event: PopStateEvent) {
            const entry = event.state;
            if (saved) return;
            const position = entry?.position;
            const goingBack = position == null || position < historyPosition.current;
            if (typeof position === 'number') historyPosition.current = position;
            const slug = new URLSearchParams(location.search).get('step');
            const hiddenStep =
                ((slug === 'reason' || slug === 'appeal') && !steps.some((q) => q.id === slug)) ||
                (slug?.startsWith('document-') && !steps.some((q) => q.id.replaceAll('_', '-') === slug)) ||
                (slug === 'card-country' && !steps.some((q) => q.id === 'card_country')) ||
                (slug === 'refund' && !steps.some((q) => q.id === 'refund')) ||
                ((slug === 'vpn-type' || slug === 'vpn-country') && !steps.some((q) => q.id === 'vpn_type'));
            if (hiddenStep && goingBack && entry?.reportKey === key && entry.previousStep === entry.step - 1) {
                history.replaceState({ ...entry, skippedOnBack: true }, '');
                history.back();
                return;
            }
            if (hiddenStep && !goingBack && entry?.skippedOnBack) {
                history.forward();
                return;
            }
            const expected = pendingBack.current;
            pendingBack.current = null;
            const previous = steps.findIndex((item) => item.id === expected);
            const addressed = addressedStep(steps, lastReachable);
            const linearBack = goingBack && entry?.reportKey === key && !editing && !entry.editing;
            const reachable = previous >= 0 ? previous : linearBack && addressed < step - 1 ? step - 1 : addressed;
            if (hiddenStep && !goingBack) {
                replaceStep(lastReachable, false);
                return;
            }
            setStep(reachable);
            setEditing(Boolean(entry?.reportKey === key && entry.editing));
            setError('');
            history.replaceState(entry, '', stepUrl(steps, reachable));
        }
        window.addEventListener('popstate', restore);
        return () => window.removeEventListener('popstate', restore);
    }, [key, lastReachable, reviewStep, saved, step, editing, steps]);
    function navigate(target: number, edit: boolean) {
        history.pushState(
            {
                reportKey: key,
                position: ++historyPosition.current,
                step: target,
                editing: edit,
                review: target === reviewStep,
                previousStep: step,
                fromReview: edit && step === reviewStep,
            },
            '',
            stepUrl(steps, target),
        );
        setStep(target);
        setEditing(edit);
        setError('');
    }
    function replaceStep(target: number, edit: boolean, fromReview = false) {
        history.replaceState(
            {
                reportKey: key,
                position: historyPosition.current,
                step: target,
                editing: edit,
                review: target === reviewStep,
                fromReview,
            },
            '',
            stepUrl(steps, target),
        );
        setStep(target);
        setEditing(edit);
        setError('');
    }
    function previousQuestion() {
        if (pendingBack.current !== null) return;
        if (
            history.state?.previousStep === step - 1 ||
            (step === reviewStep && history.state?.previousStep === questions.length - 1)
        ) {
            pendingBack.current = steps[step - 1].id;
            history.back();
        } else replaceStep(step - 1, false);
    }
    function next() {
        if (!complete(q.id)) {
            setError(
                q.id === 'company' && answers.company === 'Another company'
                    ? 'Enter the company name.'
                    : 'Choose an answer to continue.',
            );
            return;
        }
        if (!editing) navigate(step + 1, false);
        else if (firstMissing >= 0) replaceStep(firstMissing, true, history.state?.fromReview);
        else if (history.state?.fromReview) history.back();
        else replaceStep(reviewStep, false);
    }
    async function submit() {
        if (busy || !token) return;
        setBusy(true);
        setError('');
        try {
            const response = await fetch('/reports', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
                body: JSON.stringify({
                    submission_key: key,
                    answers: submissionAnswers(answers),
                    'cf-turnstile-response': token,
                }),
            });
            if (response.status === 429) {
                setWaitSeconds(Number(response.headers.get('Retry-After')) || 1);
                return;
            }
            if (response.status === 403) {
                setError('Complete human verification again to submit your report.');
                return;
            }
            if (!response.ok) throw new Error();
            setSaved(true);
        } catch {
            setError('Your submission could not be confirmed. Your answers are still here. Try again.');
        } finally {
            setToken('');
            setVerificationAttempt((attempt) => attempt + 1);
            setBusy(false);
        }
    }
    function display(id: string) {
        const v = answers[id];
        const labels: Record<string, string> | undefined = questions.find((item) => item.id === id)?.choiceLabels;
        if (typeof v === 'string' && labels?.[v]) return labels[v];
        if (id === 'incident_month' && typeof v === 'string')
            return new Intl.DateTimeFormat('en', { month: 'long', year: 'numeric', timeZone: 'UTC' }).format(
                new Date(v + '-01T00:00:00Z'),
            );
        if (id === 'company' && v === 'Another company') return String(answers.company_name);
        const label = (s: string) => countryNames.get(s) ?? s;
        return (Array.isArray(v) ? v : [v]).map(label).join(', ');
    }
    if (waitSeconds) return <WaitNotice seconds={waitSeconds} onReady={resume} />;
    if (saved)
        return (
            <>
                <StepHeading ref={title}>Report received</StepHeading>
                <p>Your responses have been saved. Thank you for contributing to the research.</p>
                <a href="/">Return to TheyBanned.Me</a>
            </>
        );
    if (!q) {
        const sections: Record<string, Record<string, string>> = { ...reviewSections };
        if (verificationRequired(answers.action)) {
            sections.Verification = {
                document_submitted: 'Identity document submitted',
                document_type_1: 'Document type',
                document_country_1: 'Issuing country',
            };
        }
        return (
            <div className="report-review">
                <StepHeading ref={title}>Review your report</StepHeading>
                <p className="mt-0 text-muted">Check your answers before submitting.</p>
                {storageNotice}
                {Object.entries(sections).map(([section, fields]) => (
                    <section className="mt-8" key={section}>
                        <h2 className="border-b-2 border-line pb-2 text-xl font-semibold tracking-tight">{section}</h2>
                        <dl>
                            {Object.entries(fields).map(([id, label]) => {
                                const index = steps.findIndex((item) => item.id === id);
                                if (index < 0) return null;
                                return (
                                    <div
                                        className="relative border-b border-line py-2 pr-14 sm:grid sm:grid-cols-3 sm:items-baseline sm:gap-4 sm:py-1 sm:pr-0"
                                        key={id}
                                    >
                                        <dt className="text-sm text-muted">{label}</dt>
                                        <dd className="flex items-baseline justify-between gap-3 font-semibold wrap-anywhere sm:col-span-2">
                                            <span>{display(id)}</span>
                                            <button
                                                type="button"
                                                className="min-h-11 min-w-11 rounded-md text-sm font-medium text-primary underline underline-offset-3 hover:bg-wash max-sm:absolute max-sm:top-1/2 max-sm:right-0 max-sm:-translate-y-1/2"
                                                id={'edit-' + id}
                                                disabled={busy}
                                                aria-label={'Edit ' + label.toLowerCase()}
                                                onClick={() => {
                                                    editedField.current = id;
                                                    navigate(index, true);
                                                }}
                                            >
                                                Edit
                                            </button>
                                        </dd>
                                    </div>
                                );
                            })}
                        </dl>
                    </section>
                ))}
                {error && <p role="alert">{error}</p>}
                <nav
                    className="mx-auto mt-6 grid w-full max-w-[300px] gap-3 grid-cols-[auto_1fr]"
                    aria-label="Report actions"
                >
                    <button className="back" disabled={busy} onClick={previousQuestion}>
                        Back
                    </button>
                    <div className="col-span-full row-start-1 text-center [&>div]:leading-none">
                        <HumanVerification
                            key={verificationAttempt}
                            siteKey={root.dataset.turnstileSiteKey ?? ''}
                            onToken={setToken}
                        />
                    </div>
                    <button className="primary" disabled={busy || !token} onClick={submit}>
                        {busy ? 'Submitting…' : 'Submit report'}
                    </button>
                </nav>
            </div>
        );
    }
    return (
        <form
            onSubmit={(e) => {
                e.preventDefault();
                next();
            }}
        >
            <small className="text-sm text-muted">Account incident · Question {step + 1}</small>
            {storageNotice}
            <progress aria-label="Questionnaire progress" value={step + 1} max={steps.length + (answers.vpn ? 0 : 2)} />
            <StepHeading id="question" ref={title}>
                {q.question}
            </StepHeading>
            {hints[q.id] && <p className="text-muted">{hints[q.id]}</p>}
            {q.id.startsWith('document_country_') && (
                <p className="text-muted">{answers[q.id.replace('country', 'type')]}</p>
            )}
            {q.maxSelections && (
                <p className="text-muted">Choose up to {q.maxSelections}. To change a choice, uncheck it first.</p>
            )}
            <div role="group" aria-labelledby="question" key={q.id}>
                {q.choices?.map((label) => {
                    if (q.id === 'access' || q.maxSelections) {
                        const selected = Array.isArray(value) ? value : [];
                        return (
                            <ChoiceRow
                                key={label}
                                label={label}
                                type="checkbox"
                                checked={selected.includes(label)}
                                disabled={
                                    q.maxSelections !== undefined &&
                                    selected.length >= q.maxSelections &&
                                    !selected.includes(label)
                                }
                                onChange={(e) =>
                                    update(
                                        q.id,
                                        e.target.checked
                                            ? [...selected, label]
                                            : selected.filter((item) => item !== label),
                                    )
                                }
                            />
                        );
                    }
                    const reason = q.id === 'reason';
                    const labels: Record<string, string> | undefined = q.choiceLabels;
                    return (
                        <ChoiceRow
                            key={label}
                            label={labels?.[label] ?? label}
                            type="radio"
                            name={q.id}
                            checked={(reason ? value[0] : value) === label}
                            onChange={() => update(q.id, reason ? [label] : label)}
                        />
                    );
                })}
                {q.id === 'company' && value === 'Another company' && (
                    <InputField
                        label="Company name"
                        maxLength={120}
                        value={answers.company_name ?? ''}
                        onChange={(e) => update('company_name', e.target.value)}
                    />
                )}
                {q.kind === 'count' && (
                    <InputField
                        label="Number of incidents"
                        type="number"
                        inputMode="numeric"
                        required
                        min={1}
                        max={Number.MAX_SAFE_INTEGER}
                        step={1}
                        value={value}
                        onChange={(e) => update(q.id, e.target.value)}
                    />
                )}
                {q.kind === 'month' && (
                    <InputField
                        label="Month and year"
                        type="month"
                        required
                        max={new Date().toISOString().slice(0, 7)}
                        value={value}
                        onChange={(e) => update(q.id, e.target.value)}
                    />
                )}
                {q.kind === 'location' && (
                    <>
                        {[
                            ['same', 'Same as my country of residence (' + display('residence') + ')'],
                            ['different', 'Another country or territory'],
                        ].map(([mode, label]) => (
                            <ChoiceRow
                                key={mode}
                                label={label}
                                type="radio"
                                name={q.id}
                                checked={locationMode === mode}
                                onChange={() => {
                                    setLocationMode(mode);
                                    update(q.id, mode === 'same' ? answers.residence : '');
                                }}
                            />
                        ))}
                    </>
                )}
                {(q.kind === 'country' ||
                    q.kind === 'countries' ||
                    (q.kind === 'location' && locationMode === 'different')) && (
                    <CountryPicker multiple={q.kind === 'countries'} value={value} change={(v) => update(q.id, v)} />
                )}
            </div>
            {error && <p role="alert">{error}</p>}
            <nav className="mt-6 flex gap-3">
                {!editing && step > 0 && (
                    <button type="button" className="back" onClick={previousQuestion}>
                        Back
                    </button>
                )}
                <button className="primary">
                    {editing && steps.every((item) => item.id === q.id || complete(item.id))
                        ? 'Save and return to review'
                        : !editing && step === steps.length - 1
                          ? 'Review answers'
                          : 'Continue'}
                </button>
            </nav>
        </form>
    );
}

if (root) createRoot(root).render(<Report />);
else {
    const main = document.querySelector<HTMLElement>('[data-wait-seconds]');
    const seconds = Number(main?.dataset.waitSeconds);
    if (seconds > 0 && main)
        createRoot(main).render(<WaitNotice seconds={seconds} onReady={() => location.reload()} />);
}
