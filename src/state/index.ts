// The app's state lives in Rust (ext/omasend's `Omasend` module); this keeps
// one signal with its latest snapshot, refreshed on every change.
import { signal } from "nsh";
import { Application } from "nsh/desktop";
import { Omasend } from "omasend/native";

export { Omasend };

// Rust's state is only reachable while components run, so the signal starts
// on first read (from App), not when this file loads.
type Snapshot = ReturnType<typeof Omasend.snapshot>;
let snapshot: { (): Snapshot; set(value: Snapshot): void } | undefined;

/** The latest snapshot; reading it subscribes. */
export function state(): Snapshot {
  if (!snapshot) {
    const current = signal(Omasend.snapshot());
    Omasend.onChange(() => {
      const next = Omasend.snapshot();
      current.set(next);
      // Rust cannot reach the core's quit from a module call; it asks here.
      if (next.quit) Application.quit();
    });
    snapshot = current;
  }
  return snapshot();
}

/** The text for `key` in the interface language; reading it subscribes. */
export function t(key: string): string {
  state().language;
  return Omasend.text(key);
}

/** An application error in the interface language; reading it subscribes. */
export function errorText(raw: string): string {
  state().language;
  return Omasend.errorText(raw);
}

/** A failed transfer's error in the interface language; reading it subscribes. */
export function transferErrorText(raw: string): string {
  state().language;
  return Omasend.transferErrorText(raw);
}

/** A byte count as people read it: 1.2 MB. */
export function sizeLabel(bytes: number): string {
  const units = ["B", "KB", "MB", "GB", "TB"];
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  if (unit === 0) return `${bytes} B`;
  // Portuguese writes the decimal separator as a comma: 1,2 MB.
  const number = value.toFixed(1);
  return `${state().language === "pt-BR" ? number.replace(".", ",") : number} ${units[unit]}`;
}
