// Copying text. NSH's `Clipboard` writes through the engine, on every
// platform. Rust's `set_clipboard_text` needs the core and panics when called
// from an `omasend/native` function, which runs outside it.
import { Clipboard } from "nsh";
import { toast } from "./ui";
import { t } from "./state";

/** Puts `text` on the clipboard and says whether it worked. */
export async function copyText(text: string) {
  const result = await Clipboard.writeText(text).catch(() => "failed");
  if (result === "failed") toast({ title: t("error.copy_failed"), kind: "error" });
  else toast({ title: t("status.copied"), kind: "success" });
}
