import type { ReactNode } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Icon, type IconName } from "./Icon";
import { Segmented } from "./kit";

export type Tab = "desktop" | "apps" | "photos";

/**
 * The window's top strip: the app's name, the switch between the things it
 * does, and the help menu.
 *
 * `deep` walks into the children, which keeps the whole band draggable;
 * buttons still short-circuit the walk, so everything in it stays clickable.
 */
export function TitleBar({
  tab,
  onTab,
  menu,
  phone,
  notifications,
  desktopBusy,
}: {
  tab: Tab;
  onTab: (t: Tab) => void;
  menu: ReactNode;
  /** Which phone the tabs are about, when there is more than one (PhoneSwitcher): on every tab, since they all follow it. */
  phone?: ReactNode;
  /** The phone's notifications' bell, beside the help menu: on every tab, since they are. */
  notifications?: ReactNode;
  /** A desktop is being set up: said on its tab, for someone looking at the other one. */
  desktopBusy?: boolean;
}) {
  const win = getCurrentWindow();
  const options: { value: Tab; label: string; icon: IconName; busy?: boolean }[] = [
    { value: "desktop", label: "Desktop", icon: "laptop", busy: desktopBusy && tab !== "desktop" },
    { value: "apps", label: "Apps", icon: "apps" },
    { value: "photos", label: "Photos", icon: "image" },
  ];
  return (
    <header data-tauri-drag-region="deep" className="titlebar">
      <div className="pointer-events-none flex min-w-0 flex-1 items-center gap-2 pl-3">
        <img src="/logo.svg" alt="" width={16} height={16} className="shrink-0" draggable={false} />
        <span className="titlebar-name truncate">BetterPhoneLink</span>
        {phone && <div className="pointer-events-auto flex min-w-0">{phone}</div>}
      </div>
      <Segmented
        label="Sections"
        className="segmented-nav"
        value={tab}
        onChange={onTab}
        options={options}
      />
      <div className="flex flex-1 items-center justify-end gap-1">
        {notifications}
        {menu}
        <div className="ml-1 flex self-stretch">
          <button className="caption-btn" onClick={() => win.minimize()} title="Minimize" aria-label="Minimize">
            <Icon name="minus" size={14} strokeWidth={1.3} />
          </button>
          <button className="caption-btn close" onClick={() => win.close()} title="Close" aria-label="Close">
            <Icon name="x" size={14} strokeWidth={1.3} />
          </button>
        </div>
      </div>
    </header>
  );
}
