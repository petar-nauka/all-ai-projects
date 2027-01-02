// The commands of the Rust side (bridge/src/lib.rs), with its forms (bridge/src/desk.rs).
import { invoke } from "@tauri-apps/api/core";

export type Tick = { number: number; folder: string };
export type Project = Tick & { name: string };
/** What the list tells of a secret. The value is not here. `all`: for every project, those that come
 * later too; then there are no ticks. `address` and `note`: what the sessions are told of it. */
export type Secret = { number: number; name: string; address: string; note: string; all: boolean; projects: Tick[]; ask: boolean; changed: number; valueSince: number; accounts: string[] };
/** `stays`: so many keys are used by sessions after the lock too. */
export type Lock = { state: "off" } | { state: "locked" | "open"; stays: number };
/** `withWindows`: it locks when Windows is locked and at sleep. */
export type Page = { secrets: Secret[]; projects: Project[]; longestName: number; longestNote: number; lock: Lock; withWindows: boolean; hello: boolean; shortestPassword: number };
/** Without `new` the lock is switched off, and without `old` there was none. `hello`: Windows Hello in place
 * of `old`, which he has forgotten. */
export type Passwords = { old: string | null; new: string | null; again: string | null; hello: boolean };
/** `value: null` leaves the old one. */
export type Draft = { name: string; address: string; note: string; value: string | null; all: boolean; projects: Tick[]; ask: boolean };
/** A copy that waits for its end. `late`: its time is over and the clipboard cannot be cleared. */
export type Copied = { number: number; left: number; late: boolean };

/** What a command refuses, it refuses with this. */
export type Trouble = { kind: string; more: string };

const ask = <T>(name: string, what: Record<string, unknown> = {}) => invoke<T>(`plugin:desk-secrets|${name}`, what);

export const list = () => ask<Page>("list");
export const keep = (number: number | null, draft: Draft) => ask<number>("keep", { number, draft });
export const remove = (number: number) => ask<void>("remove", { number });
/** The one command that gives a value. Only for as long as a button is held. */
export const show = (number: number) => ask<string>("show", { number });
export const copy = (number: number) => ask<void>("copy", { number });
export const copied = () => ask<Copied | null>("copied");
export const clear = () => ask<void>("clear");
export const putAside = () => ask<string>("put_aside");
/** Until the program ends, or something locks it. */
export const unlock = (password: string) => ask<void>("unlock", { password });
export const unlockByHello = () => ask<void>("unlock_by_hello");
/** Without a password it is switched off. */
export const setHello = (password: string | null) => ask<void>("set_hello", { password });
export const lockNow = () => ask<void>("lock_now");
export const lockAnew = (passwords: Passwords) => ask<void>("lock_anew", { passwords });
/** For a file whose password is forgotten. Gives its new name. */
export const putLockedAside = () => ask<string>("put_locked_aside");
