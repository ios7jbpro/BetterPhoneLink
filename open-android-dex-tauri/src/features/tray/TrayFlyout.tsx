import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { error as logError } from "@tauri-apps/plugin-log";
import type { Battery, TraySummary } from "../../lib/types";
import { Icon } from "../../ui/Icon";
import { BatteryBadge } from "../battery/BatteryBadge";

/**
 * The tray icon's flyout (src-tauri/src/tray.rs): the phone, its battery, the five
 * apps opened most and the last three notifications, and a button for the window.
 * Its own page in a window of its own, kept hidden and shown on a click, so what it
 * lists is asked for again each time it is shown.
 */

/** "now", "5 min", "3 h", "2 d": how long ago, as a notification's own time says it. */
function ago(when: number): string {
  if (!when) return "";
  const s = Math.max(0, (Date.now() - when) / 1000);
  if (s < 60) return "now";
  if (s < 3600) return `${Math.floor(s / 60)} min`;
  if (s < 86400) return `${Math.floor(s / 3600)} h`;
  return `${Math.floor(s / 86400)} d`;
}

export function TrayFlyout() {
  const [summary, setSummary] = useState<TraySummary | null>(null);
  const [battery, setBattery] = useState<Battery | undefined>();

  const refresh = useCallback(() => {
    invoke<TraySummary>("tray_summary")
      .then((s) => {
        setSummary(s);
        if (!s.phone?.serial) {
          setBattery(undefined);
          return;
        }
        invoke<Battery[]>("phone_batteries", { serials: [s.phone.serial] })
          .then((b) => setBattery(b[0]))
          .catch(() => {});
      })
      .catch((e) => logError(`tray: ${String(e)}`));
  }, []);

  useEffect(() => {
    refresh();
    const un = listen("tray:show", refresh);
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") invoke("tray_hide").catch(() => {});
    };
    window.addEventListener("keydown", onKey);
    return () => {
      un.then((f) => f());
      window.removeEventListener("keydown", onKey);
    };
  }, [refresh]);

  const phone = summary?.phone ?? null;
  const fail = (what: string) => (e: unknown) => logError(`tray: ${what}: ${String(e)}`);

  return (
    <div className="tray-root">
      <div className="tray-card card-raised">
        <header className="tray-head">
          <span className="tile tile-accent">
            <Icon name="phone" size={16} />
          </span>
          <div className="min-w-0 flex-1">
            <p className="heading truncate">{phone ? phone.name : "No phone connected"}</p>
            <p className="caption truncate">{phone ? "Connected" : "Plug it in to see its apps here"}</p>
          </div>
          <BatteryBadge battery={battery} />
        </header>

        <section className="tray-section">
          <p className="section-label">Most used</p>
          {summary && summary.apps.length > 0 && phone ? (
            <div className="tray-apps" role="list">
              {summary.apps.map((a) => (
                <button
                  key={a.pkg}
                  role="listitem"
                  className="tray-app"
                  title={a.label}
                  onClick={() => invoke("tray_open_app", { phone: phone.phone, pkg: a.pkg }).catch(fail(a.pkg))}
                >
                  <span className="tray-app-icon">
                    {a.icon ? <img src={a.icon} alt="" draggable={false} /> : <span className="app-icon-blank" />}
                  </span>
                  <span className="tray-app-label">{a.label}</span>
                </button>
              ))}
            </div>
          ) : (
            <p className="caption tray-empty">Apps you open from the Apps tab show up here.</p>
          )}
        </section>

        <section className="tray-section tray-notes">
          <p className="section-label">Recent notifications</p>
          {summary && summary.notifications.length > 0 ? (
            <div className="tray-note-list" role="list">
              {summary.notifications.map((n) => (
                <button
                  key={`${n.phone}|${n.key}`}
                  role="listitem"
                  className="tray-note"
                  onClick={() => invoke("tray_open_notification", { phone: n.phone, key: n.key }).catch(fail(n.pkg))}
                >
                  <span className="tray-note-icon">
                    {n.icon ? <img src={n.icon} alt="" draggable={false} /> : <span className="app-icon-blank" />}
                  </span>
                  <span className="min-w-0 flex-1 text-left">
                    <span className="tray-note-app">
                      <span className="truncate">{summary.phones > 1 && n.phoneName ? `${n.app} · ${n.phoneName}` : n.app}</span>
                      <span className="shrink-0">{ago(n.when)}</span>
                    </span>
                    {n.title && <span className="tray-note-title">{n.title}</span>}
                    {n.text && <span className="tray-note-text">{n.text}</span>}
                  </span>
                </button>
              ))}
            </div>
          ) : (
            <p className="caption tray-empty">No notifications right now.</p>
          )}
        </section>

        <footer className="tray-foot">
          <button className="btn btn-primary flex-1" onClick={() => invoke("tray_show_main").catch(fail("show"))}>
            <Icon name="laptop" size={15} />
            Open Open Android DeX
          </button>
        </footer>
      </div>
    </div>
  );
}
