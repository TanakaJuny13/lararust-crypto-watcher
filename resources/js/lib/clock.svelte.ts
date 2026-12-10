/** The current time, updated often enough to keep "2 min ago" labels honest. */
export function useClock(interval = 15_000) {
    let now = $state(Date.now());

    $effect(() => {
        const timer = setInterval(() => (now = Date.now()), interval);

        return () => clearInterval(timer);
    });

    return {
        get now() {
            return now;
        },
    };
}
