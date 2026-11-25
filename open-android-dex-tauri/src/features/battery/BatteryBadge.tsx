import type { Battery } from "../../lib/types";

const SOURCE: Record<string, string> = {
  ac: "a charger",
  usb: "USB",
  wireless: "a wireless charger",
  dock: "a dock",
};

/** What the battery is doing, in words: "Charging over USB", "Full", "On battery". */
export function batteryState(b: Battery): string {
  const from = b.plugged ? SOURCE[b.plugged] : undefined;
  switch (b.status) {
    case "charging":
      return from ? `Charging from ${from}` : "Charging";
    case "full":
      return "Fully charged";
    case "not-charging":
      return from ? `Plugged into ${from}, not charging` : "Not charging";
    case "discharging":
      return "On battery";
    default:
      return "";
  }
}

/** The whole sentence, for a tooltip: "87% · Charging from USB · 30 °C". */
export function batteryTitle(b: Battery): string {
  const parts = [`${b.level}%`, batteryState(b)];
  if (b.temperature != null) parts.push(`${Math.round(b.temperature)} °C`);
  return parts.filter(Boolean).join(" · ");
}

/**
 * A phone's battery: a horizontal cell filled to its level, a bolt over it while
 * it charges, and the percentage. The fill turns amber at 20% and red at 10% —
 * but only on battery: a phone being charged is not in trouble.
 */
export function BatteryBadge({ battery, showText = true }: { battery?: Battery; showText?: boolean }) {
  if (!battery) return null;
  const { level, status } = battery;
  const plugged = status === "charging" || status === "full" || status === "not-charging";
  const colour =
    status === "charging" || status === "full"
      ? "var(--ok)"
      : !plugged && level <= 10
        ? "var(--bad)"
        : !plugged && level <= 20
          ? "var(--warn)"
          : "currentColor";
  const fill = level > 0 ? Math.max(1.6, (15.4 * level) / 100) : 0;
  return (
    <span
      className="inline-flex shrink-0 items-center gap-1.5 text-[12px] font-medium tabular-nums"
      title={batteryTitle(battery)}
      role="img"
      aria-label={`Battery ${batteryTitle(battery)}`}
    >
      <svg width="22" height="13" viewBox="0 0 24 14" fill="none" aria-hidden="true">
        <rect x="1" y="1.5" width="19.4" height="11" rx="3" stroke="currentColor" strokeOpacity="0.75" strokeWidth="1.3" />
        <path d="M22 5.2v3.6" stroke="currentColor" strokeOpacity="0.6" strokeWidth="1.8" strokeLinecap="round" />
        {fill > 0 && <rect x="2.9" y="3.4" width={fill} height="7.2" rx="1.5" fill={colour} />}
        {(status === "charging" || status === "not-charging") && (
          <path
            d="M11.9 2.6 7.9 7.5h2.6l-.8 3.9 4-5h-2.6z"
            fill="#fff"
            stroke="rgba(0,0,0,0.55)"
            strokeWidth="0.7"
            strokeLinejoin="round"
          />
        )}
      </svg>
      {showText && <span style={{ color: colour === "currentColor" ? undefined : colour }}>{level}%</span>}
    </span>
  );
}
