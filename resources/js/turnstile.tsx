import { useEffect, useRef, useState } from 'react';

type Turnstile = {
    render(
        element: HTMLElement,
        options: {
            sitekey: string;
            action: string;
            size: 'compact' | 'normal';
            callback: (token: string) => void;
            'expired-callback': () => void;
            'error-callback': () => void;
        },
    ): string;
    remove(id: string): void;
};

let loading: Promise<Turnstile> | undefined;

function loadWidget() {
    return (loading ??= new Promise<Turnstile>((resolve, reject) => {
        const script = document.createElement('script');
        const browser = window as Window & { turnstile?: Turnstile; reportTurnstileReady?: () => void };
        browser.reportTurnstileReady = () => {
            delete browser.reportTurnstileReady;
            if (browser.turnstile) resolve(browser.turnstile);
            else reject();
        };
        script.src =
            'https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit&onload=reportTurnstileReady';
        script.onerror = () => {
            delete browser.reportTurnstileReady;
            script.remove();
            reject();
        };
        document.head.append(script);
    }).catch((error) => {
        loading = undefined;
        throw error;
    }));
}

export function HumanVerification({ siteKey, onToken }: { siteKey: string; onToken: (token: string) => void }) {
    const container = useRef<HTMLDivElement>(null);
    const [failed, setFailed] = useState(false);
    const [attempt, setAttempt] = useState(0);
    useEffect(() => {
        if (!siteKey) return;
        let active = true;
        let remove: (() => void) | undefined;
        function fail() {
            if (active) {
                onToken('');
                setFailed(true);
            }
        }
        loadWidget()
            .then((api) => {
                if (!active || !container.current) return;
                const id = api.render(container.current, {
                    sitekey: siteKey,
                    action: 'submit_report',
                    size: container.current.clientWidth < 300 ? 'compact' : 'normal',
                    callback: (token) => {
                        if (active) {
                            setFailed(false);
                            onToken(token);
                        }
                    },
                    'expired-callback': () => active && onToken(''),
                    'error-callback': fail,
                });
                remove = () => api.remove(id);
            })
            .catch(fail);
        return () => {
            active = false;
            remove?.();
            onToken('');
        };
    }, [siteKey, onToken, attempt]);
    return (
        <>
            <div ref={container} />
            {(!siteKey || failed) && (
                <p role="alert">
                    Human verification is unavailable.{' '}
                    {siteKey && (
                        <button
                            type="button"
                            onClick={() => {
                                setFailed(false);
                                setAttempt(attempt + 1);
                            }}
                        >
                            Try again
                        </button>
                    )}
                </p>
            )}
        </>
    );
}
