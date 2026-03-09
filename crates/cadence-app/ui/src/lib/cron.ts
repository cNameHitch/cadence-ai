// ─── Cron Parsing Utilities ────────────────────────────────────────────────────

const DAY_NAMES = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

/**
 * Convert a 5-field cron expression to a human-readable string.
 */
export function parseCronHuman(cron: string): string {
  const parts = cron.split(" ");
  if (parts.length !== 5) return cron;
  const [min, hour, dom, , dow] = parts;

  if (min.startsWith("*/")) return `Every ${min.slice(2)}m`;
  if (dom !== "*") return `Day ${dom} at ${hour}:${min.padStart(2, "0")}`;
  if (dow === "1-5") return `Weekdays ${hour}:${min.padStart(2, "0")}`;
  if (dow !== "*") {
    const dayName = DAY_NAMES[parseInt(dow)] || dow;
    return `${dayName} ${hour}:${min.padStart(2, "0")}`;
  }
  if (hour.startsWith("*/")) return `Every ${hour.slice(2)}h`;
  if (hour === "*") return `Hourly :${min.padStart(2, "0")}`;
  return `Daily ${hour}:${min.padStart(2, "0")}`;
}

/**
 * Calculate the next run time for a cron expression.
 * Brute-force iterates minute by minute (up to ~33 hours).
 */
export function getNextRun(cron: string): Date | null {
  const d = new Date();
  d.setSeconds(0);
  d.setMilliseconds(0);

  for (let i = 0; i < 2000; i++) {
    d.setMinutes(d.getMinutes() + 1);
    const parts = cron.split(" ");
    const [mn, hr, dom, , dow] = parts;

    const mM =
      mn === "*" ||
      (mn.startsWith("*/")
        ? d.getMinutes() % parseInt(mn.slice(2)) === 0
        : d.getMinutes() === parseInt(mn));
    const mH =
      hr === "*" ||
      (hr.startsWith("*/")
        ? d.getHours() % parseInt(hr.slice(2)) === 0
        : d.getHours() === parseInt(hr));
    const mD = dom === "*" || d.getDate() === parseInt(dom);
    const mW =
      dow === "*" ||
      (dow.includes("-")
        ? d.getDay() >= parseInt(dow.split("-")[0]) &&
          d.getDay() <= parseInt(dow.split("-")[1])
        : d.getDay() === parseInt(dow));

    if (mM && mH && mD && mW) return d;
  }
  return null;
}

/**
 * Format a future Date as a relative time string (e.g., "3h 20m").
 */
export function relTime(date: Date | null): string {
  if (!date) return "\u2014";
  const diff = date.getTime() - Date.now();
  const mins = Math.floor(diff / 60000);
  if (mins < 0) return "now";
  if (mins < 60) return `${mins}m`;
  const hrs = Math.floor(mins / 60);
  if (hrs < 24) return `${hrs}h ${mins % 60}m`;
  return `${Math.floor(hrs / 24)}d`;
}

/**
 * Format a past timestamp as a relative time string (e.g., "2h ago").
 */
export function timeAgo(ts: number): string {
  const diff = Date.now() - ts;
  const mins = Math.floor(diff / 60000);
  if (mins < 1) return "just now";
  if (mins < 60) return `${mins}m ago`;
  const hrs = Math.floor(diff / 3600000);
  if (hrs < 24) return `${hrs}h ago`;
  return `${Math.floor(diff / 86400000)}d ago`;
}
