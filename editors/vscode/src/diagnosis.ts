// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

/**
 * Failure diagnoses from the language server and the repairs that the user can approve.
 */

import * as vscode from 'vscode';
import { formatFriendlyError } from './error';

/** Repair that the language server offers for a diagnosed failure. */
export type Fix =
    | { action: 'setJavaHome'; javaHome: string }
    | { action: 'removeConfigKey'; table: string; key: string };

/** Named cause of a failure with log evidence and an optional repair. */
export interface Diagnosis {
    kind: string;
    summary: string;
    evidence?: string;
    fix?: Fix;
}

/** Error that carries the diagnosis of a failed background job. */
export class DiagnosedError extends Error {
    constructor(message: string, readonly diagnosis: Diagnosis) {
        super(message);
        this.name = 'DiagnosedError';
    }
}

/** Return the diagnosis in a JSON-RPC response error or a {@link DiagnosedError}, if one exists. */
export function diagnosisOf(error: unknown): Diagnosis | undefined {
    if (error instanceof DiagnosedError) { return error.diagnosis; }
    const data = (error as { data?: { diagnosis?: unknown } } | undefined)?.data;
    const diagnosis = data?.diagnosis as Diagnosis | undefined;
    return diagnosis && typeof diagnosis.summary === 'string' ? diagnosis : undefined;
}

/** Return the button text and the consent text for a repair. */
function describeFix(fix: Fix): { label: string; detail: string } {
    if (fix.action === 'setJavaHome') {
        return {
            label: 'Use This JDK',
            detail: `Set ghidraLsp.javaHome to ${fix.javaHome} and restart the Ghidra backend. `
                + 'The shared Ghidra MCP daemon stops, so other clients of it must reconnect.',
        };
    }
    return {
        label: 'Remove Key',
        detail: `Remove [${fix.table}].${fix.key} from the config.toml of ghidra-mcp. A backup copy stays next to it.`,
    };
}

/** Dependencies that {@link reportFailure} needs from the extension. */
export interface FailureHost {
    /** Send one workspace command to the language server. */
    call: <T>(command: string, args?: object) => Promise<T>;
    /** Restart the language client with the current settings. */
    restart: () => Promise<void>;
    /** Write one line to the Ghidra LSP output channel. */
    log: (message: string) => void;
}

/**
 * Show a failure to the user. If the error has a diagnosis with a repair,
 * add a button that applies the repair after the user selects it.
 */
export async function reportFailure(host: FailureHost, error: unknown, prefix = ''): Promise<void> {
    const text = `${prefix}${formatFriendlyError(error)}`;
    const diagnosis = diagnosisOf(error);
    if (diagnosis?.evidence) { host.log(`Diagnosis ${diagnosis.kind}:\n${diagnosis.evidence}`); }
    if (!diagnosis?.fix) {
        void vscode.window.showErrorMessage(text);
        return;
    }
    const { label, detail } = describeFix(diagnosis.fix);
    const choice = await vscode.window.showErrorMessage(`${text}\n${detail}`, label);
    if (choice !== label) { return; }
    try {
        await applyFix(host, diagnosis.fix);
        void vscode.window.showInformationMessage('Repair applied. Open the binary again with Ghidra: Open Binary or from Sessions.');
    } catch (failure) {
        host.log(String(failure));
        void vscode.window.showErrorMessage(`The repair failed: ${formatFriendlyError(failure)}`);
    }
}

/** Apply a repair in the language server, store its setting, and restart the language client. */
async function applyFix(host: FailureHost, fix: Fix): Promise<void> {
    await host.call('ghidra.applyFix', { fix });
    if (fix.action === 'setJavaHome') {
        await vscode.workspace.getConfiguration('ghidraLsp').update('javaHome', fix.javaHome, vscode.ConfigurationTarget.Global);
    }
    await host.restart();
}
