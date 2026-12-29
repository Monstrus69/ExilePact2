import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { View } from './ipc';
import { fixtureView } from './test-support';

type Listener = (event: { payload: View }) => void;
const tauri = vi.hoisted(() => ({ invoke: vi.fn(), listen: vi.fn(), off: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: tauri.invoke }));
vi.mock('@tauri-apps/api/event', () => ({ listen: tauri.listen }));

const { previewBridge, previewName, tauriBridge, untilManaged } = await import('./bridge');

const NOT_MANAGED = 'state not managed for field `app` on command `get_view`. You must call `.manage()` before using this command';

describe('the bridge', () => {
  let push: Listener;
  beforeEach(() => {
    vi.resetAllMocks();
    tauri.listen.mockImplementation(async (_name: string, listener: Listener) => {
      push = listener;
      return tauri.off;
    });
  });

  it('the_first_question_waits_until_the_app_is_ready', async () => {
    const quick = { every: 1, giveUpAfter: 1000 };
    const call = vi.fn().mockRejectedValueOnce(NOT_MANAGED).mockRejectedValueOnce(NOT_MANAGED).mockResolvedValue('view');
    await expect(untilManaged(call, quick)).resolves.toBe('view');
    expect(call).toHaveBeenCalledTimes(3);
    // Another refusal is not waited out, nor is that one for ever.
    const broken = vi.fn().mockRejectedValue('something else');
    await expect(untilManaged(broken, quick)).rejects.toBe('something else');
    expect(broken).toHaveBeenCalledTimes(1);
    await expect(untilManaged(vi.fn().mockRejectedValue(NOT_MANAGED), { every: 1, giveUpAfter: 5 })).rejects.toBe(NOT_MANAGED);
  });

  it('a_view_pushed_meanwhile_is_not_replaced_by_the_older_answer', async () => {
    const seen: string[] = [];
    const deliver = (v: View) => seen.push(v.status.text);
    const [older, newer] = [fixtureView('window-first-look'), fixtureView('window-empty')];

    // The control: with nothing pushed, the answer is the view.
    tauri.invoke.mockResolvedValue(older);
    await tauriBridge().start(deliver);
    expect(seen).toEqual([older.status.text]);

    seen.length = 0;
    tauri.invoke.mockImplementation(async () => {
      push({ payload: newer });
      return older;
    });
    const off = await tauriBridge().start(deliver);
    expect(seen).toEqual([newer.status.text]);
    push({ payload: older });
    expect(seen).toHaveLength(2);
    off();
    expect(tauri.off).toHaveBeenCalled();
  });

  it('a_refused_change_is_told_to_the_page', async () => {
    const error = vi.spyOn(console, 'error').mockImplementation(() => {});
    tauri.invoke.mockResolvedValueOnce(null).mockRejectedValueOnce('that league is not offered');
    await expect(tauriBridge().update({ enabled: false })).resolves.toBe(true);
    expect(tauri.invoke).toHaveBeenLastCalledWith('update_settings', { patch: { enabled: false } });
    await expect(tauriBridge().update({ league: 'Nowhere' })).resolves.toBe(false);
    expect(error).toHaveBeenCalledOnce();
    error.mockRestore();
  });

  it('a_preview_shows_the_state_its_query_names', async () => {
    expect(previewName('window', '?state=off')).toBe('window-off');
    expect(previewName('labels', '?state=tight')).toBe('labels-tight');
    expect(previewName('labels', '?state=off')).toBe('labels-best');
    expect(previewName('window', '')).toBe('window-best');
    // A state of the section Updates is over a first start.
    expect(previewName('window', '?state=updates-available')).toBe('window-prices-off');
    let view: View | null = null;
    await previewBridge('window', '?state=off&theme=claude').start((v) => (view = v));
    expect(view).toEqual({ ...fixtureView('window-off'), theme: 'claude' });
  });
});
