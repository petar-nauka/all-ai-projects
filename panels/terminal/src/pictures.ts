// A picture for a program, and a file that Windows drops on the page.
import { TauriEvent } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";


/** The same as `LARGEST_PICTURE` in bridge/src/pictures.rs, which has the last word: a larger
 * one is not even sent there. */
export const LARGEST = 20 * 1024 * 1024;


export const isPicture = (path: string) => /\.(png|jpe?g|gif|webp)$/i.test(path);

/** As Windows Terminal gives a dropped file. A path of Windows has no quotes in it. */
export const quoted = (path: string) => (path.includes(" ") ? `"${path}"` : path);

let heard: Promise<unknown> | undefined;

/** Calls `drop` with the paths of the files that Windows drops on this page, and the place of
 * the page. Once is enough for all terminals. */
export function hearDrops(drop: (paths: string[], x: number, y: number) => void) {
  type Dropped = { paths: string[]; position: { x: number; y: number } };
  heard ??= getCurrentWebview()
    .listen<Dropped>(TauriEvent.DRAG_DROP, ({ payload: { paths, position } }) =>
      drop(paths, position.x / devicePixelRatio, position.y / devicePixelRatio),
    )
    // Everything else in a terminal works without it.
    .catch((e) => console.warn("the terminal does not hear a dropped file:", e));
}
