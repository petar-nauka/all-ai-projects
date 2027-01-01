import { tenth, W } from "./words.ts";

export const nameOf = (path: string) => path.slice(path.lastIndexOf("/") + 1);
export const parentOf = (path: string) => path.slice(0, Math.max(0, path.lastIndexOf("/")));
export const join = (folder: string, name: string) => (folder ? `${folder}/${name}` : name);

/** The name without its extension, and the extension with its dot. */
export function split(name: string): [string, string] {
  const dot = name.lastIndexOf(".");
  return dot > 0 ? [name.slice(0, dot), name.slice(dot)] : [name, ""];
}

/** The path after `from` was renamed to `to`; the same path if it does not lie there. */
export function moved(path: string, from: string, to: string) {
  if (path === from) return to;
  return path.startsWith(`${from}/`) ? to + path.slice(from.length) : path;
}

/** Whether `path` is `folder` or lies in it. */
export const within = (path: string, folder: string) => path === folder || path.startsWith(`${folder}/`);

export function size(bytes: number) {
  if (bytes < 1024) return W.bytes(bytes);
  return bytes < 1024 * 1024 ? `${tenth(bytes / 1024)} KB` : `${tenth(bytes / 1024 / 1024)} MB`;
}

// By the name: what is asked of the Rust side to show. What it is, the Rust side says.
export const isPicture = (path: string) => /\.(png|jpe?g|jfif|gif|webp|bmp|ico|avif)$/i.test(path);
export const isDrawing = (path: string) => /\.svg$/i.test(path);
export const isPage = (path: string) => /\.html?$/i.test(path);
