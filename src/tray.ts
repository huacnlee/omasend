import { cleanup, computed, effect } from "nsh";
import { Tray, currentWindow } from "nsh/desktop";
import { Omasend, state } from "./state";

export function setupTray() {
  const startup = state().tray;
  if (!startup) return;

  const window = currentWindow();
  let hidden = startup.hidden;
  const show = () => {
    hidden = false;
    window.focus();
  };
  const icon = `data:image/svg+xml,${encodeURIComponent(startup.icon)}`;
  const language = computed(() => state().language);
  effect(() => {
    language();
    Tray.set({
      icon,
      onClick: show,
      menu: [
        { label: Omasend.text("action.show_window"), onSelect: show },
        { label: Omasend.text("action.exit"), onSelect: () => Omasend.exit() },
      ],
    });
  });
  cleanup(() => Tray.set(null));

  window.set({ closeOnPress: false });
  window.on("closePress", () => {
    if (!Omasend.trayHostAvailable()) {
      Omasend.exit();
      return;
    }
    hidden = true;
    window.hide();
  });
  if (hidden) window.hide();

  // Keep the mounted interface and receiver alive while hiding only the window.
  const hasRequest = computed(() => !!state().incoming);
  effect(() => {
    if (hasRequest() && hidden) show();
  });

  // A panel can disappear after startup while the app is still in the tray.
  const checkHost = setInterval(() => {
    if (hidden && !Omasend.trayHostAvailable()) show();
  }, 5000);
  cleanup(() => clearInterval(checkHost));
}
