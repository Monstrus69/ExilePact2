// What crosses between the Rust app and the pages, on the page's side: the
// same shape as `eh_app::view` (crates/eh-app/src/view.rs), field for field.
// One view goes to both windows after every change; Rust wrote every word in
// it, and the pages draw them.
//
// `viewProblems` checks a view as it arrives against these types. The page
// tests run it over every fixture in `fixtures/views/`, and a Rust test reads
// the same files into the Rust view and back, so neither side can drift.
// `appSettingsProblems` does it for the section *Updates*, whose fixtures in
// `fixtures/app-settings/` a Rust test writes.

export const THEMES = ['exile', 'claude'] as const;
export type Theme = (typeof THEMES)[number];

/** Everything both windows show. */
export interface View {
  theme: Theme;
  /** The app's version, `1.0.0`. */
  version: string;
  /** *Label the combinations*. */
  enabled: boolean;
  /** *Get prices*. */
  prices_on: boolean;
  /** The league chosen, always one of `leagues`. */
  league: string;
  /** With prices off, the league chosen alone. */
  leagues: string[];
  /** Where the prices are from, why there are none, or that they are off. */
  prices: Line;
  /** What the app is doing, or what keeps it from working. */
  status: Line;
  last: LastList;
  /** The labels over the game; null while none is shown. */
  labels: Labels | null;
}

/**
 * What the section *Updates* shows, on `eh:app-settings` to the main window
 * alone: `ep_update::AppSettingsView` (apps/shared/crates/ep-update), field for
 * field.
 */
export interface AppSettingsView {
  /** The running version. */
  version: string;
  /** *Automatically check for updates*. */
  check_updates: boolean;
  update: UpdateStatus;
  install: InstallStatus;
}

export const UPDATE_STATES = ['idle', 'checking', 'up-to-date', 'available', 'no-release', 'failed'] as const;

export interface UpdateStatus {
  state: (typeof UPDATE_STATES)[number];
  text: string;
  /** The newer version known, `1.1.0`; a failed check keeps it. */
  newer: string | null;
}

export const INSTALL_STATES = ['none', 'ready', 'unsigned', 'downloading', 'verifying', 'restarting', 'failed'] as const;

export interface InstallStatus {
  state: (typeof INSTALL_STATES)[number];
  /** Its line, or for `ready` the install button's words. */
  text: string;
  /** While it downloads. */
  progress: InstallProgress | null;
}

export interface InstallProgress {
  bytes: number;
  /** Null: the size is not known. */
  total: number | null;
}

/** One line of the main window; `warning`: in the warning colour. */
export interface Line {
  text: string;
  warning: boolean;
}

/** The last list read, in words. */
export interface LastList {
  /** Which row is worth the most, or that nothing was read yet. */
  result: Line;
  /** What kept a row from being marked best. */
  because: string | null;
  /** In the list's order, rows scrolled past included. */
  rows: ListRow[];
  /** Under the rows; null when no row passes on a rune. */
  runes: ListRunes | null;
}

/** What the last list says of its runes under its rows. */
export interface ListRunes {
  /** `Every row passes on Cyclonic.` */
  every_row: string | null;
  /** `Protective, avoid if ranged. ...`: a line for each rune guides say something of. */
  reasons: string[];
  /** Whose advice it is, and of which day; null without any. */
  advice: string | null;
}

export interface ListRow {
  tag: Tag | null;
  /** `10x Divine Orb`; of a row that did not read, that it did not. */
  reward: Line;
  /** Null for a row that did not read. */
  value: string | null;
  /** `few trades`, or why it has no value. */
  detail: string | null;
  /** The runes it passes on, one a line; empty when the list says it for every row, or the row did not read. */
  runes: string[];
}

export const PLATES = ['filled', 'outlined'] as const;
/** The mark on the most valuable row. The plate differs with how sure it is. */
export interface Tag {
  text: string;
  plate: (typeof PLATES)[number];
}

export const TYPE_SIZES = ['full', 'small'] as const;

/**
 * The label window, placed and sized by Rust. Every length is in physical
 * pixels; the page's is that over `scale_percent`.
 */
export interface Labels {
  scale_percent: number;
  /** `full`: 14 px type on 18 px lines; `small`: 6/7 of every length. */
  type_size: (typeof TYPE_SIZES)[number];
  /** The window on the screen. */
  window: { left: number; top: number; width: number; height: number };
  /** The labels top to bottom, and the note above or below them. */
  items: Label[];
  /** The runes, right of `items`, top to bottom: one for each row, and the one for all of them. Empty when there is no room or nothing to say. */
  runes: RuneLabel[];
}

/** A box without a tag or a notch, in the lengths of `Label`. */
export interface RuneLabel {
  left: number;
  top: number;
  width: number;
  height: number;
  /** One or two. */
  lines: LabelLine[];
}

export interface Label {
  /** The box in the window, the notch not counted. */
  left: number;
  top: number;
  width: number;
  height: number;
  /** The point towards the label's row, out of the box's left side, its tip `at` from the box's top; null for the note. */
  notch: { depth: number; at: number } | null;
  tag: Tag | null;
  /** Under the tag, one or more. */
  lines: LabelLine[];
}

/** One line, in parts drawn one after the other. */
export interface LabelLine {
  parts: Array<{ text: string; tone: Tone }>;
}

export const TONES = ['value', 'aside', 'unread', 'note'] as const;
/**
 * The row's value, what qualifies it, a row that did not read, the note. A rune
 * label has `note` for the rune and for what to act on, `aside` for the rest.
 */
export type Tone = (typeof TONES)[number];

/** What `update_settings` takes: any of these; the app refuses any other key, and a league it does not offer. */
export interface SettingsPatch {
  enabled?: boolean;
  /** *Get prices*: turned on, the app may ask GGG for them. */
  prices?: boolean;
  /** *Automatically check for updates*: turned on, the app may ask GitHub by itself. */
  check_updates?: boolean;
  league?: string;
  theme?: Theme;
}

// ---------------------------------------------------------------------------
// Runtime checks: one field spec per type. `Spec<T>` makes the compiler refuse
// a spec that misses or invents a field of its interface.

type Check = (value: unknown, path: string, out: string[]) => void;
type Spec<T> = { [K in keyof T]-?: Check };

const must =
  (what: string, holds: (v: unknown) => boolean): Check =>
  (v, path, out) => {
    if (!holds(v)) out.push(`${path}: expected ${what}`);
  };
const str = must('a string', (v) => typeof v === 'string');
const bool = must('a boolean', (v) => typeof v === 'boolean');
const int = must('a whole number', (v) => Number.isInteger(v));
const uint = must('a whole number from 0', (v) => Number.isInteger(v) && (v as number) >= 0);
const oneOf = (values: readonly string[]) => must(values.join(' or '), (v) => values.includes(v as string));
const nullable =
  (inner: Check): Check =>
  (v, path, out) => {
    if (v !== null) inner(v, path, out);
  };
const list =
  (inner: Check): Check =>
  (v, path, out) => {
    if (Array.isArray(v)) v.forEach((item, i) => inner(item, `${path}[${i}]`, out));
    else out.push(`${path}: expected a list`);
  };
function record<T>(spec: Spec<T>): Check {
  const fields = spec as Record<string, Check>;
  return (v, path, out) => {
    if (typeof v !== 'object' || v === null || Array.isArray(v)) {
      out.push(`${path}: expected an object`);
      return;
    }
    const value = v as Record<string, unknown>;
    for (const key of Object.keys(fields)) {
      if (key in value) fields[key](value[key], `${path}.${key}`, out);
      else out.push(`${path}.${key}: missing`);
    }
    for (const key of Object.keys(value)) {
      if (!(key in fields)) out.push(`${path}.${key}: not in the TypeScript types`);
    }
  };
}

const line = record<Line>({ text: str, warning: bool });
const tag = nullable(record<Tag>({ text: str, plate: oneOf(PLATES) }));
const labelLines = list(record<LabelLine>({ parts: list(record<LabelLine['parts'][number]>({ text: str, tone: oneOf(TONES) })) }));
const view = record<View>({
  theme: oneOf(THEMES),
  version: str,
  enabled: bool,
  prices_on: bool,
  league: str,
  leagues: list(str),
  prices: line,
  status: line,
  last: record<LastList>({
    result: line,
    because: nullable(str),
    rows: list(record<ListRow>({ tag, reward: line, value: nullable(str), detail: nullable(str), runes: list(str) })),
    runes: nullable(record<ListRunes>({ every_row: nullable(str), reasons: list(str), advice: nullable(str) })),
  }),
  labels: nullable(
    record<Labels>({
      scale_percent: uint,
      type_size: oneOf(TYPE_SIZES),
      window: record<Labels['window']>({ left: int, top: int, width: uint, height: uint }),
      items: list(
        record<Label>({
          left: uint,
          top: uint,
          width: uint,
          height: uint,
          notch: nullable(record<NonNullable<Label['notch']>>({ depth: uint, at: uint })),
          tag,
          lines: labelLines,
        }),
      ),
      runes: list(record<RuneLabel>({ left: uint, top: uint, width: uint, height: uint, lines: labelLines })),
    }),
  ),
});

const appSettings = record<AppSettingsView>({
  version: str,
  check_updates: bool,
  update: record<UpdateStatus>({ state: oneOf(UPDATE_STATES), text: str, newer: nullable(str) }),
  install: record<InstallStatus>({
    state: oneOf(INSTALL_STATES),
    text: str,
    progress: nullable(record<InstallProgress>({ bytes: uint, total: nullable(uint) })),
  }),
});

/** Where `value` differs from `AppSettingsView`; empty when it does not. */
export function appSettingsProblems(value: unknown): string[] {
  const out: string[] = [];
  appSettings(value, 'appSettings', out);
  return out;
}

/** Where `value` differs from `View`; empty when it does not. */
export function viewProblems(value: unknown): string[] {
  const out: string[] = [];
  view(value, 'view', out);
  return out;
}
