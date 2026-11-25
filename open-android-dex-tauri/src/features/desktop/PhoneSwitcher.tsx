import type { Battery, DeviceInfo, PmosPhone } from "../../lib/types";
import { Icon } from "../../ui/Icon";
import { Menu, MenuItem } from "../../ui/kit";
import { BatteryBadge, batteryTitle } from "../battery/BatteryBadge";
import { deviceName, readyPhones, routeName, samePhone } from "./model";

/**
 * The phone in use, in the titlebar, with its battery: the one the Desktop page
 * offers to open and the Apps and Photos pages show (App's readyDevice), or the
 * postmarketOS phone on the cable, whose apps the Apps page then shows. With a
 * choice, two phones or more, it is a menu — every phone in it with its own
 * battery — and on every page, so the one in front always says which phone it
 * is about. With one phone it is only the phone's name and battery.
 */
export function PhoneSwitcher({
  devices,
  current,
  onChoose,
  pmos,
  pmosChosen,
  onChoosePmos,
  batteries,
}: {
  devices: DeviceInfo[];
  /** The Android phone in use; none while the postmarketOS phone is. */
  current?: DeviceInfo;
  onChoose: (d: DeviceInfo) => void;
  /** The postmarketOS phone on the cable, when it can be used: signed in to, its SSH answering. */
  pmos?: PmosPhone;
  pmosChosen: boolean;
  onChoosePmos: () => void;
  /** Each phone's battery, by the serial it is listed under. */
  batteries: Record<string, Battery>;
}) {
  const phones = readyPhones(devices);
  const pmosName = pmos?.name || "postmarketOS phone";
  const name = pmosChosen ? pmosName : current ? deviceName(current) : "";
  if (!name) return null;
  // The phone in use as readyPhones lists it: the same phone on the cable and on Wi-Fi is one.
  const listed = !pmosChosen && current ? phones.find((p) => samePhone(p, current)) : undefined;
  const battery = listed ? batteries[listed.serial] : undefined;

  if (phones.length + (pmos ? 1 : 0) < 2) {
    return (
      <div className="phone-pill" title={battery ? `${name} · ${batteryTitle(battery)}` : name}>
        <Icon name="phone" size={14} className="shrink-0" />
        <span className="truncate">{name}</span>
        <BatteryBadge battery={battery} />
      </div>
    );
  }

  return (
    <Menu
      label="Phones"
      align="left"
      trigger={({ open, toggle, ref }) => (
        // min-w-0: in a narrow window the name shortens with "…" short of the tabs; the whole of it on hover.
        <button
          ref={ref}
          className={`btn btn-quiet btn-sm min-w-0 max-w-[280px] ${open ? "!bg-[var(--surface-3)] !text-[var(--ink-1)]" : ""}`}
          onClick={toggle}
          aria-haspopup="menu"
          aria-expanded={open}
          aria-label={`Phone in use: ${name}`}
          title={battery ? `${name} · ${batteryTitle(battery)}` : name}
        >
          <Icon name="phone" size={14} className="shrink-0" />
          <span className="truncate">{name}</span>
          <BatteryBadge battery={battery} />
          <Icon name="chevronDown" size={13} className="shrink-0" />
        </button>
      )}
    >
      {(close) => (
        <>
          <p className="menu-label">Use this phone</p>
          {phones.map((d) => (
            <MenuItem
              key={d.serial}
              icon="phone"
              aside={<BatteryBadge battery={batteries[d.serial]} />}
              hint={routeName(d)}
              checked={!pmosChosen && !!current && samePhone(d, current)}
              onSelect={() => {
                close();
                onChoose(d);
              }}
            >
              {deviceName(d)}
            </MenuItem>
          ))}
          {pmos && (
            <MenuItem
              icon="phone"
              hint="postmarketOS"
              checked={pmosChosen}
              onSelect={() => {
                close();
                onChoosePmos();
              }}
            >
              {pmosName}
            </MenuItem>
          )}
        </>
      )}
    </Menu>
  );
}
