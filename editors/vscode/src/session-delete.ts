// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

import * as vscode from 'vscode';
import type { ProgramContext } from './context';
import type { Call } from './memory';
import type { SessionsView } from './sessions';

/** Services needed to delete one session from the Sessions view. */
export interface DeleteSessionDeps {
    /** Backend request function. */
    call: Call;
    /** Program context that stores the recent program list. */
    context: ProgramContext;
    /** Sessions view to refresh after deletion. */
    sessionsView: SessionsView;
}

/** Read the MD5 from a command argument that is a string or a session node. */
function md5Of(resource: unknown): string | undefined {
    const value = typeof resource === 'string' ? resource
        : resource && typeof resource === 'object' && 'md5' in resource && typeof resource.md5 === 'string' ? resource.md5 : undefined;
    return value?.toLowerCase();
}

/** Delete the session, its Ghidra project, its checkpoints, and its logs from the backend. */
export async function deleteSession(deps: DeleteSessionDeps, resource: unknown): Promise<void> {
    const md5 = md5Of(resource);
    if (!md5) { return; }
    const choice = await vscode.window.showWarningMessage(
        `Delete session "${deps.context.name(md5)}"? This removes its Ghidra project, checkpoints, and logs. Unsaved changes are lost. This cannot be undone.`,
        { modal: true }, 'Delete');
    if (choice !== 'Delete') { return; }
    const listed = async (): Promise<{ md5: string; status: string }[]> =>
        (await deps.call<{ sessions: { md5: string; status: string }[] }>('ghidra.sessions')).sessions
            .filter(item => item.md5.toLowerCase() === md5);
    if ((await listed()).some(item => item.status === 'ready')) {
        // The close flow shuts editors and views first, then calls the backend delete.
        await vscode.commands.executeCommand('ghidraLsp.closeSession', md5, 'delete');
        // The close flow reports its own failure; keep the entry if the session still exists.
        if ((await listed()).length) { return; }
    } else if ((await listed()).length) {
        await deps.call('ghidra.deleteSession', { md5 });
    }
    await deps.context.forget(md5);
    deps.sessionsView.refresh();
}
