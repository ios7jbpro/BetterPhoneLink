import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { Battery, DeviceInfo } from "../../lib/types";

/** How often the phones are asked: a battery changes slowly, and each look is an adb call. */
const EVERY_MS = 30_000;

/**
 * The batteries of `phones`, by the serial each is listed under, kept fresh while
 * they are there. A phone that does not answer keeps what it last said, until it
 * goes; one that is new is asked at once.
 */
export function useBatteries(phones: DeviceInfo[]): Record<string, Battery> {
  const [batteries, setBatteries] = useState<Record<string, Battery>>({});
  const serials = phones.map((p) => p.serial).sort();
  const key = serials.join("\n");
  const latest = useRef(serials);
  latest.current = serials;

  useEffect(() => {
    if (latest.current.length === 0) {
      setBatteries((b) => (Object.keys(b).length ? {} : b));
      return;
    }
    let live = true;
    const look = () => {
      const asked = latest.current;
      invoke<Battery[]>("phone_batteries", { serials: asked })
        .then((found) => {
          if (!live) return;
          setBatteries((was) => {
            const next: Record<string, Battery> = {};
            for (const s of asked) if (was[s]) next[s] = was[s];
            for (const b of found) next[b.serial] = b;
            return next;
          });
        })
        .catch(() => {});
    };
    look();
    const timer = window.setInterval(look, EVERY_MS);
    // Back at the window after a while: the number it shows is old.
    window.addEventListener("focus", look);
    return () => {
      live = false;
      window.clearInterval(timer);
      window.removeEventListener("focus", look);
    };
  }, [key]);

  return batteries;
}
