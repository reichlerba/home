
<script lang="ts">
    import { onMount } from 'svelte';

    const PHOENIX = 'America/Phoenix';
    const AUCKLAND = 'Pacific/Auckland';

    type TimeZone = typeof PHOENIX | typeof AUCKLAND;

    type WallTime = {
        year: number;
        month: number;
        day: number;
        hour: number;
        minute: number;
        second: number;
    };

    type Conversion = {
        timestamp: number;
        date: string;
        time: string;
        zoneName: string;
        utcOffset: string;
        ambiguous: boolean;
    };

    const clockTicks = Array.from({ length: 12 }, (_, i) => i);

    const partsFormatters: Record<TimeZone, Intl.DateTimeFormat> = {
        [PHOENIX]: new Intl.DateTimeFormat('en-US', {
            timeZone: PHOENIX,
            year: 'numeric',
            month: '2-digit',
            day: '2-digit',
            hour: '2-digit',
            minute: '2-digit',
            second: '2-digit',
            hourCycle: 'h23'
        }),
        [AUCKLAND]: new Intl.DateTimeFormat('en-US', {
            timeZone: AUCKLAND,
            year: 'numeric',
            month: '2-digit',
            day: '2-digit',
            hour: '2-digit',
            minute: '2-digit',
            second: '2-digit',
            hourCycle: 'h23'
        })
    };

    const clockTimeFormatters: Record<TimeZone, Intl.DateTimeFormat> = {
        [PHOENIX]: new Intl.DateTimeFormat('en-US', {
            timeZone: PHOENIX,
            hour: '2-digit',
            minute: '2-digit',
            second: '2-digit',
            hourCycle: 'h23',
            timeZoneName: 'short'
        }),
        [AUCKLAND]: new Intl.DateTimeFormat('en-US', {
            timeZone: AUCKLAND,
            hour: '2-digit',
            minute: '2-digit',
            second: '2-digit',
            hourCycle: 'h23',
            timeZoneName: 'short'
        })
    };

    let nowMs = $state<number | null>(null);

    let direction = $state<
        'phoenix-to-auckland' | 'auckland-to-phoenix'
    >('phoenix-to-auckland');

    let inputDateTime = $state('');
    let conversion = $state<Conversion | null>(null);
    let conversionError = $state('');

    let sourceZone = $derived<TimeZone>(
        direction === 'phoenix-to-auckland' ? PHOENIX : AUCKLAND
    );

    let targetZone = $derived<TimeZone>(
        direction === 'phoenix-to-auckland' ? AUCKLAND : PHOENIX
    );

    let sourceLabel = $derived(
        direction === 'phoenix-to-auckland' ? 'Phoenix' : 'Auckland'
    );

    let targetLabel = $derived(
        direction === 'phoenix-to-auckland' ? 'Auckland' : 'Phoenix'
    );

    onMount(() => {
        nowMs = Date.now();

        const interval = window.setInterval(() => {
            nowMs = Date.now();
        }, 1000);

        return () => window.clearInterval(interval);
    });

    function getWallTime(timestamp: number, zone: TimeZone): WallTime {
        const parts = partsFormatters[zone].formatToParts(
            new Date(timestamp)
        );

        function getPart(type: Intl.DateTimeFormatPartTypes): number {
            const value = parts.find((part) => part.type === type)?.value;

            if (value === undefined) {
                throw new Error(`Missing date/time component: ${type}`);
            }

            return Number(value);
        }

        return {
            year: getPart('year'),
            month: getPart('month'),
            day: getPart('day'),
            hour: getPart('hour'),
            minute: getPart('minute'),
            second: getPart('second')
        };
    }

    function getClockAngles(timestamp: number, zone: TimeZone) {
        const time = getWallTime(timestamp, zone);

        const seconds = time.second;
        const minutes = time.minute + seconds / 60;
        const hours = (time.hour % 12) + minutes / 60;

        return {
            hour: hours * 30,
            minute: minutes * 6,
            second: seconds * 6
        };
    }

    function formatClockTime(timestamp: number, zone: TimeZone): string {
        return clockTimeFormatters[zone].format(new Date(timestamp));
    }

    function formatClockDate(timestamp: number, zone: TimeZone): string {
        return new Intl.DateTimeFormat('en-US', {
            timeZone: zone,
            weekday: 'long',
            year: 'numeric',
            month: 'long',
            day: 'numeric'
        }).format(new Date(timestamp));
    }

    /*
     * Returns the UTC offset, in milliseconds, at a particular instant.
     *
     * This is calculated from the actual time-zone rules supplied by the
     * browser's Intl implementation. It is not a hard-coded offset.
     */
    function getUtcOffset(timestamp: number, zone: TimeZone): number {
        const wall = getWallTime(timestamp, zone);

        const representedAsUtc = Date.UTC(
            wall.year,
            wall.month - 1,
            wall.day,
            wall.hour,
            wall.minute,
            wall.second
        );

        const timestampToWholeSecond =
            Math.floor(timestamp / 1000) * 1000;

        return representedAsUtc - timestampToWholeSecond;
    }

    function sameWallTime(a: WallTime, b: WallTime): boolean {
        return (
            a.year === b.year &&
            a.month === b.month &&
            a.day === b.day &&
            a.hour === b.hour &&
            a.minute === b.minute &&
            a.second === b.second
        );
    }

    /*
     * Converts a local wall-clock time into possible UTC instants.
     *
     * This matters because:
     * - A spring DST transition can make a local time nonexistent.
     * - An autumn DST transition can make a local time occur twice.
     *
     * We test the offsets around the requested date, then verify each
     * candidate by formatting it back into the requested time zone.
     */
    function findPossibleInstants(
        wall: WallTime,
        zone: TimeZone
    ): number[] {
        const naiveUtc = Date.UTC(
            wall.year,
            wall.month - 1,
            wall.day,
            wall.hour,
            wall.minute,
            wall.second
        );

        const offsets = new Set<number>();

        for (const hours of [-36, -24, -12, 0, 12, 24, 36]) {
            offsets.add(
                getUtcOffset(
                    naiveUtc + hours * 60 * 60 * 1000,
                    zone
                )
            );
        }

        const candidates = [...offsets]
            .map((offset) => naiveUtc - offset)
            .filter((candidate) =>
                sameWallTime(getWallTime(candidate, zone), wall)
            );

        return [...new Set(candidates)].sort((a, b) => a - b);
    }

    function parseInputDateTime(value: string): WallTime | null {
        const match = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2})$/.exec(
            value
        );

        if (!match) {
            return null;
        }

        const [
            ,
            yearText,
            monthText,
            dayText,
            hourText,
            minuteText
        ] = match;

        const wall: WallTime = {
            year: Number(yearText),
            month: Number(monthText),
            day: Number(dayText),
            hour: Number(hourText),
            minute: Number(minuteText),
            second: 0
        };

        if (
            wall.year < 1900 ||
            wall.month < 1 ||
            wall.month > 12 ||
            wall.day < 1 ||
            wall.day > 31 ||
            wall.hour < 0 ||
            wall.hour > 23 ||
            wall.minute < 0 ||
            wall.minute > 59
        ) {
            return null;
        }

        // Reject impossible calendar dates such as February 30.
        const check = new Date(
            Date.UTC(wall.year, wall.month - 1, wall.day)
        );

        if (
            check.getUTCFullYear() !== wall.year ||
            check.getUTCMonth() !== wall.month - 1 ||
            check.getUTCDate() !== wall.day
        ) {
            return null;
        }

        return wall;
    }

    function formatUtcOffset(offsetMs: number): string {
        const totalMinutes = Math.round(offsetMs / 60000);
        const sign = totalMinutes >= 0 ? '+' : '-';
        const absoluteMinutes = Math.abs(totalMinutes);

        const hours = Math.floor(absoluteMinutes / 60);
        const minutes = absoluteMinutes % 60;

        return `UTC${sign}${String(hours).padStart(2, '0')}:${String(minutes).padStart(2, '0')}`;
    }

    function convertTime(): void {
        conversion = null;
        conversionError = '';

        const wall = parseInputDateTime(inputDateTime);

        if (wall === null) {
            conversionError = 'Enter a valid date and time.';
            return;
        }

        const possibleInstants = findPossibleInstants(
            wall,
            sourceZone
        );

        if (possibleInstants.length === 0) {
            conversionError =
                `That local time does not exist in ${sourceLabel} ` +
                'because the clocks move forward for daylight saving time. ' +
                'Choose a later time.';
            return;
        }

        /*
         * If the clock goes backward, a local time can happen twice.
         * In that case, choose the earlier occurrence and explicitly
         * indicate that choice in the result.
         */
        const timestamp = possibleInstants[0];
        const ambiguous = possibleInstants.length > 1;

        const date = new Intl.DateTimeFormat('en-US', {
            timeZone: targetZone,
            weekday: 'long',
            year: 'numeric',
            month: 'long',
            day: 'numeric'
        }).format(new Date(timestamp));

        const time = new Intl.DateTimeFormat('en-US', {
            timeZone: targetZone,
            hour: '2-digit',
            minute: '2-digit',
            hourCycle: 'h23'
        }).format(new Date(timestamp));

        const zoneName = new Intl.DateTimeFormat('en-US', {
            timeZone: targetZone,
            timeZoneName: 'short'
        })
            .formatToParts(new Date(timestamp))
            .find((part) => part.type === 'timeZoneName')?.value ?? '';

        conversion = {
            timestamp,
            date,
            time,
            zoneName,
            utcOffset: formatUtcOffset(
                getUtcOffset(timestamp, targetZone)
            ),
            ambiguous
        };
    }

    function useCurrentTime(): void {
        if (nowMs === null) {
            return;
        }

        const wall = getWallTime(nowMs, sourceZone);

        inputDateTime =
            `${String(wall.year).padStart(4, '0')}-` +
            `${String(wall.month).padStart(2, '0')}-` +
            `${String(wall.day).padStart(2, '0')}T` +
            `${String(wall.hour).padStart(2, '0')}:` +
            `${String(wall.minute).padStart(2, '0')}`;

        convertTime();
    }
</script>

<svelte:head>
    <title>World Clock | Home</title>
    <meta
        name="description"
        content="Current local times and date conversion between Phoenix and Auckland."
    />
</svelte:head>

<main class="world-clock">
    <header class="page-header">
        <p class="eyebrow">HOME</p>
        <h1>World Clock</h1>
        <p class="subtitle">
            Phoenix, Arizona and Auckland, New Zealand
        </p>
    </header>

    <section class="clock-grid" aria-label="Current local times">
        <article class="clock-card">
            <div class="clock-heading">
                <div>
                    <h2>Phoenix</h2>
                    <p>Arizona, USA</p>
                </div>
                <span class="location-code">PHX</span>
            </div>

            <div class="clock-face-wrapper">
                <div class="clock-face" aria-hidden="true">
                    {#each clockTicks as tick (tick)}
                        <span
                            class="tick"
                            style={`--tick-angle: ${tick * 30}deg`}
                        ></span>
                    {/each}

                    {#if nowMs !== null}
                        {@const angles = getClockAngles(nowMs, PHOENIX)}
                        <span
                            class="clock-hand hour-hand"
                            style={`--hand-angle: ${angles.hour}deg`}
                        ></span>
                        <span
                            class="clock-hand minute-hand"
                            style={`--hand-angle: ${angles.minute}deg`}
                        ></span>
                        <span
                            class="clock-hand second-hand"
                            style={`--hand-angle: ${angles.second}deg`}
                        ></span>
                    {/if}

                    <span class="clock-center"></span>
                </div>
            </div>

            {#if nowMs !== null}
                <time
                    class="digital-time"
                    datetime={new Date(nowMs).toISOString()}
                >
                    {formatClockTime(nowMs, PHOENIX)}
                </time>
                <p class="clock-date">
                    {formatClockDate(nowMs, PHOENIX)}
                </p>
                <p class="clock-zone">Mountain Standard Time · UTC−07:00</p>
            {:else}
                <p class="digital-time">Loading time…</p>
            {/if}
        </article>

        <article class="clock-card">
            <div class="clock-heading">
                <div>
                    <h2>Auckland</h2>
                    <p>New Zealand</p>
                </div>
                <span class="location-code">AKL</span>
            </div>

            <div class="clock-face-wrapper">
                <div class="clock-face" aria-hidden="true">
                    {#each clockTicks as tick (tick)}
                        <span
                            class="tick"
                            style={`--tick-angle: ${tick * 30}deg`}
                        ></span>
                    {/each}

                    {#if nowMs !== null}
                        {@const angles = getClockAngles(nowMs, AUCKLAND)}
                        <span
                            class="clock-hand hour-hand"
                            style={`--hand-angle: ${angles.hour}deg`}
                        ></span>
                        <span
                            class="clock-hand minute-hand"
                            style={`--hand-angle: ${angles.minute}deg`}
                        ></span>
                        <span
                            class="clock-hand second-hand"
                            style={`--hand-angle: ${angles.second}deg`}
                        ></span>
                    {/if}

                    <span class="clock-center"></span>
                </div>
            </div>

            {#if nowMs !== null}
                <time
                    class="digital-time"
                    datetime={new Date(nowMs).toISOString()}
                >
                    {formatClockTime(nowMs, AUCKLAND)}
                </time>
                <p class="clock-date">
                    {formatClockDate(nowMs, AUCKLAND)}
                </p>
                <p class="clock-zone">
                    New Zealand local time ·
                    {formatUtcOffset(getUtcOffset(nowMs, AUCKLAND))}
                </p>
            {:else}
                <p class="digital-time">Loading time…</p>
            {/if}
        </article>
    </section>

    <section class="converter-card">
        <div class="converter-heading">
            <p class="eyebrow">TIME CONVERSION</p>
            <h2>Convert between cities</h2>
            <p>
                Choose a local date and time in one city to see its
                corresponding date and time in the other.
            </p>
        </div>

        <div class="converter-controls">
            <label class="field">
                <span>Convert from</span>
                <select bind:value={direction}>
                    <option value="phoenix-to-auckland">
                        Phoenix → Auckland
                    </option>
                    <option value="auckland-to-phoenix">
                        Auckland → Phoenix
                    </option>
                </select>
            </label>

            <label class="field">
                <span>{sourceLabel} date and time</span>
                <input
                    type="datetime-local"
                    bind:value={inputDateTime}
                />
            </label>

            <div class="converter-buttons">
                <button
                    class="convert-button"
                    type="button"
                    onclick={convertTime}
                >
                    Convert time
                </button>

                <button
                    class="current-button"
                    type="button"
                    onclick={useCurrentTime}
                    disabled={nowMs === null}
                >
                    Use current time
                </button>
            </div>
        </div>

        {#if conversionError}
            <p class="conversion-error" role="alert">
                {conversionError}
            </p>
        {/if}

        {#if conversion}
            <div class="conversion-result" aria-live="polite">
                <p class="result-label">
                    Corresponding time in {targetLabel}
                </p>

                <p class="result-time">
                    {conversion.time}
                    <span>{conversion.zoneName}</span>
                </p>

                <p class="result-date">
                    {conversion.date}
                </p>

                <p class="result-offset">
                    {conversion.utcOffset}
                </p>

                {#if conversion.ambiguous}
                    <p class="conversion-note">
                        This local time occurs twice because of the
                        daylight-saving transition. The earlier
                        occurrence was selected.
                    </p>
                {/if}
            </div>
        {/if}
    </section>

    <footer class="page-footer">
        <p>
            Time-zone offsets and daylight-saving rules are provided
            by your browser's internationalization database.
        </p>
    </footer>
</main>

<style>
    .world-clock {
        width: 100%;
        max-width: 64rem;
        margin: 0 auto;
        padding: 1.5rem 1rem 3rem;
        color: #172033;
    }

    .page-header {
        margin-bottom: 2rem;
    }

    .eyebrow {
        margin: 0 0 0.4rem;
        color: #64748b;
        font-size: 0.72rem;
        font-weight: 750;
        letter-spacing: 0.13em;
    }

    h1 {
        margin: 0;
        font-size: clamp(2rem, 5vw, 2.8rem);
        letter-spacing: -0.045em;
    }

    .subtitle {
        margin: 0.5rem 0 0;
        color: #64748b;
        font-size: 1rem;
    }

    .clock-grid {
        display: grid;
        grid-template-columns: repeat(2, minmax(0, 1fr));
        gap: 1.25rem;
    }

    .clock-card {
        min-width: 0;
        padding: 1.4rem;
        border: 1px solid #e2e8f0;
        border-radius: 1.25rem;
        background: #ffffff;
        box-shadow: 0 8px 24px rgb(15 23 42 / 5%);
        text-align: center;
    }

    .clock-heading {
        display: flex;
        align-items: center;
        justify-content: space-between;
        text-align: left;
    }

    .clock-heading h2 {
        margin: 0;
        font-size: 1.3rem;
        letter-spacing: -0.025em;
    }

    .clock-heading p {
        margin: 0.25rem 0 0;
        color: #64748b;
        font-size: 0.85rem;
    }

    .location-code {
        display: grid;
        width: 2.7rem;
        height: 2.7rem;
        place-items: center;
        border-radius: 0.8rem;
        background: #eff6ff;
        color: #2455a0;
        font-size: 0.75rem;
        font-weight: 800;
        letter-spacing: 0.04em;
    }

    .clock-face-wrapper {
        display: grid;
        place-items: center;
        padding: 1.6rem 0 1.2rem;
    }

    .clock-face {
        position: relative;
        width: min(100%, 16rem);
        aspect-ratio: 1;
        overflow: hidden;
        border: 7px solid #dbe4ef;
        border-radius: 50%;
        background:
            radial-gradient(circle at center, #ffffff 0%, #f8fafc 100%);
        box-shadow:
            inset 0 2px 10px rgb(15 23 42 / 7%),
            0 5px 15px rgb(15 23 42 / 7%);
    }

    .tick {
        position: absolute;
        inset: 0;
        transform: rotate(var(--tick-angle));
    }

    .tick::before {
        position: absolute;
        top: 5%;
        left: 50%;
        width: 3px;
        height: 8px;
        border-radius: 2px;
        background: #94a3b8;
        content: '';
        transform: translateX(-50%);
    }

    .clock-hand {
        position: absolute;
        bottom: 50%;
        left: 50%;
        z-index: 2;
        border-radius: 999px;
        transform: translateX(-50%) rotate(var(--hand-angle));
        transform-origin: center bottom;
    }

    .hour-hand {
        width: 5px;
        height: 25%;
        background: #172033;
    }

    .minute-hand {
        width: 3px;
        height: 35%;
        background: #334155;
    }

    .second-hand {
        z-index: 3;
        width: 2px;
        height: 39%;
        background: #dc5b45;
    }

    .clock-center {
        position: absolute;
        top: 50%;
        left: 50%;
        z-index: 4;
        width: 11px;
        height: 11px;
        border: 2px solid #ffffff;
        border-radius: 50%;
        background: #172033;
        transform: translate(-50%, -50%);
    }

    .digital-time {
        display: block;
        margin: 0;
        font-size: clamp(1.5rem, 4vw, 2rem);
        font-weight: 750;
        font-variant-numeric: tabular-nums;
        letter-spacing: -0.04em;
    }

    .clock-date {
        margin: 0.45rem 0 0;
        color: #475569;
        font-size: 0.9rem;
    }

    .clock-zone {
        margin: 0.5rem 0 0;
        color: #94a3b8;
        font-size: 0.75rem;
    }

    .converter-card {
        margin-top: 1.5rem;
        padding: 1.5rem;
        border: 1px solid #e2e8f0;
        border-radius: 1.25rem;
        background: #ffffff;
        box-shadow: 0 8px 24px rgb(15 23 42 / 5%);
    }

    .converter-heading h2 {
        margin: 0;
        font-size: 1.35rem;
        letter-spacing: -0.025em;
    }

    .converter-heading > p:last-child {
        margin: 0.5rem 0 0;
        color: #64748b;
        font-size: 0.9rem;
        line-height: 1.5;
    }

    .converter-controls {
        display: grid;
        grid-template-columns: 1fr 1fr;
        gap: 1rem;
        margin-top: 1.4rem;
    }

    .field {
        display: flex;
        min-width: 0;
        flex-direction: column;
        gap: 0.45rem;
    }

    .field > span {
        color: #334155;
        font-size: 0.85rem;
        font-weight: 650;
    }

    .field input,
    .field select {
        width: 100%;
        min-width: 0;
        min-height: 2.8rem;
        padding: 0.65rem 0.75rem;
        border: 1px solid #cbd5e1;
        border-radius: 0.65rem;
        background: #ffffff;
        color: #172033;
        font: inherit;
        font-size: 0.9rem;
    }

    .field input:focus,
    .field select:focus {
        border-color: #3976c8;
        outline: 3px solid rgb(57 118 200 / 15%);
    }

    .converter-buttons {
        display: flex;
        grid-column: 1 / -1;
        flex-wrap: wrap;
        gap: 0.65rem;
        align-items: center;
    }

    .convert-button,
    .current-button {
        min-height: 2.7rem;
        padding: 0.65rem 1rem;
        border: 0;
        border-radius: 0.65rem;
        font: inherit;
        font-size: 0.9rem;
        font-weight: 650;
        cursor: pointer;
    }

    .convert-button {
        background: #2455a0;
        color: #ffffff;
    }

    .convert-button:hover {
        background: #1d4686;
    }

    .current-button {
        border: 1px solid #cbd5e1;
        background: #f8fafc;
        color: #334155;
    }

    .current-button:hover:not(:disabled) {
        background: #eef2f7;
    }

    button:disabled {
        cursor: not-allowed;
        opacity: 0.55;
    }

    .conversion-result {
        margin-top: 1.5rem;
        padding: 1.2rem;
        border: 1px solid #bfcee2;
        border-radius: 0.9rem;
        background: #f5f8fc;
    }

    .result-label {
        margin: 0;
        color: #475569;
        font-size: 0.85rem;
        font-weight: 650;
    }

    .result-time {
        margin: 0.5rem 0 0;
        color: #173e78;
        font-size: clamp(2rem, 6vw, 2.7rem);
        font-weight: 800;
        font-variant-numeric: tabular-nums;
        letter-spacing: -0.05em;
    }

    .result-time span {
        color: #64748b;
        font-size: 0.9rem;
        font-weight: 600;
        letter-spacing: 0;
    }

    .result-date {
        margin: 0.35rem 0 0;
        color: #334155;
        font-size: 1rem;
    }

    .result-offset {
        margin: 0.5rem 0 0;
        color: #64748b;
        font-size: 0.8rem;
    }

    .conversion-error {
        margin: 1rem 0 0;
        padding: 0.8rem 1rem;
        border: 1px solid #fecaca;
        border-radius: 0.65rem;
        background: #fff7f7;
        color: #991b1b;
        font-size: 0.9rem;
        line-height: 1.5;
    }

    .conversion-note {
        margin: 0.8rem 0 0;
        color: #805b1b;
        font-size: 0.85rem;
        line-height: 1.5;
    }

    .page-footer {
        margin-top: 1.5rem;
        color: #94a3b8;
        font-size: 0.75rem;
        line-height: 1.5;
        text-align: center;
    }

    
    @media (max-width: 600px) {
        /* Keep the entire page compact on phone screens. */
        .world-clock {
            padding: 0.65rem 0.6rem 0.8rem;
        }

        .page-header {
            margin-bottom: 0.65rem;
        }

        .eyebrow {
            margin-bottom: 0.2rem;
            font-size: 0.62rem;
        }

        h1 {
            font-size: 1.55rem;
        }

        .subtitle {
            margin-top: 0.2rem;
            font-size: 0.78rem;
        }

        /* Always show both clocks next to each other. */
        .clock-grid {
            grid-template-columns: repeat(2, minmax(0, 1fr));
            gap: 0.5rem;
        }

        .clock-card {
            padding: 0.65rem 0.45rem 0.7rem;
            border-radius: 0.85rem;
        }

        .clock-heading {
            gap: 0.2rem;
        }

        .clock-heading h2 {
            font-size: 1.05rem;
        }

        .clock-heading p {
            margin-top: 0.1rem;
            font-size: 0.68rem;
        }

        .location-code {
            width: 2rem;
            height: 2rem;
            flex-shrink: 0;
            border-radius: 0.55rem;
            font-size: 0.65rem;
        }

        /* Much smaller analog clock faces. */
        .clock-face-wrapper {
            padding: 0.55rem 0 0.45rem;
        }

        .clock-face {
            width: clamp(5.5rem, 30vw, 7.5rem);
            max-width: 100%;
            border-width: 4px;
        }

        .tick::before {
            width: 2px;
            height: 5px;
        }

        .clock-center {
            width: 8px;
            height: 8px;
        }

        .hour-hand {
            width: 4px;
        }

        .minute-hand {
            width: 2.5px;
        }

        .second-hand {
            width: 1.5px;
        }

        .digital-time {
            font-size: clamp(0.95rem, 4.2vw, 1.25rem);
            letter-spacing: -0.035em;
        }

        .clock-date {
            margin-top: 0.2rem;
            font-size: 0.68rem;
            line-height: 1.3;
        }

        .clock-zone {
            margin-top: 0.2rem;
            font-size: 0.62rem;
            line-height: 1.3;
        }

        /* Compact time converter. */
        .converter-card {
            margin-top: 0.65rem;
            padding: 0.8rem;
            border-radius: 0.85rem;
        }

        .converter-heading h2 {
            font-size: 1.05rem;
        }

        .converter-heading > p:last-child {
            margin-top: 0.25rem;
            font-size: 0.72rem;
            line-height: 1.35;
        }

        .converter-controls {
            grid-template-columns: minmax(0, 1fr) minmax(0, 1.2fr);
            gap: 0.5rem;
            margin-top: 0.65rem;
        }

        .field {
            gap: 0.25rem;
        }

        .field > span {
            font-size: 0.7rem;
        }

        .field input,
        .field select {
            min-height: 2.3rem;
            padding: 0.4rem;
            border-radius: 0.5rem;
            font-size: 0.72rem;
        }

        .converter-buttons {
            gap: 0.4rem;
        }

        .convert-button,
        .current-button {
            flex: 1;
            min-height: 2.25rem;
            padding: 0.45rem 0.5rem;
            border-radius: 0.5rem;
            font-size: 0.75rem;
        }

        .conversion-result {
            margin-top: 0.7rem;
            padding: 0.75rem;
        }

        .result-label {
            font-size: 0.75rem;
        }

        .result-time {
            margin-top: 0.3rem;
            font-size: 1.7rem;
        }

        .result-time span {
            font-size: 0.75rem;
        }

        .result-date {
            margin-top: 0.2rem;
            font-size: 0.85rem;
        }

        .result-offset {
            margin-top: 0.25rem;
            font-size: 0.7rem;
        }

        .conversion-error,
        .conversion-note {
            font-size: 0.75rem;
        }

        .page-footer {
            margin-top: 0.6rem;
            font-size: 0.65rem;
        }
    }
</style>
