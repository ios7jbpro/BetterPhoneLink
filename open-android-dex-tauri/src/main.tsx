import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { GameEditor } from "./features/game/GameEditor";
import { TrayFlyout } from "./features/tray/TrayFlyout";
import "./index.css";

// A game's controls editor, with its window's id (apps/game/editor.rs).
const game = new URLSearchParams(window.location.hash.slice(1)).get("game");
// The tray icon's flyout (tray.rs): a transparent window, so the page draws no background of its own.
const tray = new URLSearchParams(window.location.hash.slice(1)).get("tray");
if (tray) document.documentElement.classList.add("tray");

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    {tray ? <TrayFlyout /> : game ? <GameEditor id={game} /> : <App />}
  </React.StrictMode>,
);
